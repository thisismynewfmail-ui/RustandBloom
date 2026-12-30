//! The score of the great works, hall by hall. (The seven workshops on the right wall have a file of their own: `shops.rs`.)
//!
//! All of it is one piece. The clock is the same everywhere, and so is the key; on the first phrase of a stroke the walls move, and one hears that wherever one stands; in the middle
//! of it the house sinks by a semitone, and one hears that too. What is different is who has the tune, and what is done to it: on the storey where limbs come off a figure of four
//! notes loses one after the other; where the lamps are a chord goes out note by note; under the presses the tune itself is pressed, until it is one note. So whoever walks about in
//! there hears what is being done, and does not know why it frightens them.
//!
//! What each piece is meant to do to whoever hears it stands over it.
//!
//! **To write for a hall:** a function that is given a [`Page`], and a line in [`write`]. It is asked for each phrase of eight bars anew; `p.k()` says where in the stroke that is, the dice of
//! the page make each time a little different. How loud its ten voices are stands in [`mix`].

use super::choir::Part;
use super::hands::Hand::{self, *};
use super::page::On::{self, Bow as Bow_, Choir, Drums, Ground, Heart as Heart_, Horn, Iron as Iron_, Pipes, Points};
use super::page::{Beat, Lay, Note, Page, Sing, Which, BEAT, LAY, LAYERS, PAGE, SING};
use super::tunes::{self, ground, Chord, Step, Tune, DORIAN, DESK, EIGHTH, FIRE, HOUSE, HOUSE_K, HUNG, LAMP, LYDIAN, MADE, MADE_K, MAJOR, MINOR, NURSE, OUT, PHRYGIAN, QUARTER, ROW, STAFF, TEETH, THIRD, WAIT};
use super::{shops, Has, Mood, State};
use crate::rng::hash;

/// Where one is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hall {
    /// before the house, as far as one hears it at all
    Street,
    /// before the game begins
    Title,
    /// the counter: whoever waits there, and the scales
    Intake,
    /// the five behind it, that take one's things
    Row,
    /// the ring under the square
    Loop,
    /// the great hall, from any place in it that has no voice of its own
    Nave,
    /// the two wheels under the roof, on which everybody hangs
    Wheels,
    /// coat and shoes, and the letter
    Letters,
    /// the left wall, from above
    Limbs,
    Necks,
    Veins,
    Lights,
    Wires,
    /// the floor: presses, jaws, rolls
    Teeth,
    /// the furnaces, the ladle, the old lady
    Fires,
    /// where one is made two
    Knife,
    /// the seven workshops
    Kennels,
    Plates,
    Parlour,
    Mews,
    Proof,
    Lamps,
    Gloves,
    /// where what has been made is tried
    Tried,
    Pickup,
    /// the control room
    Desk,
    Lift,
    /// below everything
    Under,
    /// behind the boxes
    Alley,
    /// where somebody is made a second time
    Copy,
}
use Hall::*;
impl Hall {
    pub const ALL: [Hall; 30] = [Street, Title, Intake, Row, Loop, Nave, Wheels, Letters, Limbs, Necks, Veins, Lights, Wires, Teeth, Fires, Knife, Kennels, Plates, Parlour, Mews, Proof, Lamps, Gloves, Tried, Pickup, Desk, Lift, Under, Alley, Copy];
    pub fn name(self) -> &'static str {
        match self {
            Street => "street", Title => "title", Intake => "intake", Row => "row", Loop => "loop", Nave => "nave", Wheels => "wheels", Letters => "letters", Limbs => "limbs", Necks => "necks", Veins => "veins", Lights => "lights",
            Wires => "wires", Teeth => "teeth", Fires => "fires", Knife => "knife", Kennels => "kennels", Plates => "plates", Parlour => "parlour", Mews => "mews", Proof => "proof", Lamps => "lamps", Gloves => "gloves", Tried => "tried",
            Pickup => "pickup", Desk => "desk", Lift => "lift", Under => "under", Alley => "alley", Copy => "copy",
        }
    }
    pub fn named(n: &str) -> Option<Hall> {
        Hall::ALL.into_iter().find(|h| h.name() == n)
    }
    /// Does it open on the great hall, so that one hears the walls move?
    pub fn open(self) -> bool {
        !matches!(self, Street | Title | Intake | Row | Loop | Pickup | Lift | Under | Alley | Desk)
    }
}

/// Does everything there sink by a semitone in the middle of a stroke? (Not in the street, and not where one is to believe that nothing is the matter.)
pub fn sinks(h: Hall) -> bool {
    !matches!(h, Street | Title | Intake | Pickup | Lift)
}
/// What turns or beats, and goes higher and lower with the wheel in the control room.
pub fn turns(h: Hand) -> bool {
    matches!(h, Hum | Heart | Knock | Boiler | Felt | Hide | Iron | Plate | Tin | Switch | Gurdy)
}
/// What is held, and can be led from one note to another.
pub fn holds(h: Hand) -> bool {
    matches!(h, Pipe | Stopped | Steam | Reed | Barrel | Brass | Flute | Conch | Paper | Bow | Lone | Rail | Gurdy | Rim | Hum)
}
/// Whoever holds a note holds it so that it is at peace with the chord, and not where a piano has it: so many semitones beside it.
pub fn pure(c: Chord, st: f32) -> f32 {
    let p = (st.round() as i32 - c.root as i32).rem_euclid(12);
    if !c.has(st) || (st - st.round()).abs() > 0.01 { return 0.0; }
    match p { 2 | 7 => 0.02, 3 => 0.156, 4 => -0.137, 6 => if c.over().contains(&11) { 0.0 } else { -0.10 }, 9 => -0.156, 10 => if c.over().contains(&22) && c.has(c.root as f32 + 7.0) { -0.31 } else { -0.04 }, 11 => if c.over().contains(&6) { 0.0 } else { -0.117 }, _ => 0.0 }
}
/// When the walls have fallen there is a beat in which nobody plays.
pub fn silence(h: Hall, beat: f64) -> bool {
    h.open() && (14.22..14.94).contains(&(beat.rem_euclid(128.0)))
}

/// How loud each of the ten is, as things stand: ground heart iron points pipes choir bow box horn drums.
pub fn mix(m: &Mood) -> [f32; LAYERS] {
    let mut v: [f32; LAYERS] = match m.hall {
        // ---- first through the ground, then the chimneys, then whoever sings
        Street => { let k = |d: f32| (1.0 - m.far / d).clamp(0.0, 1.0); [0.8 * k(150.0), 1.1 * k(240.0).sqrt(), 0.5 * k(90.0), 0.0, 0.9 * k(140.0), 1.1 * k(70.0), 0.4 * k(90.0), 0.5 * k(45.0), 0.9 * k(200.0), 0.4 * k(100.0)] }
        Title => [0.9, 0.8, 0.9, 0.7, 1.0, 1.0, 1.0, 1.0, 0.9, 0.8],
        Intake => [0.45, 0.25, 0.4, 0.8, 0.9, 0.5, 0.8, 1.0, 0.5, 0.5],
        Row => [0.5, 0.3, 0.8, 1.0, 0.7, 0.4, 0.9, 1.0, 0.5, 0.6],
        Loop => [0.9, 0.9, 0.5, 0.5, 0.7, 1.2, 0.7, 0.8, 0.5, 0.4],
        Nave => [0.8, 0.8, 0.9, 0.7, 1.0, 1.0, 0.9, 0.7, 1.0, 0.9],
        Wheels => [0.8, 0.6, 0.8, 0.9, 1.0, 1.2, 0.9, 0.8, 0.8, 0.6],
        Letters => [0.7, 0.6, 0.7, 1.0, 0.9, 0.9, 0.8, 0.9, 0.6, 0.6],
        Teeth | Fires => [1.0, 0.9, 1.1, 0.7, 1.0, 0.7, 0.9, 0.5, 1.1, 1.2],
        Proof => [0.5, 0.35, 0.9, 1.0, 0.6, 0.5, 0.8, 0.8, 0.6, 0.8],
        Pickup => [0.45, 0.25, 0.5, 0.9, 0.8, 0.5, 0.8, 1.1, 0.5, 0.4],
        Desk => [0.35, 0.30, 0.6, 1.0, 0.6, 0.3, 0.6, 1.1, 0.4, 0.4],
        Lift => [0.25, 0.15, 0.2, 0.9, 0.9, 0.0, 0.8, 1.0, 0.7, 0.6],
        Under => [1.2, 1.1, 0.9, 0.5, 0.7, 0.8, 1.0, 0.5, 0.7, 0.8],
        Alley => [1.0, 1.0, 0.8, 0.9, 0.5, 0.6, 0.9, 0.6, 0.4, 0.7],
        _ => [0.8, 0.7, 0.9, 0.9, 0.9, 1.0, 0.95, 0.9, 0.9, 0.85],
    };
    let by = |v: &mut [f32; LAYERS], on: On, k: f32| v[on as usize] *= k;
    // ---- what of it runs
    for on in [Iron_, Points, Drums, Heart_] { by(&mut v, on, 0.15 + 0.85 * m.runs.clamp(0.0, 1.0)); }
    // ---- by night there are fewer of them
    for on in [On::Box, Horn, Pipes] { by(&mut v, on, 1.0 - 0.25 * m.night); }
    // ---- watched: whatever sings steps back; hunted: whatever drives comes forward
    let s = m.seen.clamp(0.0, 1.0) * (1.0 - m.hunted);
    for on in [On::Box, Choir, Pipes, Horn] { by(&mut v, on, 1.0 - 0.55 * s); }
    by(&mut v, Bow_, 1.0 + 0.5 * s);
    if m.hunted > 0.0 { let h = m.hunted.min(1.0); for (on, k) in [(Drums, 1.35), (Horn, 1.25), (Bow_, 1.25), (Points, 1.1), (Choir, 0.2), (On::Box, 0.4), (Iron_, 1.2)] { by(&mut v, on, 1.0 + (k - 1.0) * h); } }
    // ---- alone: what stays is the ground, and the heart in it
    if m.hunted < 0.5 && m.seen < 0.3 && m.hall != Title && m.hall != Street {
        let a = ((m.alone - 12.0) / 30.0).clamp(0.0, 1.0);
        for on in [Pipes, Horn, Drums, Iron_, Points] { by(&mut v, on, 1.0 - 0.62 * a); }
        by(&mut v, Heart_, 1.0 + 0.4 * a);
        by(&mut v, Ground, 1.0 + 0.3 * a);
    }
    // ---- one hangs there oneself: then it is all of it
    if m.hook { for x in &mut v { *x *= 1.15; } }
    // ---- dinner: nobody plays
    if m.dinner { for on in [Pipes, Horn, Drums, Points, Bow_] { by(&mut v, on, 0.12); } }
    // ---- and beside a machine at work it steps back behind that: it is to be heard round it, and not over it
    v.map(|x| x * 0.66 * (1.0 - 0.42 * m.noise.clamp(0.0, 1.0)))
}

/// How whoever hangs there sings in that phrase, so many beats into it.
pub fn choir(n: u64, at: f32, m: &Mood) -> Part {
    let k = n % 8;
    match m.hall {
        Intake | Row | Lift | Desk | Title | Pickup | Proof => Part::Holds(0.25),
        // (from the street one hears them all together, or not at all)
        Street => if n % 4 == 2 { Part::Verse } else { Part::Holds(0.6) },
        Loop => if k == 2 || k == 5 { Part::Verse } else { Part::Holds(0.7) },
        // while the walls move nobody sings. With the blow in the middle all of them leave off, in the middle of it; after five beats the first begins again, and then all who are left
        _ => match k { 0 | 7 => Part::Still, 1 => if at < 10.0 { Part::Still } else { Part::Holds(0.3) }, 2 => Part::Holds(0.45), 3 => Part::Holds(0.3), 4 => if at < 5.0 { Part::Still } else { Part::Holds(0.9) }, 5 => Part::Verse, _ => Part::Holds(0.4) },
    }
}

/// A phrase, for whoever is there, in that state.
pub fn write(w: Which, hall: Hall, state: State, yours: Option<(u64, u8)>) -> Page {
    let mut p = Page::new(w, hall as u64 * 8 + state as u64);
    let q = &mut p;
    match state {
        State::Hunted => hunt(q, hall),
        _ => {
            match hall {
                Street => street(q), Title => title(q), Intake => intake(q), Row => row(q), Loop => under_the_square(q), Nave => nave(q), Wheels => wheels(q), Letters => letters(q), Limbs => limbs(q), Necks => necks(q),
                Veins => veins(q), Lights => lights(q), Wires => wires(q), Teeth => teeth(q), Fires => fires(q), Knife => knife(q), Kennels => shops::kennels(q), Plates => shops::plates(q), Parlour => shops::parlour(q),
                Mews => shops::mews(q), Proof => shops::proof(q), Lamps => shops::lamps(q), Gloves => shops::gloves(q), Tried => shops::tried(q), Pickup => shops::pickup(q), Desk => desk(q), Lift => lift(q), Under => below(q),
                Alley => alley(q), Copy => copy(q),
            }
            if state == State::Watched { watched(q); }
        }
    }
    if let Some((seed, how)) = yours { theirs(q, seed, how); }
    p
}

// ------------------------------------------------------------------------------------------------------------------------------- what there is everywhere

/// What the current hums: the notes a wire has in it, each in a time of its own, so that they never come together twice in the same way; and as much of the iron, half a note under it, as one
/// is deep.
pub(super) fn hum(p: &mut Page, loud: f32, iron: f32) {
    let t0 = p.which.n as f64 * PAGE as f64;
    let loud = loud * 0.20;
    let all = [(-12.0, 9.0, 0.40), (0.0, 7.0, 1.0), (12.0, 5.5, 0.80), (19.02, 6.5, 0.66), (24.0, 8.0, 0.52), (27.86, 10.0, 0.44), (31.02, 5.0, 0.34), (33.69, 12.0, 0.30), (38.04, 11.0, 0.22)];
    let beside = [(-1.0, 13.0, 0.9), (11.0, 9.5, 0.55), (5.0, 17.0, 0.40)];
    for (i, (h, every, g)) in all.into_iter().map(|q| (q.0, q.1, q.2 * loud)).chain(beside.into_iter().map(|q| (q.0, q.1, q.2 * loud * iron))).enumerate() {
        if g < 0.004 { continue; }
        let phase = hash(p.which.seed, &[i as i64, 0x4117]) % 1000;
        let mut at = -((t0 + phase as f64 / 1000.0 * every) % every) as f32;
        while at < PAGE {
            if at >= 0.0 { let n = p.one(Ground, Hum, at, every as f32 * 1.12, h, g); (n.side, n.how) = ([-0.5, 0.0, 0.5, -0.3, 0.3][i % 5], if h <= 0.0 { 0.45 } else { 0.1 }); }
            at += every as f32;
        }
    }
}
/// The great heart, on every beat; and what falls back after it.
pub(super) fn heart(p: &mut Page, loud: f32) {
    for b in 0..16 {
        let g = [1.0, 0.86, 0.95, 0.84][b % 4] * loud * 0.72;
        p.one(Heart_, Heart, b as f32, 0.4, 0.0, g);
        p.one(Heart_, Heart, b as f32 + 0.215, 0.3, -2.0, g * 0.50);
    }
}
/// Small wheels: a tick on every quarter, and with every bar a hook goes on.
pub(super) fn wheel(p: &mut Page, loud: f32) {
    p.beats(Points, Tick, "x o x o", Beat { unit: QUARTER, loud: 0.30 * loud, side: -0.3, about: 0.05, loose: 0.05, ..BEAT });
    p.beats(Points, Link, "x...", Beat { unit: QUARTER, loud: 0.34 * loud, high: 40.0, side: 0.4, about: 0.1, how: 0.2, ..BEAT });
}
/// One long note that comes up out of nothing and breaks off.
pub(super) fn rises(p: &mut Page, hand: Hand, at: f32, long: f32, from: f32, to: f32, loud: f32) {
    let n = p.one(Bow_, hand, at, long, from, loud);
    (n.to, n.how) = (to, 0.6);
}
/// The house's own tune, as it goes in this house; and what is made there.
pub(super) fn own(p: &Page) -> &'static Tune {
    if p.black { &HOUSE_K } else { &HOUSE }
}
pub(super) fn own_made(p: &Page) -> &'static Tune {
    if p.black { &MADE_K } else { &MADE }
}
/// As if somebody pressed on it: every step of a tune is drawn towards its middle, until (`much` 1) there is only one note left.
fn pressed(v: &[Step], much: f32) -> Vec<Step> {
    let mid = 3.0;
    v.iter().map(|s| Step { step: (mid + (s.step as f32 - mid) * (1.0 - much)).round() as i8, ..*s }).collect()
}
/// A waltz has to be played under: once low, and twice as if it were nothing.
pub(super) fn oompah(p: &mut Page, on: On, low: Hand, high: Hand, from: f32, till: f32, loud: f32, mid: f32) {
    let mut b = from;
    while b < till - 1e-3 {
        let c = p.chord(b);
        let root = if (b as i32) % 2 == 0 { c.bass as f32 } else { c.root as f32 + c.over().get(2).copied().unwrap_or(7) as f32 % 12.0 };
        let root = if root > 7.5 { root - 12.0 } else { root };
        p.one(on, low, b, 0.30, root, loud);
        for (i, t) in [THIRD, 2.0 * THIRD].into_iter().enumerate() {
            for (j, h) in c.laid(3, mid, 0).into_iter().enumerate() { let n = p.one(on, high, b + t, 0.16, h, loud * [0.52, 0.44][i]); (n.side, n.how) = ([-0.35, 0.05, 0.4][j % 3], 0.3); }
        }
        b += 1.0;
    }
}

/// **While the walls move.** Eight beats out to the edge: on the left the house's tune in the brass, going down, on the right the same tune turned over, going up. Four beats in which they hang there and
/// nothing is done: nobody plays but one, who holds a note. Two beats in which all of them fall by a storey, faster and faster, and opposite everything rises by one. One knock. And then a beat in
/// which there is nothing at all. *It is to be as large as the thing itself, and to have no pity in it. Whoever hears it for the third time holds their breath before it.*
pub(super) fn walls(p: &mut Page) {
    p.stands_on(p.or("C | Am | Em7 | C | G4 | G4 | G7 | C!", "Cm | Ab | Gm7 | Fm | G4 | G4 | G7 | C!"));
    let (a, b) = (tunes::part(&own(p).steps(), 0.0, 8.0), tunes::part(&own_made(p).steps(), 0.0, 8.0));
    let g = if p.stroke() % 4 == 3 { 1.12 } else { 0.95 };
    let s = if p.black { MINOR } else { MAJOR };
    let (low, skin) = p.or((Brass, Boiler), (Conch, Hide));
    // ---- out to the edge
    p.sings(Horn, low, &a, &s, Sing { up: 0.0, loud: 0.62 * g, how: 0.7, side: -0.45, under: if p.black { 0 } else { 1 }, ..SING });
    p.sings(Pipes, p.or(Pipe, Flute), &b, &s, Sing { up: 24.0, loud: 0.42 * g, how: 0.6, side: 0.45, ..SING });
    p.lays(Pipes, p.or(Reed, Stopped), Lay { till: 8.0, many: 3, mid: 19.0, loud: 0.24 * g, how: 0.4, ..LAY });
    let how = p.or("X...x...|X...x.x.", "X..x..x.|x..x.xx.");
    p.beats(Drums, skin, how, Beat { till: 8.0, unit: EIGHTH, high: -7.0, loud: 0.48 * g, about: 0.45, how: 0.4, ..BEAT });
    // (the slab, under all of it)
    let n = p.one(Bow_, Saw, 0.0, 7.8, -7.0, 0.26 * g); (n.to, n.how, n.side) = (-2.0, 0.7, -0.6);
    for i in 0..8 { let n = p.one(Iron_, Iron, i as f32, 0.9, p.chord(i as f32).near(14.0 - i as f32), 0.26 * g); (n.side, n.how) = (-0.6, 0.35); }
    // ---- they hang there
    let n = p.one(Bow_, p.or(Lone, Rail), 7.9, 4.6, 24.0, 0.30); (n.to, n.how, n.side) = (23.0, 0.2, 0.1);
    let n = p.one(Bow_, Bow, 8.0, 4.3, -5.0, 0.24); n.how = 0.1;
    // ---- and fall, as things fall: seven steps of a scale and seven more, the farther the faster; and what rises rises with them
    for i in 0..14 {
        let at = 12.0 + 2.0 * (i as f32 / 14.0).sqrt();
        let high = |k: i8| Step { at: 0.0, long: 0.0, step: k, off: 0 }.high(&s);
        let n = p.one(Horn, low, at, 0.16, high(14 - i) - 0.0, 0.34 * g + 0.018 * i as f32); (n.side, n.how) = (-0.6, 0.8);
        let n = p.one(Iron_, Iron, at, 0.3, high(14 - i) + 12.0, 0.20 * g + 0.02 * i as f32); (n.side, n.how) = (-0.7, 0.3);
        let n = p.one(On::Box, p.or(Celesta, Glass), at, 0.2, high(i) + 24.0, 0.26 * g); n.side = 0.7;
    }
    // ---- one knock
    for (h, w) in [(-12.0, 0.9), (0.0, 0.6)] { p.one(Drums, skin, 14.0, 0.8, h - 3.0, w * g); }
    for (h, w) in [(-12.0, 0.75), (0.0, 0.5), (6.0, 0.28), (11.0, 0.22)] { p.one(Iron_, Iron, 14.0, 1.0, h, w * g).how = 0.6; }
    p.one(Horn, low, 14.0, 0.14, -12.0, 0.8 * g).how = 0.9;
    // ---- nothing; and then what is under all of it is still there
    hum(p, 0.5, 0.35);
    for b in 0..14 { if !(12..14).contains(&b) { p.one(Heart_, Heart, b as f32, 0.4, 0.0, if b >= 8 { 0.72 } else { 0.56 }); } }
    p.one(Heart_, Heart, 15.0, 0.4, 0.0, 0.36);
    let c = if p.black { [0.0, 3.0, 7.0] } else { [0.0, 4.0, 7.0] };
    for (i, h) in c.into_iter().enumerate() { let n = p.one(Pipes, p.or(Pipe, Stopped), 15.0, 3.0, h + 12.0, 0.17); n.side = [-0.5, 0.0, 0.5][i]; }
}
/// They are drawn in: six beats of the tune's second half, as if from the next room; two in which it is still; and from beat 24 of the stroke on there is what `after` writes.
pub(super) fn settles(p: &mut Page, after: impl Fn(&mut Page)) {
    after(p);
    p.notes.retain(|n| n.at >= 7.9);
    let c = p.chords.clone();
    p.stands_on(p.or("Am7 | C/G | G6 | G4 | C | C | C | C", "Gm/Bb | Cm/G | Fm7 | G4 | Cm | Cm | Cm | Cm"));
    let s = if p.black { MINOR } else { MAJOR };
    let v = tunes::part(&own(p).steps(), 8.0, 14.0);
    p.sings(Horn, p.or(Brass, Conch), &v, &s, Sing { up: 0.0, till: 6.0, loud: 0.30, how: 0.15, side: -0.4, ..SING });
    let v = tunes::part(&own_made(p).steps(), 8.0, 14.0);
    p.sings(Pipes, p.or(Pipe, Flute), &v, &s, Sing { up: 24.0, till: 6.0, loud: 0.24, how: 0.3, side: 0.4, ..SING });
    let n = p.one(Bow_, Saw, 0.0, 5.6, -2.0, 0.13); (n.to, n.how, n.side) = (-6.0, 0.5, -0.6);
    // (the seventh, that ought to go home)
    let n = p.one(Horn, p.or(Brass, Conch), 6.0, 1.7, -1.0, 0.26); (n.how, n.side) = (0.1, -0.4);
    hum(p, 0.45, 0.3);
    for b in 0..16 { p.one(Heart_, Heart, b as f32, 0.4, 0.0, if b < 8 { 0.36 } else { 0.42 }); }
    p.chords = p.chords.iter().copied().filter(|q| q.0 < 8.0).chain(c.into_iter().filter(|q| q.0 >= 8.0)).collect();
}
/// The same, for whoever is not in the hall: behind the wall something very large has fallen. In the counting room the water in the carafe has shivered. Nobody mentions it.
pub(super) fn next_door(p: &mut Page, loud: f32) {
    if p.k() != 0 { return; }
    p.one(Heart_, Knock, 14.0, 2.0, -2.0, loud);
    p.one(Iron_, Iron, 14.0, 2.0, -12.0, loud * 0.35).how = 0.6;
    p.hush(14.05, 15.0, &[Heart_, Iron_, Ground]);
}
/// **The middle of a stroke:** the heads come off, everywhere at once, and the house sinks by a semitone. One blow; what was sounding stands still and lets itself down; and then, after a while
/// in which there is nothing at all, one very high note that has been there all the time. *It is over before one has heard it. What one hears is what is missing.*
pub(super) fn hinge(p: &mut Page, tail: f32) {
    let (skin, high) = p.or((Boiler, Rim), (Hide, Rail));
    p.one(Drums, skin, 0.0, 1.0, -9.0, 1.05);
    p.one(Iron_, Plate, 0.0, 2.0, 5.0, 0.55).how = 0.8;
    for (h, g) in [(-12.0, 0.7), (0.0, 0.5), (6.0, 0.38), (11.0, 0.30)] { p.one(Iron_, Iron, 0.0, 3.0, h, g).how = 0.95; }
    let n = p.one(Bow_, high, 3.0, tail, 47.0, 0.15);
    n.side = 0.3;
    // (not even the heart)
    p.notes.retain(|n| n.on != Heart_ || n.at < 0.3 || n.at >= 3.9);
}

// ------------------------------------------------------------------------------------------------------------------------------- outside

/// **The street.** Three streets away there is a beat in the ground, and one takes it for one's own. Nearer there are the chimneys: two notes and a third, held for as long as a breath of
/// something very large. And before the door there are voices. *One is to have heard it for a while before one knows that one has.*
fn street(p: &mut Page) {
    let n = p.which.n;
    p.stands_on(p.or("C5 | C5 | C5 | C5 | Am | Am | Em | Em", "Cm | Cm | Cm | Cm | Ab | Ab | Cm/G | Cm/G"));
    hum(p, 0.35, 0.2);
    // every fourth beat, to the hair; and every seventh time it does not come
    for b in 0..4 { if (n * 4 + b) % 7 != 6 { p.one(Heart_, Knock, b as f32 * 4.0, 1.0, 0.0, 0.9); p.one(Heart_, Knock, b as f32 * 4.0 + 0.24, 1.0, -3.0, 0.4); } }
    // the chimneys: the house's tune, four times as slow, so that a verse of it takes four phrases
    let tune = tunes::moved(&own(p).steps(), 4.0, 0);
    let from = (n % 4) as f32 * PAGE;
    let v = tunes::part(&tune, from, from + PAGE);
    let s = if p.black { MINOR } else { MAJOR };
    let hand = p.or(Steam, Conch);
    p.sings(Pipes, hand, &v, &s, Sing { up: 0.0, loud: 0.42, how: 0.3, side: -0.3, held: 0.9, ..SING });
    p.sings(Pipes, hand, &v, &s, Sing { up: -5.0, loud: 0.26, how: 0.3, side: 0.35, held: 0.9, ..SING });
    if n % 6 == 3 { let n = p.one(Horn, Hooter, 6.0, 5.0, 7.0, 0.30); n.side = 0.5; }
    // (something drops, eight floors down)
    let at = p.r.range(3.0, 13.0);
    p.one(Iron_, Iron, at, 3.0, -7.0, 0.28).how = 1.0;
    if n % 3 == 1 { let v = tunes::part(&HUNG.steps(), 0.0, 4.0); p.sings(On::Box, p.or(Comb, Rim), &v, &MINOR, Sing { from: 8.0, up: 36.0, loud: 0.20, keeps: 0.8, side: 0.5, ..SING }); }
}

/// **Before the game begins.** An overture of eight phrases: the hum, a fork, the tune on a comb that lacks a tooth; the voices of a house one does not know yet; the same tune as the house has it,
/// with all it has; and the comb again, that leaves off before the last note. *One is to go in because of the tune.*
fn title(p: &mut Page) {
    let k = p.k();
    let s = if p.black { MINOR } else { MAJOR };
    hum(p, 0.6, if k >= 4 { 0.6 } else { 0.2 });
    match k {
        0 => {
            p.stands_on(ground::HUM);
            let hand = p.or(Fork, Rim);
            for (at, h) in [(2.0, 24.0), (6.0, 31.0), (10.0, 28.0), (13.0, 35.0)] { p.one(On::Box, hand, at, 4.0, h, 0.34); }
            rises(p, Bow, 8.0, 8.0, 11.0, 12.0, 0.18);
        }
        1 | 7 => {
            p.stands_on(p.or(ground::HOUSE, ground::HOUSE_K));
            let v = own(p).steps();
            let v = if k == 7 { tunes::part(&v, 0.0, 13.9) } else { v };
            p.sings(On::Box, p.or(Comb, Wire), &v, &s, Sing { up: 36.0, loud: 0.48, lacks: Some(11), ..SING });
            p.lays(Pipes, p.or(Reed, Rim), Lay { many: 3, mid: 14.0, loud: 0.20, how: 0.2, ..LAY });
            for b in 0..16 { p.one(Points, Tick, b as f32, 0.2, 0.0, 0.16); }
        }
        2 => {
            p.stands_on(ground::HUNG);
            let hand = p.or(Pipe, Flute);
            p.sings(Pipes, hand, &HUNG.steps(), &MINOR, Sing { up: 24.0, loud: 0.34, how: 0.3, ..SING });
            p.sings(Pipes, hand, &LAMP.steps(), &MINOR, Sing { from: 8.0, up: 24.0, loud: 0.38, how: 0.4, under: 1, ..SING });
            p.walks(Bow_, Bow, "b---b---", Beat { unit: QUARTER, high: 0.0, loud: 0.28, long: 1.0, how: 0.3, ..BEAT });
            heart(p, 0.35);
        }
        3 | 6 => {
            p.stands_on(ground::LAMENT);
            p.lays(Pipes, p.or(Pipe, Stopped), Lay { many: 4, mid: 19.0, loud: 0.28, how: 0.4, ..LAY });
            p.walks(Horn, p.or(Brass, Conch), "b---", Beat { unit: QUARTER, loud: 0.36, long: 0.96, how: 0.35, ..BEAT });
            p.sings(Bow_, p.or(Lone, Flute), &tunes::moved(&own(p).steps(), 1.0, 0), &MINOR, Sing { up: 24.0, loud: 0.42, fits: true, how: 0.5, ..SING });
            heart(p, 0.5);
            if k == 3 { p.beats(Drums, p.or(Felt, Hide), "o...o...|o...o.x.", Beat { unit: EIGHTH, high: -9.0, loud: 0.42, ..BEAT }); p.grows(Drums, &[(0.0, 0.4), (16.0, 1.2)]); p.one(Points, Edge, 12.0, 4.0, 0.0, 0.42).how = 1.0; }
        }
        4 => { walls(p); }
        _ => {
            walls(p);
            p.stands_on(p.or(ground::MADE, ground::MADE_K));
            p.notes.retain(|n| matches!(n.on, Ground | Heart_ | Drums));
            p.sings(Horn, p.or(Brass, Conch), &own_made(p).steps(), &s, Sing { up: 0.0, loud: 0.62, how: 0.8, under: 1, ..SING });
            p.sings(On::Box, p.or(Celesta, Glass), &own_made(p).steps(), &s, Sing { up: 36.0, loud: 0.30, ..SING });
            p.lays(Pipes, p.or(Barrel, Reed), Lay { many: 4, mid: 14.0, loud: 0.30, how: 0.5, ..LAY });
            p.grows(Drums, &[(0.0, 1.0), (12.0, 0.9), (16.0, 0.3)]);
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- the ground floor

/// **The counter.** A waltz, as in a spa: it is very well mannered, every four bars it sinks by a step, and there is a tooth missing in the comb, always the same, so that the tune never has its
/// leading note; one hears the pin come round for it. *Whoever waits there hums it on the way home. That is all it wants.* In the black house nobody plays a waltz: the same notes, half as fast, on
/// one wire, with a great deal of room between them, and a clapper for whoever is called.
fn intake(p: &mut Page) {
    counter(p);
    next_door(p, 0.55);
}
fn counter(p: &mut Page) {
    let k = p.which.n % 6;
    p.stands_on(ground::WAIT);
    let v = WAIT.steps();
    if p.black {
        p.stands_on("Cm | Cm | Db | Db | Cm/G | Ab | Fm6 | G4");
        hum(p, 0.30, 0.1);
        let half = tunes::moved(&tunes::part(&v, if k % 2 == 0 { 0.0 } else { 8.0 }, if k % 2 == 0 { 8.0 } else { 16.0 }), 2.0, 0);
        p.sings(On::Box, if k == 3 { Rim } else { Neck }, &half, &PHRYGIAN, Sing { up: 24.0, loud: 0.46, how: 0.35, ..SING });
        if k >= 2 { p.lays(Pipes, Stopped, Lay { many: 2, mid: 14.0, loud: 0.22, how: 0.2, held: 0.7, ..LAY }); }
        if k == 4 { p.sings(Bow_, Lone, &half, &PHRYGIAN, Sing { from: 1.0, up: 12.0, loud: 0.26, how: 0.2, side: -0.4, ..SING }); }
        for at in [0.0, 8.0] { p.one(Points, Clap, at + 0.0, 0.1, 40.0, 0.40); p.one(Points, Clap, at + 7.5, 0.1, 40.0, 0.18); }
        p.beats(Points, Tick, "x.......", Beat { unit: EIGHTH, loud: 0.22, about: 0.0, ..BEAT });
        return;
    }
    hum(p, 0.22, 0.0);
    match k {
        // the comb by itself, and somebody treads a harmonium
        0 | 3 => {
            p.sings(On::Box, Comb, &v, &MAJOR, Sing { up: 36.0, loud: 0.52, lacks: Some(11), side: 0.15, ..SING });
            oompah(p, Pipes, Reed, Reed, 0.0, PAGE, 0.24, 14.0);
        }
        // a comb and paper has it, and a brush keeps time
        1 => {
            p.sings(On::Box, Paper, &v, &MAJOR, Sing { up: 12.0, loud: 0.30, how: 0.3, side: -0.2, held: 0.85, ..SING });
            p.sings(On::Box, Celesta, &tunes::part(&v, 8.0, 16.0), &MAJOR, Sing { from: 8.0, up: 36.0, loud: 0.26, side: 0.4, ..SING });
            oompah(p, Bow_, Pizz, Pizz, 0.0, PAGE, 0.42, 14.0);
            p.beats(Points, Brush, ".oo", Beat { unit: THIRD, loud: 0.20, long: 0.14, side: 0.4, ..BEAT });
        }
        // somebody is called: a bell, and they begin again from the middle
        2 => {
            p.one(Points, Till, 0.0, 0.5, 44.0, 0.42);
            p.sings(On::Box, Comb, &tunes::part(&v, 8.0, 16.0), &MAJOR, Sing { from: 0.0, up: 36.0, loud: 0.50, lacks: Some(11), ..SING });
            p.sings(On::Box, Comb, &tunes::part(&v, 8.0, 16.0), &MAJOR, Sing { from: 8.0, up: 24.0, loud: 0.42, lacks: Some(11), side: -0.3, ..SING });
            p.sings(Bow_, Lone, &tunes::part(&v, 8.0, 14.0), &MAJOR, Sing { from: 8.0, up: 12.0, loud: 0.26, how: 0.3, side: 0.3, ..SING });
            oompah(p, Pipes, Reed, Celesta, 0.0, 14.0, 0.24, 14.0);
        }
        // nobody is called. The clock; and the first two bars, over and over
        4 => {
            p.beats(Points, Tick, "x o", Beat { unit: 0.5, loud: 0.34, side: 0.5, about: 0.0, loose: 0.02, ..BEAT });
            for (i, at) in [0.0, 4.0, 9.0].into_iter().enumerate() { p.sings(On::Box, Comb, &tunes::part(&v, 0.0, 3.0 - i as f32), &MAJOR, Sing { from: at, up: 36.0, loud: 0.42 - 0.08 * i as f32, ..SING }); }
            p.lays(Pipes, Reed, Lay { from: 0.0, till: 12.0, many: 2, mid: 12.0, loud: 0.13, how: 0.1, ..LAY });
        }
        // and once one hears what it is made of: in the minor it is what those sing who hang there
        _ => {
            p.stands_on(ground::HUNG);
            p.sings(On::Box, Comb, &HUNG.steps(), &MINOR, Sing { up: 36.0, loud: 0.44, ..SING });
            p.sings(On::Box, Comb, &tunes::part(&LAMP.steps(), 0.0, 7.0), &MINOR, Sing { from: 8.0, up: 36.0, loud: 0.38, ..SING });
            oompah(p, Pipes, Reed, Reed, 0.0, 14.0, 0.17, 14.0);
        }
    }
}

/// **The row behind it.** Five of them, and not one is unfriendly. Quick fingers, a great deal of small change, and every four bars a drawer goes in. *It is funny as long as it is about others.*
fn row(p: &mut Page) {
    fingers(p);
    next_door(p, 0.7);
}
fn fingers(p: &mut Page) {
    p.stands_on(ground::ROW);
    let (a, b, c) = p.or((Pizz, Bone, Celesta), (Neck, Clap, Glass));
    let v = ROW.steps();
    let s = ROW.scale;
    hum(p, 0.30, 0.2);
    let low = |p: &mut Page, g: f32| p.walks(Bow_, a, "b...5...|b...3...", Beat { unit: EIGHTH, loud: 0.42 * g, long: 0.6, side: -0.3, ..BEAT });
    match p.which.n % 5 {
        0 => { p.sings(On::Box, a, &v, &s, Sing { up: 24.0, loud: 0.50, ..SING }); low(p, 1.0); p.beats(Points, Tic, "x.x.x.x.|x.xxx.x.", Beat { unit: EIGHTH, loud: 0.20, high: 54.0, about: 0.8, ..BEAT }); }
        // one a bar behind the other: the one takes it, the other has it already
        1 => {
            p.sings(On::Box, a, &v, &s, Sing { up: 24.0, till: 14.0, loud: 0.46, side: -0.4, ..SING });
            p.sings(Points, b, &v, &s, Sing { from: 2.0, up: 24.0, loud: 0.40, side: 0.45, ..SING });
            low(p, 0.9);
        }
        // counted, coin by coin
        2 => {
            for i in 0..14 { let h = Step { at: 0.0, long: 0.0, step: i as i8 / 2, off: 0 }.high(&s) + 36.0; let n = p.one(Iron_, Till, i as f32, 0.3, h + 7.0, 0.20 + 0.012 * i as f32); n.side = 0.5; let n = p.one(On::Box, c, i as f32 + 0.5, 0.3, h, 0.24); n.side = -0.3; }
            low(p, 0.7);
            p.one(Points, Switch, 14.0, 0.5, 0.0, 0.42);
        }
        // what they were fond of: somebody hums it as it goes by, and it is weighed
        3 => {
            p.lays(Pipes, p.or(Reed, Stopped), Lay { many: 3, mid: 12.0, loud: 0.18, how: 0.2, ..LAY });
            p.sings(On::Box, p.or(Comb, Rim), &NURSE.steps(), &MINOR, Sing { up: 36.0, loud: 0.34, keeps: 0.86, ..SING });
            p.sings(On::Box, p.or(Comb, Rim), &tunes::part(&NURSE.steps(), 0.0, 3.0), &MINOR, Sing { from: 9.0, up: 36.0, loud: 0.26, ..SING });
            for at in [3.9, 7.9, 11.9, 15.0] { p.one(Points, Tic, at, 0.1, 50.0, 0.30); }
        }
        _ => {
            p.sings(Points, b, &tunes::part(&v, 0.0, 8.0), &s, Sing { up: 24.0, loud: 0.42, side: -0.3, ..SING });
            p.sings(Bow_, p.or(Lone, Flute), &tunes::moved(&tunes::part(&v, 0.0, 4.0), 2.0, 0), &s, Sing { from: 8.0, up: 12.0, loud: 0.30, how: 0.4, ..SING });
            low(p, 0.9);
            for (i, at) in [6.0, 6.25, 6.5, 6.75, 7.0, 7.25, 7.5].into_iter().enumerate() { let n = p.one(Points, Link, at, 0.1, 38.0 + i as f32, 0.12 + 0.03 * i as f32); n.side = 0.7; }
        }
    }
    p.one(Points, Switch, 7.5, 0.4, 0.0, 0.22);
    heart(p, 0.25);
}

/// **Under the square.** They go round in their own coats, over a floor on which nobody works, and over them people walk about who are going shopping. The verse, from everybody, softly; the waltz
/// from upstairs, through a grating; and it is warm. *It is the only place in the house where one could think of going out again, and it sounds like that.*
fn under_the_square(p: &mut Page) {
    p.stands_on(ground::HUNG);
    hum(p, 0.7, 0.2);
    heart(p, 0.55);
    let (soft, high) = p.or((Pipe, Fork), (Stopped, Rim));
    let k = p.which.n % 4;
    match k {
        0 => { p.sings(Pipes, soft, &HUNG.steps(), &MINOR, Sing { up: 12.0, loud: 0.30, how: 0.2, ..SING }); p.sings(Pipes, soft, &LAMP.steps(), &MINOR, Sing { from: 8.0, up: 12.0, loud: 0.34, how: 0.3, under: 1, ..SING }); }
        // somebody goes by overhead
        1 => { let v = WAIT.steps(); p.sings(On::Box, p.or(Comb, Neck), &v, &MAJOR, Sing { up: 36.0, loud: 0.15, side: 0.6, keeps: 0.75, fits: true, ..SING }); p.lays(Pipes, soft, Lay { many: 3, mid: 12.0, loud: 0.22, how: 0.2, ..LAY }); }
        2 => { p.rolls(On::Box, high, "0121", 1.0, Lay { many: 3, mid: 28.0, loud: 0.26, held: 1.6, ..LAY }); p.walks(Bow_, Bow, "b---5---", Beat { unit: QUARTER, loud: 0.26, long: 1.0, how: 0.2, ..BEAT }); }
        // the same in the major, for four bars. Then it is thought better of
        _ => { p.stands_on("C | F/C | C | G4 | Cm | Fm | Db | G4"); p.sings(On::Box, high, &HUNG.steps(), &MAJOR, Sing { up: 24.0, loud: 0.32, held: 1.4, ..SING }); p.sings(Bow_, Bow, &tunes::part(&LAMP.steps(), 0.0, 4.0), &MINOR, Sing { from: 8.0, up: 12.0, loud: 0.26, how: 0.2, ..SING }); }
    }
    // (steps, over one's head)
    let from = p.r.range(1.0, 9.0);
    for i in 0..7 { let n = p.one(Points, Clap, from + i as f32 * 0.46, 0.05, 9.0 + (i % 2) as f32, 0.09); n.side = -0.8 + 0.25 * i as f32; }
    next_door(p, 0.8);
}

// ------------------------------------------------------------------------------------------------------------------------------- the great hall

/// **The great hall**, from the balcony, a bridge, a stair. When the walls stand it is so large that nobody has to be loud in it: a chord, and a long time after it another; the tune far off, in
/// pieces; and towards the end of a stroke all of it gathers, for the walls are going to move. *Not a hall with music in it. It is the hall that is playing, and one is in there.*
fn nave(p: &mut Page) {
    let far = |p: &mut Page| {
        p.stands_on(p.or(ground::HUM, ground::NIGHT));
        hum(p, 0.8, 0.5);
        heart(p, 0.32);
        wheel(p, 0.5);
    };
    match p.k() {
        0 => walls(p),
        1 => settles(p, |p| { p.stands_on(ground::HUM); p.lays(Pipes, p.or(Pipe, Stopped), Lay { from: 11.0, many: 3, mid: 24.0, wide: 1, loud: 0.17, how: 0.2, ..LAY }); }),
        // pieces of it, from different ends of the hall
        2 => {
            far(p);
            let v = own(p).steps();
            let s = if p.black { MINOR } else { MAJOR };
            let (a, b, c) = p.or((Brass, Pipe, Chime), (Conch, Flute, Rim));
            p.sings(Horn, a, &tunes::part(&v, 0.0, 4.0), &s, Sing { from: 1.0, up: 0.0, loud: 0.34, how: 0.2, side: -0.7, ..SING });
            p.sings(Pipes, b, &tunes::part(&v, 0.0, 4.0), &s, Sing { from: 6.0, up: 24.0, loud: 0.24, side: 0.7, ..SING });
            p.sings(On::Box, c, &tunes::part(&v, 4.0, 8.0), &s, Sing { from: 11.0, up: 24.0, loud: 0.28, ..SING });
        }
        3 => {
            p.stands_on(ground::LAMENT);
            hum(p, 0.5, 0.5);
            heart(p, 0.55);
            p.lays(Pipes, p.or(Pipe, Reed), Lay { many: 3, mid: 22.0, wide: 1, loud: 0.27, how: 0.35, ..LAY });
            p.walks(Horn, p.or(Brass, Conch), "b---", Beat { unit: QUARTER, loud: 0.34, long: 0.98, how: 0.25, high: 0.0, ..BEAT });
            p.beats(Drums, p.or(Felt, Hide), "o.......|o...o...", Beat { unit: EIGHTH, high: -10.0, loud: 0.45, ..BEAT });
            let (lone, high) = p.or((Lone, 24.0), (Flute, 24.0));
            p.sings(Bow_, lone, &tunes::moved(&tunes::part(&LAMP.steps(), 0.0, 8.0), 1.0, 0), &MINOR, Sing { from: 8.0, up: high, loud: 0.34, fits: true, ..SING });
            for on in [Pipes, Horn, Bow_, Drums] { p.grows(on, &[(0.0, 0.35), (13.0, 1.15), (16.0, 0.9)]); }
        }
        4 => { hum(p, 0.7, 0.9); hinge(p, 10.0); p.stands_on(ground::NIGHT); for b in 4..16 { p.one(Heart_, Heart, b as f32, 0.4, 0.0, 0.14 + 0.012 * b as f32); } }
        // those who are left have it; the pipes hold what they hold
        5 => {
            far(p);
            p.stands_on(ground::HUNG);
            p.lays(Pipes, p.or(Pipe, Stopped), Lay { many: 3, mid: 17.0, loud: 0.19, how: 0.15, ..LAY });
            p.sings(On::Box, p.or(Fork, Rim), &HUNG.steps(), &MINOR, Sing { up: 24.0, loud: 0.20, held: 1.5, ..SING });
        }
        6 => { far(p); shops::climbs(p, 0.42); }
        // it gathers
        _ => gathers(p),
    }
}
/// The last phrase of a stroke, wherever one hears the hall: a bass that goes round and round and comes no farther, drums that find themselves, one note that rises; and four beats before the
/// end a bell, and everybody breathes in.
pub(super) fn gathers(p: &mut Page) {
    p.stands_on(p.or("C5 | C5 | Db | C5 | C5 | Db | Dø | G4 G7", "Cm | Cm | Db | Cm | Cm | Db | Fm/Ab | G4 G7"));
    hum(p, 0.6, 0.8);
    heart(p, 0.6);
    let (skin, low, bell) = p.or((Boiler, Brass, Bell), (Hide, Conch, Gong));
    p.beats(Drums, skin, "o..o..o.|o..o..o.|x..x..x.|x..x.xx.|x..x..x.|x..x.xx.|X..x..x.|X.xx.xxx", Beat { unit: EIGHTH, high: -7.0, loud: 0.48, about: 0.5, ..BEAT });
    p.walks(Horn, low, "b---b---", Beat { unit: QUARTER, loud: 0.36, long: 0.9, how: 0.4, ..BEAT });
    p.beats(Iron_, Iron, "x..x..x.", Beat { unit: EIGHTH, high: 12.0, loud: 0.20, about: 0.6, how: 0.3, ..BEAT });
    p.grows(Iron_, &[(0.0, 0.2), (15.0, 1.6)]);
    p.grows(Drums, &[(0.0, 0.5), (15.0, 1.25)]);
    p.grows(Horn, &[(0.0, 0.5), (14.0, 1.2)]);
    let hand = p.or(Rail, Lone);
    rises(p, hand, 4.0, 11.6, 23.0, 35.0, 0.30);
    p.one(Points, Edge, 11.0, 4.9, 0.0, 0.55).how = 1.0;
    p.one(Iron_, bell, 12.0, 3.0, p.or(12.0, -5.0), 0.75).how = 0.7;
}

/// **The wheels.** Eighty-four people on two wheels; every four beats the great one goes on by a hook, a bar later the small one, the other way. Two rows of notes, one of four, one of
/// three, that meet again after twelve hooks; far under them the fires; and through it, so slowly that one only notices when it is over, the house's tune. *One could watch it for hours, and that is
/// what is wrong with it.*
fn wheels(p: &mut Page) {
    let turn = |p: &mut Page, g: f32| {
        let (a, b) = p.or((Chime, Fork), (Rim, Glass));
        let four = p.or([24.0, 31.0, 28.0, 35.0], [24.0, 31.0, 27.0, 34.0]);
        let three = p.or([19.0, 26.0, 21.0], [20.0, 24.0, 17.0]);
        for i in 0..4u64 {
            let at = i as f32 * 4.0;
            // the great one; and what hangs on it swings once more, a beat and a half later
            let h = four[((p.which.n * 4 + i) % 4) as usize];
            let n = p.one(On::Box, a, at, 4.4, h, 0.32 * g); (n.side, n.how) = (-0.6, 0.4);
            let n = p.one(On::Box, a, at + 1.5, 2.2, h - 12.0, 0.15 * g); (n.side, n.how) = (-0.3, 0.4);
            // the small one, a bar behind it, the other way round
            let h = three[((p.which.n * 4 + i) % 3) as usize] + 12.0;
            let n = p.one(On::Box, b, at + 2.0, 3.6, h, 0.26 * g); n.side = 0.6;
            let n = p.one(On::Box, b, at + 3.5, 2.0, h - 12.0, 0.12 * g); n.side = 0.3;
            // (the shaft clicks)
            p.one(Points, Switch, at, 0.3, 0.0, 0.17 * g).side = -0.4;
            p.one(Points, Switch, at + 2.0, 0.3, 0.0, 0.11 * g).side = 0.4;
        }
    };
    let slow = |p: &mut Page, on: On, hand: Hand, up: f32, g: f32, side: f32| {
        // (four times as slow: a bar and a half of it to a phrase)
        let v = tunes::moved(&own(p).steps(), 4.0, 0);
        let from = (p.which.n % 4) as f32 * PAGE;
        let s = if p.black { MINOR } else { MAJOR };
        p.sings(on, hand, &tunes::part(&v, from, from + PAGE), &s, Sing { up, loud: g, how: 0.3, side, held: 1.0, ..SING });
    };
    hum(p, 0.7, 0.15);
    heart(p, 0.42);
    match p.k() {
        0 => { p.notes.clear(); walls(p); let v: Vec<Note> = { let mut q = Page::new(p.which, 7); turn(&mut q, 0.8); q.notes }; p.notes.extend(v.into_iter().filter(|n| !(12.0..15.0).contains(&n.at))); }
        1 => settles(p, |p| turn(p, 0.8)),
        2 | 6 => { turn(p, 1.0); let h = p.or(Pipe, Flute); slow(p, Pipes, h, 12.0, 0.30, 0.0); }
        // shadows go by on the wall, one in every bar
        3 => {
            p.stands_on(p.or(ground::GLASS, ground::NIGHT));
            turn(p, 0.7);
            for i in 0..8 { let c = p.chord(i as f32 * 2.0); let h = c.near([19.0, 22.0, 17.0, 24.0][i % 4]); let n = p.one(Bow_, Bow, i as f32 * 2.0, 1.9, h, 0.28); (n.side, n.how) = (if i % 2 == 0 { -0.7 } else { 0.7 }, 0.25); }
        }
        4 => { hinge(p, 14.0); turn(p, 0.6); p.notes.retain(|n| !(n.on == On::Box && n.at < 5.0)); }
        5 => { p.stands_on(ground::HUNG); turn(p, 0.5); p.notes.retain(|n| n.on != On::Box || (n.at as i32) % 4 == 0); p.lays(Pipes, p.or(Pipe, Stopped), Lay { many: 4, mid: 14.0, wide: 1, loud: 0.30, how: 0.25, ..LAY }); }
        _ => { p.notes.clear(); gathers(p); let v: Vec<Note> = { let mut q = Page::new(p.which, 7); turn(&mut q, 0.6); q.notes }; p.notes.extend(v.into_iter().filter(|n| n.at < 11.0)); }
    }
}

/// **Coat and shoes, and the letter.** She is so kind, and it is so quickly done. What the nurse used to hum, on a harmonium that creaks; a machine for writing; and on the last beat of every
/// eighth bar a stamp. *Nothing in it is wrong but the stamp.*
fn letters(p: &mut Page) {
    match p.k() {
        0 => { walls(p); return; }
        1 => { settles(p, |p| typing(p, 0.8)); return; }
        4 => { hum(p, 0.6, 0.5); hinge(p, 8.0); typing(p, 0.6); p.notes.retain(|n| n.on != Points || n.at > 7.0); return; }
        7 => { gathers(p); return; }
        _ => {}
    }
    hum(p, 0.45, 0.2);
    heart(p, 0.35);
    typing(p, 1.0);
    p.stands_on(p.or("C | F/C | C | G7 | C | F/A | Dm7 | G7", "Cm | Fm/C | Cm | G7 | Ab | Fm | Dø | G7"));
    let s = if p.black { MINOR } else { MAJOR };
    let (a, b) = p.or((Reed, Celesta), (Stopped, Neck));
    p.sings(Pipes, a, &NURSE.steps(), &s, Sing { up: 12.0, loud: 0.34, how: 0.3, under: 1, ..SING });
    // (the second time it is answered, a third higher, by somebody who has heard it too often)
    let v = tunes::moved(&NURSE.steps(), 1.0, 2);
    p.sings(On::Box, b, &v, &s, Sing { from: 8.0, up: 24.0, loud: 0.34, fits: true, ..SING });
    p.walks(Bow_, p.or(Pizz, Neck), "b..5..", Beat { unit: THIRD, loud: 0.34, long: 0.8, ..BEAT });
    p.one(Bow_, Saw, 6.0, 1.4, 5.0, 0.12);
}
fn typing(p: &mut Page, g: f32) {
    let v = p.pick(&["x.xx.x.x|xx.xx...", "xx.x.xxx|.x.xx...", "x.x.xx.x|xxxx.x.."]);
    p.beats(Points, Tic, v, Beat { unit: 0.125, till: 15.0, high: 45.0, loud: 0.15 * g, side: 0.4, about: 0.15, loose: 0.3, ..BEAT });
    for b in [3.75, 7.75, 11.75] { p.one(Points, Till, b, 0.3, 48.0, 0.16 * g).side = 0.6; }
    p.one(Iron_, Plate, 15.5, 0.5, -3.0, 0.50 * g).how = 0.1;
    p.one(Drums, p.or(Boiler, Hide), 15.5, 0.5, -2.0, 0.45 * g);
}

/// **Limbs.** A figure of four notes on bones, over and over, and it is quite cheerful. After two bars there are three of them left, and a hole where the fourth was; after four, two. Nothing else
/// changes. Meanwhile something under a great load gives, a little. *One goes on hearing the notes that are not there any more.*
fn limbs(p: &mut Page) {
    match p.k() {
        0 => { walls(p); return; }
        7 => { gathers(p); return; }
        _ => {}
    }
    let k = p.k();
    let bones = |p: &mut Page| {
        let (a, b) = p.or((Bone, Pizz), (Clap, Neck));
        let four: [f32; 4] = if p.which.n % 2 == 0 { [24.0, 31.0, 27.0, 36.0] } else { [36.0, 27.0, 31.0, 24.0] };
        // (which of them goes first, and then which)
        let mut goes = [0usize, 1, 2, 3];
        for i in (1..4).rev() { let j = p.r.below(i + 1); goes.swap(i, j); }
        for i in 0..64 {
            let at = i as f32 * 0.25;
            let left = 4 - (at / 4.0) as usize;
            let which = i % 4;
            if goes.iter().position(|g| *g == which).unwrap_or(0) >= left { continue; }
            let c = p.chord(at);
            let h = c.near(four[which]);
            let n = p.one(Points, a, at, 0.2, h, 0.36 * if i % 4 == 0 { 1.15 } else { 0.9 });
            (n.side, n.how) = ([-0.5, 0.2, 0.5, -0.1][which], 0.45);
            if i % 8 == 0 { p.one(Bow_, b, at, 0.4, h - 24.0, 0.32); }
        }
        // (and each time one comes off)
        for at in [4.0, 8.0, 12.0] { p.one(Iron_, Plate, at, 1.0, 9.0, 0.40).how = 0.3; p.one(Drums, p.or(Boiler, Hide), at, 0.6, -5.0, 0.55); p.one(Points, Vent, at + 0.05, 1.4, 0.0, 0.16); }
    };
    if k == 1 { settles(p, |p| { p.stands_on("Cm | Cm | Cm | Cm | Cm | Fm | G7 | Cm"); p.beats(Points, p.or(Bone, Clap), "x.x.x.x.", Beat { from: 9.0, unit: 0.25, high: 31.0, loud: 0.26, ..BEAT }); }); return; }
    hum(p, 0.6, 0.5);
    heart(p, 0.5);
    if k == 4 { hinge(p, 9.0); bones(p); p.notes.retain(|n| n.on != Points && n.on != Bow_ || n.at >= 8.0 || n.hand == Rim || n.hand == Rail); return; }
    p.stands_on(match k { 2 => "Cm | Cm | Fm | Cm | Ab | Fm | Dø | G7", 3 => ground::LAMENT, 5 => "Cm | Eb | Fm | G7 | Cm | C#o7 | Dø | G7", _ => ground::HUNT });
    bones(p);
    // what gives, under a load
    for at in [2.0, 7.0, 13.0] { let long = p.r.range(1.6, 3.2); let h = p.r.range(2.0, 9.0); let n = p.one(Bow_, Saw, at, long, h, 0.17); (n.to, n.how) = (h - 3.0, 0.5); }
    if k == 3 || k == 6 { p.walks(Horn, p.or(Brass, Conch), "b---", Beat { unit: QUARTER, loud: 0.32, long: 0.95, how: 0.3, ..BEAT }); }
    if k == 5 { p.sings(Pipes, p.or(Reed, Flute), &tunes::moved(&tunes::part(&HUNG.steps(), 0.0, 8.0), 2.0, 0), &MINOR, Sing { up: 12.0, loud: 0.26, fits: true, how: 0.25, ..SING }); }
}

/// **Necks.** Somebody sings the verse, one voice, and the others hold one note under it that is nearly right. Each time it gets to the last word it is not said. In the middle of the stroke the
/// note goes on by itself. *It is the only hall in which it is always quiet, for here everybody listens.*
fn necks(p: &mut Page) {
    let verse = |p: &mut Page, t: &Tune, from: f32, g: f32| {
        let v = t.steps();
        let n = v.len() - 1;
        let hand = p.or(Lone, Flute);
        p.sings(Bow_, hand, &v[..n], &MINOR, Sing { from, up: 24.0, loud: 0.42 * g, how: 0.45, fits: true, ..SING });
        // (where it ought to be: a pin, a drop)
        let at = from + v[n].at;
        p.one(Points, p.or(Tic, Clap), at, 0.05, 44.0, 0.42);
    };
    let nearly = |p: &mut Page, g: f32| {
        let hand = p.or(Rim, Rail);
        let n = p.one(Bow_, hand, 0.0, 15.5, 35.0, 0.11 * g); n.side = -0.5;
        let n = p.one(Bow_, hand, 0.0, 15.5, 36.0, 0.10 * g); (n.to, n.side) = (35.4, 0.5);
    };
    match p.k() {
        0 => walls(p),
        1 => settles(p, |p| { p.stands_on(ground::NIGHT); nearly(p, 1.0); }),
        2 | 3 => {
            p.stands_on("Cm | Fm/C | Cm | G7/C | Cm | Fm/C | Db/C | Cm");
            hum(p, 0.6, 0.4);
            nearly(p, 0.8);
            let t = if p.k() == 2 { &HUNG } else { &LAMP };
            verse(p, t, 0.0, 1.0);
            if p.k() == 3 { verse(p, &HUNG, 8.0, 0.9); p.lays(Pipes, p.or(Pipe, Stopped), Lay { from: 8.0, many: 3, mid: 12.0, loud: 0.18, how: 0.1, ..LAY }); rises(p, Rail, 10.0, 6.0, 30.0, 35.0, 0.16); }
            for b in 0..8 { p.one(Heart_, Heart, b as f32 * 2.0, 0.4, 0.0, 0.42); }
        }
        4 => { hum(p, 0.7, 1.0); hinge(p, 15.0); let n = p.one(Bow_, p.or(Lone, Flute), 1.0, 9.0, 31.0, 0.34); (n.to, n.how) = (30.0, 0.2); }
        5 | 6 => {
            // they answer one another, and nobody comes to the end
            p.stands_on(ground::HUNG);
            hum(p, 0.6, 0.7);
            let (a, b) = p.or((Pipe, Reed), (Stopped, Flute));
            for (i, (at, up, side)) in [(0.0, 24.0, -0.6), (4.0, 12.0, 0.6), (8.0, 19.0, 0.0), (12.0, 7.0, 0.3)].into_iter().enumerate() { let v = tunes::part(&HUNG.steps(), 0.0, 3.6); p.sings(Pipes, if i % 2 == 0 { a } else { b }, &v, &MINOR, Sing { from: at, up, loud: 0.28, side, fits: true, ..SING }); }
            for b in 0..16 { p.one(Heart_, Heart, b as f32, 0.4, 0.0, 0.32); }
        }
        _ => gathers(p),
    }
}

/// **Veins.** What runs through somebody runs out of them. Drops, on glass; at first so quickly that it is a figure, then slower, always at the same places, until one waits for each of them; and
/// a bass that sinks by semitones and has no floor. *One's own pulse keeps time with it. Then it does not.*
fn veins(p: &mut Page) {
    let runs = |p: &mut Page, from: f32, g: f32| {
        let (a, b) = p.or((Glass, Rim), (Glass, Wire));
        let (mut at, mut gap, mut i) = (from, 0.25f32, 0usize);
        while at < PAGE - 0.2 {
            let c = p.chord(at);
            let h = c.laid(5, 34.0, 0)[4 - i % 5];
            let n = p.one(On::Box, a, at, 1.0, h, 0.30 * g * (0.75 + 0.1 * (i % 3) as f32));
            (n.side, n.how) = (-0.6 + 0.3 * (i % 5) as f32, 0.5);
            if i % 5 == 0 { let n = p.one(Pipes, b, at, (gap * 5.0).max(1.0), h - 24.0, 0.16 * g); n.side = 0.4; }
            at += gap;
            gap *= 1.052;
            i += 1;
        }
    };
    match p.k() {
        0 => walls(p),
        1 => settles(p, |p| { p.stands_on(ground::LAMENT); runs(p, 9.0, 0.7); }),
        2 | 5 => { p.stands_on(ground::LAMENT); hum(p, 0.55, 0.5); runs(p, 0.0, 1.0); p.walks(Bow_, p.or(Bow, Lone), "b---", Beat { unit: QUARTER, loud: 0.34, long: 1.0, how: 0.25, ..BEAT }); heart(p, 0.45); }
        3 | 6 => {
            p.stands_on(p.or(ground::GLASS, ground::NIGHT));
            hum(p, 0.55, 0.6);
            // (it is caught in something; one hears it fill)
            p.lays(Pipes, Rim, Lay { many: 4, mid: 22.0, wide: 1, loud: 0.22, how: 0.4, ..LAY });
            for i in 0..5 { let at = i as f32 * 3.0 + p.r.range(0.2, 1.4); let (h, side) = (p.pick(&[36.0, 43.0, 46.0, 39.0]), p.r.range(-0.7, 0.7)); let n = p.one(On::Box, Glass, at, 1.5, h, 0.30); (n.side, n.how) = (side, 0.8); }
            p.walks(Horn, p.or(Brass, Conch), "b-------", Beat { unit: QUARTER, loud: 0.24, long: 0.95, how: 0.15, ..BEAT });
            // a heart that is losing the beat
            for (i, b) in [0.0, 1.0, 2.0, 3.0, 4.06, 5.1, 6.2, 7.36, 8.6, 9.9, 11.4, 13.2].into_iter().enumerate() { p.one(Heart_, Heart, b, 0.4, 0.0, 0.62 - 0.035 * i as f32); }
        }
        4 => { hum(p, 0.7, 1.0); p.stands_on(ground::NIGHT); hinge(p, 10.0); runs(p, 5.0, 0.7); }
        _ => gathers(p),
    }
}

/// **Lights.** Six tuning forks, one chord. With every bar somebody lays a finger on one of them. When there is one left it stands there for a while, by itself, very clear; and then all six are
/// struck again. *One sees it, whichever way one looks.*
fn lights(p: &mut Page) {
    let row = |p: &mut Page, from: f32, g: f32| {
        let hand = p.or(Fork, Rim);
        let mut v = p.chord(from).laid(6, 28.0, 1);
        // (from the outside to the middle, or from the top)
        if p.chance(0.5) { v.reverse(); } else { v = vec![v[0], v[5], v[1], v[4], v[2], v[3]]; }
        for (i, h) in v.iter().enumerate() {
            let long = (i as f32 + 1.0) * 2.0;
            let n = p.one(On::Box, hand, from, long, *h, 0.32 * g);
            n.side = -0.75 + 0.3 * i as f32;
            // (it goes out)
            if from + long < PAGE { p.one(Points, Switch, from + long, 0.2, 0.0, 0.17 * g).side = -0.75 + 0.3 * i as f32; }
        }
    };
    match p.k() {
        0 => walls(p),
        1 => settles(p, |p| { p.stands_on(ground::GLASS); row(p, 9.0, 0.8); }),
        2 | 5 => {
            p.stands_on(p.or("CM9 | CM9 | CM9 | CM9 | CM9 | CM9 | CM9 | CM9", "Cm9 | Cm9 | Cm9 | Cm9 | Cm9 | Cm9 | Cm9 | Cm9"));
            hum(p, 0.65, 0.3);
            row(p, 0.0, 1.0);
            p.one(Bow_, Rail, 6.0, 9.0, 38.0, 0.12).to = 37.0;
        }
        3 => {
            // the current: what a wire hums, note upon note, as if somebody turned it up
            p.stands_on(ground::HUM);
            hum(p, 0.8, 0.3);
            let hand = p.or(Pipe, Flute);
            for (i, h) in [0.0, 12.0, 19.0, 24.0, 28.0, 31.0, 33.7, 36.0].into_iter().enumerate() { let n = p.one(Pipes, if i < 3 { Reed } else { hand }, i as f32 * 1.5, 14.0 - i as f32 * 1.5, h, 0.26 - 0.018 * i as f32); (n.side, n.how) = (-0.6 + 0.17 * i as f32, 0.2); }
            for b in 0..16 { p.one(Points, Tic, b as f32 + 0.5, 0.05, 50.0, 0.10); }
        }
        4 => { hum(p, 0.4, 0.9); hinge(p, 6.0); p.stands_on(ground::GLASS); row(p, 4.0, 0.9); }
        6 => { p.stands_on(ground::GLASS); hum(p, 0.5, 0.4); p.rolls(On::Box, p.or(Celesta, Glass), "0213243546", 0.25, Lay { many: 7, mid: 34.0, wide: 0, loud: 0.24, held: 2.0, ..LAY }); p.lays(Bow_, Bow, Lay { many: 3, mid: 14.0, wide: 1, loud: 0.24, how: 0.2, ..LAY }); heart(p, 0.35); }
        _ => gathers(p),
    }
}

/// **Wires.** A wheel turns against three of them, and one of the three rattles. What it plays is what those sing who hang there, for it is out of them that it has been wound; now and then one
/// runs out, from the top to the very bottom, and somebody puts in the next. *A fair in a village where nobody lives.*
fn wires(p: &mut Page) {
    let drone = |p: &mut Page, g: f32| {
        for (h, w, s) in [(0.0, 0.34, -0.4), (7.0, 0.22, 0.4), (12.0, 0.18, 0.1)] { let n = p.one(Pipes, Gurdy, 0.0, 16.2, h, w * g); (n.side, n.how) = (s, 0.35); }
        // (the bridge that is loose: with the turn of the wrist)
        p.beats(Points, Paper, "x.xx.x..", Beat { unit: EIGHTH, high: 12.0, loud: 0.13 * g, long: 0.10, side: -0.3, about: 0.05, how: 0.9, ..BEAT });
    };
    let runs_out = |p: &mut Page, from: f32| {
        // from the top to the bottom, faster and faster
        let (mut at, mut gap) = (from, 0.24f32);
        let s = MINOR;
        for i in 0..40 { let h = Step { at: 0.0, long: 0.0, step: 28 - i, off: 0 }.high(&s); if at >= PAGE { break; } let n = p.one(On::Box, p.or(Wire, Neck), at, 0.3, h, 0.30); n.side = 0.8 - 0.04 * i as f32; at += gap; gap = (gap * 0.94).max(0.055); }
    };
    match p.k() {
        0 => walls(p),
        1 => settles(p, |p| { p.stands_on("Cm | Cm | Cm | Cm | Cm | Cm | Cm | Cm"); for (h, w) in [(0.0, 0.3), (7.0, 0.2)] { p.one(Pipes, Gurdy, 9.0, 7.2, h, w); } }),
        2 | 5 => {
            p.stands_on("Cm | Cm | Cm | Cm | Cm | Cm | Cm | Cm");
            hum(p, 0.4, 0.3);
            drone(p, 1.0);
            let (t, u) = if p.k() == 2 { (&HUNG, &LAMP) } else { (&LAMP, &HUNG) };
            p.sings(Bow_, Gurdy, &t.steps(), &DORIAN, Sing { up: 24.0, loud: 0.38, how: 0.8, side: 0.2, ..SING });
            p.sings(Bow_, Gurdy, &u.steps(), &DORIAN, Sing { from: 8.0, up: 24.0, loud: 0.40, how: 0.9, side: 0.2, under: 1, ..SING });
            p.beats(Drums, p.or(Tin, Hide), "x..o..x.", Beat { unit: EIGHTH, high: 10.0, loud: 0.20, ..BEAT });
        }
        3 | 6 => { p.stands_on("Cm | Cm | Bb/C | Bb/C | Ab/C | Ab/C | Cm | Cm"); hum(p, 0.5, 0.4); drone(p, 0.7); let from = p.r.range(1.0, 6.0); runs_out(p, from); p.rolls(On::Box, Wire, "0.1.2.1.", 0.25, Lay { till: from.max(1.0), many: 3, mid: 24.0, loud: 0.26, ..LAY }); heart(p, 0.4); }
        4 => { hum(p, 0.6, 0.9); hinge(p, 8.0); runs_out(p, 6.0); }
        _ => { gathers(p); drone(p, 0.6); }
    }
}

/// **The floor.** Two presses, twenty-one metres high, and they fall in turn, left, right, every fourth beat, as if something walked. The brass has a tune of three notes that goes with that. In
/// the second half the house's own tune comes under it, and each time it comes there is less of it: its steps grow smaller, until all of it lies on one note. *It is so slow that one could get
/// out of the way.*
fn teeth(p: &mut Page) {
    let falls = |p: &mut Page, g: f32| {
        let (skin, low) = p.or((Boiler, Brass), (Hide, Conch));
        for i in 0..4 {
            let (at, side) = (i as f32 * 4.0, if i % 2 == 0 { -0.75 } else { 0.75 });
            for (h, w) in [(-10.0, 1.05), (-3.0, 0.5)] { p.one(Drums, skin, at, 1.0, h, w * g).side = side; }
            let n = p.one(Iron_, Iron, at, 2.5, p.chord(at).bass as f32 - 12.0, 0.62 * g); (n.side, n.how) = (side, 0.9);
            p.one(Horn, low, at, 1.7, p.chord(at).bass as f32, 0.46 * g).side = side * 0.6;
            // (what is let out of them afterwards)
            p.one(Points, Vent, at + 1.0, 2.2, 0.0, 0.20 * g).side = side;
        }
    };
    let small = |p: &mut Page, g: f32| p.beats(Iron_, p.or(Anvil, Iron), "..x...x.|..x..xx.", Beat { unit: EIGHTH, high: p.or(31.0, 19.0), loud: 0.20 * g, about: 0.8, how: 0.3, ..BEAT });
    match p.k() {
        0 => { walls(p); let mut q = Page::new(p.which, 3); q.stands_on(ground::TEETH); falls(&mut q, 0.7); p.notes.extend(q.notes); }
        1 => settles(p, |p| { p.stands_on(ground::TEETH); falls(p, 0.9); }),
        2 | 5 => {
            p.stands_on(ground::TEETH);
            hum(p, 0.5, 0.7);
            falls(p, 1.0);
            small(p, 1.0);
            let hand = p.or(Brass, Conch);
            p.sings(Horn, hand, &TEETH.steps(), &PHRYGIAN, Sing { up: 0.0, loud: 0.46, how: 0.6, held: 0.9, ..SING });
            p.sings(Horn, hand, &TEETH.steps(), &PHRYGIAN, Sing { up: 7.0, loud: 0.30, how: 0.6, held: 0.9, side: 0.4, ..SING });
            if p.k() == 5 { p.beats(Drums, Snare, "....x.......x.xx", Beat { unit: 0.125, high: 12.0, loud: 0.24, ..BEAT }); }
        }
        3 | 6 => {
            // the tune is pressed
            p.stands_on(p.or(ground::HOUSE, ground::HOUSE_K));
            hum(p, 0.5, 0.8);
            falls(p, 0.9);
            let s = if p.black { MINOR } else { MAJOR };
            let v = tunes::part(&own(p).steps(), 0.0, 4.0);
            for i in 0..4 { let much = [0.0, 0.4, 0.72, 1.0][i]; let hand = p.or(Reed, Stopped); p.sings(Pipes, hand, &pressed(&v, much), &s, Sing { from: i as f32 * 4.0, up: 12.0 - 1.5 * i as f32, loud: 0.34 + 0.05 * i as f32, how: 0.3 + 0.2 * i as f32, side: 0.0, held: 0.98, ..SING }); }
            small(p, 0.7);
        }
        4 => { hum(p, 0.7, 1.0); p.stands_on(ground::TEETH); hinge(p, 5.0); falls(p, 0.9); p.notes.retain(|n| n.at < 0.5 || n.at >= 7.9 || n.on == Ground || n.on == Bow_); }
        _ => { gathers(p); falls(p, 0.7); }
    }
    if p.k() != 0 { heart(p, 0.5); }
}

/// **The fires.** Three and three and two, on the ends of boilers. A chant of five notes in bare fifths, as old as anything one can sing. When the ladle goes overhead the sun comes up: out of the
/// lowest note a whole chord unfolds, far too beautiful, burns for two bars, and goes out from above. Every fourth stroke the furnace is tapped. *One would like to kneel, and that is what frightens
/// one.*
fn fires(p: &mut Page) {
    let drums = |p: &mut Page, g: f32| {
        if p.black { p.beats(Drums, Hide, "X..x..x.|X..x.xx.|X..x..x.|X.xx.xxx", Beat { unit: EIGHTH, high: -5.0, loud: 0.62 * g, about: 0.6, how: 0.5, ..BEAT }); p.beats(Drums, Hide, "o.oo.oo.", Beat { unit: EIGHTH, high: 4.0, loud: 0.26 * g, side: 0.5, about: 0.4, ..BEAT }); }
        else { p.beats(Drums, Boiler, "X..x..x.", Beat { unit: EIGHTH, high: -7.0, loud: 0.62 * g, about: 0.5, how: 0.5, ..BEAT }); p.beats(Drums, Boiler, "..o..o.o|..o..ooo", Beat { unit: EIGHTH, high: 2.0, loud: 0.30 * g, side: 0.4, about: 0.4, ..BEAT }); }
        p.beats(Iron_, Anvil, "x.......|x.....x.", Beat { unit: EIGHTH, high: 24.0, loud: 0.26 * g, about: 0.6, how: 0.6, ..BEAT });
    };
    let chant = |p: &mut Page, g: f32, up: f32| {
        let (a, b) = p.or((Brass, Pipe), (Conch, Reed));
        let v = FIRE.steps();
        p.sings(Horn, a, &v, &PHRYGIAN, Sing { up, loud: 0.60 * g, how: 0.7, side: -0.2, ..SING });
        p.sings(Horn, a, &v, &PHRYGIAN, Sing { up: up + 7.0, loud: 0.42 * g, how: 0.7, side: 0.3, ..SING });
        p.sings(Pipes, b, &v, &PHRYGIAN, Sing { up: up + 12.0, loud: 0.34 * g, how: 0.5, ..SING });
        p.sings(Pipes, b, &v, &PHRYGIAN, Sing { up: up + 24.0, loud: 0.20 * g, how: 0.5, ..SING });
    };
    match p.k() {
        0 => { walls(p); if p.stroke() % 4 == 0 { tapped(p); } }
        1 => settles(p, |p| { p.stands_on(ground::FIRE); let mut q = Page::new(p.which, 5); q.beats(Drums, p.or(Boiler, Hide), "x..x..x.", Beat { from: 9.0, unit: EIGHTH, high: -7.0, loud: 0.4, ..BEAT }); p.notes.extend(q.notes); }),
        2 | 5 => { p.stands_on(ground::FIRE); hum(p, 0.5, 0.6); drums(p, 1.0); chant(p, 1.0, 0.0); }
        3 => {
            // embers: what jumps, and dies
            p.stands_on("C5 | C5 | Db | Db | C5 | C5 | Bbm | Bbm");
            hum(p, 0.7, 0.7);
            drums(p, 0.45);
            for i in 0..26 { let at = i as f32 * 0.6 + p.r.range(0.0, 0.5); let c = p.chord(at); let (h, loud, side) = (c.near(p.r.range(36.0, 52.0)), p.r.range(0.08, 0.24), p.r.range(-0.9, 0.9)); let n = p.one(On::Box, p.or(Glass, Link), at, 0.4, h, loud); (n.side, n.how) = (side, 0.3); }
            rises(p, Bow, 8.0, 7.5, 12.0, 13.0, 0.36);
        }
        4 => { hum(p, 0.7, 1.0); hinge(p, 4.0); p.stands_on(ground::FIRE); let mut q = Page::new(p.which, 9); q.beats(Drums, p.or(Boiler, Hide), "x..x..x.", Beat { from: 8.0, unit: EIGHTH, high: -7.0, loud: 0.5, ..BEAT }); q.grows(Drums, &[(8.0, 0.3), (16.0, 1.2)]); p.notes.extend(q.notes); }
        6 => sun(p),
        _ => { gathers(p); let mut q = Page::new(p.which, 11); q.stands_on(ground::FIRE); let v = tunes::part(&FIRE.steps(), 0.0, 8.0); let h = q.or(Pipe, Reed); q.sings(Pipes, h, &v, &PHRYGIAN, Sing { up: 12.0, loud: 0.34, how: 0.5, ..SING }); p.notes.extend(q.notes); }
    }
    if p.k() != 0 && p.k() != 1 { heart(p, 0.6); }
}
/// The ladle goes overhead.
fn sun(p: &mut Page) {
    p.stands_on("C~ | C~ | C~ | C~ | C | C | C! | C!");
    hum(p, 0.9, 0.2);
    let (a, b, c) = p.or((Brass, Pipe, Bow), (Conch, Reed, Bow));
    for (i, h) in [0.0, 7.0, 12.0, 16.0, 19.0, 24.0, 28.0, 31.0, 36.0].into_iter().enumerate() {
        let at = i as f32 * 0.9;
        let hand = if i < 3 { a } else if i < 6 { c } else { b };
        let on = if i < 3 { Horn } else if i < 6 { Bow_ } else { Pipes };
        let n = p.one(on, hand, at, 12.6 - at - 0.25 * i as f32, h, 0.40 - 0.014 * i as f32);
        (n.side, n.how) = ([-0.3, 0.3, 0.0, -0.6, 0.6, 0.0, -0.4, 0.4, 0.0][i], 0.45 + 0.04 * i as f32);
    }
    p.one(Points, Edge, 4.0, 4.0, 0.0, 0.50).how = 1.0;
    p.one(Iron_, p.or(Gong, Gong), 8.0, 6.0, 0.0, 0.55).how = 0.9;
    p.one(Drums, p.or(Boiler, Hide), 8.0, 1.0, -9.0, 0.9);
    // (and is gone: what stays is the iron)
    for (h, g) in [(-1.0, 0.40), (5.0, 0.26), (10.0, 0.22)] { p.one(Iron_, Iron, 12.6, 3.0, h, g).how = 1.0; }
}
/// The old lady is tapped: once in four strokes, on the beat on which the walls move.
fn tapped(p: &mut Page) {
    p.one(Points, Vent, 0.0, 7.0, 0.0, 0.55).how = 1.0;
    p.one(Iron_, Gong, 0.0, 8.0, -5.0, 0.8).how = 1.0;
    for (i, h) in [0.0, 7.0, 12.0].into_iter().enumerate() { p.one(Horn, Hooter, 0.0, 7.0, h, 0.40 - 0.05 * i as f32).side = [-0.5, 0.0, 0.5][i]; }
}

/// **The Knife Edge.** Somebody sits down opposite themselves. One line, on one string; opposite, on another, the same line turned over, note against note, so that the two go apart when they ought
/// to meet. Six bolts, one a beat. Then a quarter turn to the left; and the one has the tune of the other. *It is a duet, and one knows both voices.*
fn knife(p: &mut Page) {
    let two = |p: &mut Page, from: f32, till: f32, g: f32, turned: bool| {
        let v = HOUSE.steps();
        let (a, b) = (tunes::part(&v, from, till), tunes::part(&tunes::mirror(&v), from, till));
        let (a, b) = if turned { (b, a) } else { (a, b) };
        let (x, y) = p.or((Lone, Reed), (Lone, Flute));
        let s = if p.black { MINOR } else { MAJOR };
        p.sings(Bow_, x, &a, &s, Sing { from, up: 24.0, loud: 0.40 * g, how: 0.4, side: -0.55, ..SING });
        p.sings(Pipes, y, &b, &s, Sing { from, up: 12.0, loud: 0.34 * g, how: 0.35, side: 0.55, ..SING });
    };
    match p.k() {
        0 => walls(p),
        1 => settles(p, |p| { p.stands_on("C | Em | C | Em | C | Em | Am7 | Em"); }),
        2 | 6 => { p.stands_on(p.or("CM7 | Em | CM7 | Em | Am7 | CM7 | G6 | CM7", "Cm7 | Eb | Cm7 | Eb | Ab | Cm7 | Fm7 | Cm7")); hum(p, 0.45, 0.2); two(p, 0.0, PAGE, 1.0, false); for b in 0..8 { p.one(Heart_, Heart, b as f32 * 2.0, 0.4, 0.0, 0.34); } }
        // the bolts, and the quarter turn
        3 => {
            p.stands_on(p.or("CM7 | Em | CM7 | Em | Am7 | CM7 | B! | B!", "Cm7 | Eb | Cm7 | Eb | Ab | Cm7 | B! | B!"));
            hum(p, 0.45, 0.4);
            two(p, 0.0, 6.0, 0.9, false);
            for i in 0..6 { let n = p.one(Iron_, Iron, 6.0 + i as f32, 0.8, 12.0 + [0.0, 6.0, 1.0, 7.0, 2.0, 8.0][i], 0.36); (n.side, n.how) = ([-0.4, 0.4][i % 2], 0.2); p.one(Points, p.or(Switch, Clap), 6.0 + i as f32, 0.2, 30.0, 0.20); }
            p.one(Iron_, Plate, 12.0, 2.0, 2.0, 0.60).how = 0.5;
            p.one(Drums, p.or(Boiler, Hide), 12.0, 1.0, -7.0, 0.7);
            let n = p.one(Bow_, Lone, 12.2, 3.6, 28.0, 0.24); (n.to, n.how) = (23.0, 0.2);
        }
        4 => { hum(p, 0.6, 0.9); hinge(p, 6.0); p.stands_on(p.or("CM7 | Em | CM7 | Em | Am7 | CM7 | G6 | CM7", "Cm7 | Eb | Cm7 | Eb | Ab | Cm7 | Fm7 | Cm7")); two(p, 8.0, PAGE, 0.7, true); }
        5 => { p.stands_on(p.or("CM7 | Em | CM7 | Em | Am7 | CM7 | G6 | CM7", "Cm7 | Eb | Cm7 | Eb | Ab | Cm7 | Fm7 | Cm7")); hum(p, 0.45, 0.4); two(p, 0.0, PAGE, 0.9, true); p.rolls(On::Box, p.or(Celesta, Glass), "0.1.2.1.", 0.25, Lay { many: 3, mid: 34.0, loud: 0.14, ..LAY }); }
        _ => gathers(p),
    }
}

/// **Where somebody is made a second time.** A tune, and a hair behind it the same tune. First one hears that there are two of them. Then the second is exactly as far behind as the first is ahead.
/// In the last bars they are together, and nobody could say which was which. *It is beautiful, and one counts the voices.*
fn copy(p: &mut Page) {
    if p.k() == 0 { walls(p); return; }
    if p.k() == 7 { gathers(p); return; }
    let near = [0.0, 0.75, 0.5, 0.25, 0.16, 0.08, 0.0, 0.0][p.k() as usize];
    p.stands_on(p.or(ground::GLASS, ground::NIGHT));
    if p.k() == 1 { settles(p, |p| p.stands_on(ground::GLASS)); return; }
    hum(p, 0.5, 0.3);
    if p.k() == 4 { hinge(p, 6.0); }
    let hand = p.or(Celesta, Glass);
    let v = tunes::moved(&NURSE.steps(), 1.0, 0);
    let from = if p.k() == 4 { 8.0 } else { 0.0 };
    for at in [from, 8.0] {
        if at == 8.0 && from == 8.0 && p.notes.iter().any(|n| n.on == On::Box) { break; }
        p.sings(On::Box, hand, &v, &DORIAN, Sing { from: at, up: 36.0, loud: 0.34, side: -0.6, fits: true, ..SING });
        p.sings(On::Box, hand, &v, &DORIAN, Sing { from: at + near, up: 36.0, loud: 0.30, side: 0.6, fits: true, ..SING });
    }
    p.lays(Bow_, Bow, Lay { from, many: 3, mid: 14.0, wide: 1, loud: 0.22, how: 0.2, ..LAY });
    p.beats(Points, Tic, "x...x..x", Beat { unit: EIGHTH, high: 52.0, loud: 0.10, about: 0.5, ..BEAT });
}

// ------------------------------------------------------------------------------------------------------------------------------- above, below and behind

/// **The control room.** Six windows, and behind the glass all of it goes on without a sound. In here the house's tune is as large as a watch: quick, clean, in canon with itself, and very pleased. Now and
/// then something of one of the halls goes by in it, no larger than that. *Here one does not have to look anybody in the face, and one hears how pleasant that is.*
fn desk(p: &mut Page) {
    p.stands_on(p.or(ground::DESK, "Cm | Cm6 | CmM7 | Ab | Fm/C | Cm/Eb | Fm7 | G4"));
    let (a, b, c) = p.or((Celesta, Fork, Comb), (Glass, Rim, Wire));
    let s = if p.black { MINOR } else { LYDIAN };
    hum(p, 0.22, 0.1);
    p.beats(Points, Tick, "xo", Beat { unit: EIGHTH, loud: 0.15, about: 0.0, loose: 0.02, side: 0.3, ..BEAT });
    let k = p.which.n % 5;
    let v = DESK.steps();
    match k {
        0 => { p.sings(On::Box, a, &v, &s, Sing { up: 36.0, loud: 0.34, fits: true, ..SING }); p.walks(On::Box, b, "b---5---", Beat { unit: QUARTER, high: 24.0, loud: 0.26, long: 1.0, ..BEAT }); }
        // in canon, two beats behind
        1 => { p.sings(On::Box, a, &v, &s, Sing { up: 36.0, till: 15.0, loud: 0.30, side: -0.5, fits: true, ..SING }); p.sings(On::Box, a, &v, &s, Sing { from: 2.0, up: 24.0, loud: 0.26, side: 0.5, fits: true, ..SING }); }
        // the great tune on forks; and the little wheel goes on
        2 => { let o = own(p); let m = if p.black { MINOR } else { MAJOR }; p.sings(On::Box, b, &o.steps(), &m, Sing { up: 24.0, loud: 0.36, held: 1.2, ..SING }); p.sings(On::Box, c, &tunes::mirror(&o.steps()), &m, Sing { up: 36.0, loud: 0.20, side: 0.5, ..SING }); p.rolls(Points, a, "0.2.1.2.", EIGHTH, Lay { many: 3, mid: 40.0, loud: 0.10, ..LAY }); }
        // one looks at one hall after another: two bars of each, through a keyhole
        3 => {
            let of: [(&[Step], &tunes::Scale, Hand, f32); 4] = [(&tunes::part(&FIRE.steps(), 0.0, 4.0), &PHRYGIAN, Reed, 24.0), (&tunes::part(&STAFF.steps(), 0.0, 4.0), &MAJOR, Bone, 36.0), (&tunes::part(&HUNG.steps(), 0.0, 4.0), &MINOR, Fork, 36.0), (&tunes::part(&own_made(p).steps(), 0.0, 4.0), &s, c, 36.0)];
            for (i, (v, m, h, up)) in of.into_iter().enumerate() { p.sings(On::Box, h, v, m, Sing { from: i as f32 * 4.0, up, loud: 0.26, side: [-0.6, 0.5, -0.2, 0.6][i], ..SING }); p.one(Points, Switch, i as f32 * 4.0, 0.2, 0.0, 0.24); }
        }
        // and one's hand lies on the wheel. Nothing but the clock
        _ => { p.sings(On::Box, b, &tunes::moved(&tunes::part(&v, 0.0, 4.0), 2.0, 0), &s, Sing { up: 24.0, loud: 0.30, held: 1.6, fits: true, ..SING }); let n = p.one(Bow_, Rim, 9.0, 6.0, 35.0, 0.12); n.side = 0.4; }
    }
    for b in 0..16 { if b % 4 == 0 { p.one(Heart_, Heart, b as f32, 0.4, 0.0, 0.22); } }
}

/// **The lift.** Out of a loudspeaker as large as a plate, very obliging: the house's tune, as one has it played to one when one buys gloves. It goes on without a word past everything one sees through
/// the door. *Whoever smiles hears two floors later that nobody else does.*
fn lift(p: &mut Page) {
    p.stands_on(p.or("CM7 | Am7 | Dm7 | G7 | Em7 | Am7 | Dm7 | G7", "Cm9 | Fm7 | Bb7 | EbM7 | AbM7 | Dø | G7 | Cm9"));
    let s = if p.black { MINOR } else { MAJOR };
    // a small foxtrot, or a bossa, by turns
    let bossa = p.which.n % 2 == 1;
    p.beats(Points, Brush, if bossa { "xoxoxoxo" } else { "x.xox.xo" }, Beat { unit: EIGHTH, loud: 0.20, long: 0.12, about: 0.1, how: 0.6, ..BEAT });
    p.beats(Points, Clap, if bossa { "x..x..x...x..x.." } else { "..x...x." }, Beat { unit: EIGHTH, high: 43.0, loud: 0.12, about: 0.05, ..BEAT });
    p.walks(Bow_, Pizz, if bossa { "b..55..b" } else { "b.5.b.3." }, Beat { unit: EIGHTH, loud: 0.40, long: 0.9, ..BEAT });
    p.beats(Drums, Felt, if bossa { "x..xx..x" } else { "x...x..." }, Beat { unit: EIGHTH, high: -5.0, loud: 0.26, ..BEAT });
    for at in 0..8 { let c = p.chord(at as f32 * 2.0); for (j, t) in if bossa { vec![0.5, 1.25] } else { vec![0.5, 1.5] }.into_iter().enumerate() { for h in c.laid(4, 19.0, 0) { p.one(Pipes, p.or(Upright, Celesta), at as f32 * 2.0 + t, 0.22, h, 0.20 - 0.03 * j as f32); } } }
    let hand = match p.which.n % 4 { 0 => p.or(Barrel, Flute), 1 => Celesta, 2 => p.or(Paper, Stopped), _ => Upright };
    let v = own(p).steps();
    // (played by somebody who has played it four thousand times: a little before the beat, and with a turn in it)
    let v: Vec<Step> = v.iter().map(|q| Step { at: (q.at - if q.at.fract() == 0.0 && (q.at as i32) % 4 == 2 { 0.25 } else { 0.0 }).max(0.0), ..*q }).collect();
    p.sings(On::Box, hand, &v, &s, Sing { up: 24.0, loud: 0.40, how: 0.4, held: 0.8, fits: true, ..SING });
}

/// **Below everything.** Slag, water, and one lamp. Whole tones that sink and never arrive; drops; something that turns over. *There is nobody here. That was a comfort until one thought about it.*
fn below(p: &mut Page) {
    p.stands_on(ground::DEEP);
    hum(p, 1.0, 1.0);
    heart(p, 0.8);
    let hand = p.or(Bow, Rim);
    p.lays(Bow_, hand, Lay { many: 2, mid: 2.0, wide: 1, loud: 0.26, how: 0.15, ..LAY });
    for _ in 0..3 { let at = p.r.range(0.5, 14.0); let (h, s) = (p.pick(&[40.0, 44.0, 48.0, 38.0]), p.r.range(-0.9, 0.9)); let n = p.one(On::Box, Glass, at, 1.0, h, 0.20); (n.side, n.how) = (-s, 0.9); let n = p.one(On::Box, Glass, at + 0.42, 1.0, h - 4.0, 0.09); n.side = s; }
    let at = p.r.range(2.0, 9.0);
    let n = p.one(Bow_, Saw, at, 4.0, -5.0, 0.24); (n.to, n.how) = (-9.0, 0.8);
    next_door(p, 1.0);
    match p.which.n % 4 {
        1 => { let v = tunes::moved(&tunes::part(&HUNG.steps(), 0.0, 4.0), 4.0, 0); p.sings(Pipes, p.or(Reed, Stopped), &v, &MINOR, Sing { up: 0.0, loud: 0.20, how: 0.1, ..SING }); }
        3 => { let n = p.one(Horn, p.or(Brass, Conch), 6.0, 7.0, -7.0, 0.30); (n.to, n.how) = (-8.0, 0.1); }
        2 => { for i in 0..4 { let n = p.one(Points, Breath, 2.0 + i as f32 * 3.4, 1.6, 0.0, 0.16); (n.how, n.side) = ((i % 2) as f32, 0.7); } }
        _ => {}
    }
}

/// **Behind the boxes.** The same storeys, from behind, where nobody has been asked in. A belt goes by at the height of one's chest; the great heart is nearer than in front; somebody on the other side of
/// a wall whistles at their work. *One is to walk faster.*
fn alley(p: &mut Page) {
    p.stands_on("Cm | Cm | Cm | Db | Cm | Cm | F#o7 | G7");
    hum(p, 0.8, 0.8);
    heart(p, 0.85);
    // the belt: over its rollers, a joint in it once round
    p.beats(Points, Brush, "o.oo.oo.", Beat { unit: EIGHTH, loud: 0.16, long: 0.12, side: -0.6, about: 0.1, how: 0.1, ..BEAT });
    p.beats(Points, Clap, "......x.........", Beat { unit: EIGHTH, high: 20.0, loud: 0.20, side: -0.6, about: 0.05, ..BEAT });
    p.beats(Bow_, p.or(Pizz, Neck), "x..x..x.|x..x....", Beat { unit: EIGHTH, high: 0.0, loud: 0.34, about: 0.1, ..BEAT });
    match p.which.n % 4 {
        // through the wall
        0 => { p.sings(Pipes, p.or(Stopped, Flute), &tunes::part(&STAFF.steps(), 0.0, 8.0), &MAJOR, Sing { from: 4.0, up: 24.0, loud: 0.16, side: 0.7, how: 0.1, ..SING }); }
        1 => { rises(p, Rail, 3.0, 9.0, 24.0, 30.0, 0.17); p.one(Iron_, Iron, 12.5, 2.0, -7.0, 0.36).how = 0.9; }
        2 => { p.lays(Bow_, Bow, Lay { from: 4.0, till: 14.0, many: 2, mid: 10.0, loud: 0.22, how: 0.1, ..LAY }); for at in [5.0, 9.5] { p.one(Points, Link, at, 0.1, 40.0, 0.18).side = 0.8; } }
        _ => { let n = p.one(Points, Vent, 5.0, 3.0, 0.0, 0.16); n.side = -0.8; p.sings(On::Box, p.or(Comb, Rim), &tunes::part(&HUNG.steps(), 0.0, 2.0), &MINOR, Sing { from: 10.0, up: 36.0, loud: 0.13, side: 0.6, ..SING }); }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- how it stands with one

/// **Somebody looks for one.** The tune breaks off in the middle; one long note begins, as thin as a wire, and rises, by less than one can name; and under it whoever works there taps, in a good mood,
/// a little out of step. *One stands still because the music does.*
fn watched(p: &mut Page) {
    // (whatever sings does not get beyond the first bars; whatever beats goes on)
    p.notes.retain(|n| !matches!(n.on, On::Box | Horn) || n.at < 1.5);
    for n in p.notes.iter_mut().filter(|n| n.on == Pipes) { n.loud *= 0.5; }
    p.notes.retain(|n| n.on != Bow_);
    let hand = p.or(Rail, Lone);
    let from = 35.0 + (p.which.n % 4) as f32 * 0.5;
    let n = p.one(Bow_, hand, 0.0, 16.4, from, 0.24); (n.to, n.how, n.side) = (from + 1.0, 0.3, -0.3);
    let n = p.one(Bow_, hand, 0.0, 16.4, from - 11.0, 0.18); (n.to, n.how, n.side) = (from - 11.5, 0.3, 0.4);
    p.lays(Bow_, Bow, Lay { many: 2, mid: 5.0, loud: 0.20, how: 0.1, ..LAY });
    let v = tunes::part(&STAFF.steps(), if p.which.n % 2 == 0 { 0.0 } else { 8.0 }, if p.which.n % 2 == 0 { 4.0 } else { 12.0 });
    let at = 6.0 + p.r.below(3) as f32 * 2.0;
    let hand = p.or(Bone, Clap);
    p.sings(Points, hand, &v, &MAJOR, Sing { from: at, up: 24.0, loud: 0.26, side: 0.6, keeps: 0.9, ..SING });
}

/// **Somebody is after one.** Twice as fast, on the feet of whoever it is: eighths in the wires and on the skins; the hooter and its fifths; a bass that climbs by a third every two bars and is after
/// eight of them where it was. It has the staff's tune in it, and the house's, one on top of the other. *There is no way out of it upward. That is what it says, and one runs.*
fn hunt(p: &mut Page, _hall: Hall) {
    p.stands_on(ground::HUNT);
    let (low, skin, high) = p.or((Bow, Boiler, Brass), (Neck, Hide, Conch));
    hum(p, 0.5, 1.0);
    let n = p.which.n;
    // the feet
    p.walks(Bow_, low, "bbbb5bb7|bbbb7b5b", Beat { unit: 0.25, high: 0.0, loud: 0.42, long: 0.7, how: 0.75, side: -0.2, ..BEAT });
    p.walks(Bow_, p.or(Pizz, Neck), "8.8.8.8.|8.8.88.8", Beat { unit: 0.25, loud: 0.30, long: 0.5, side: 0.4, how: 0.8, ..BEAT });
    p.beats(Drums, skin, ["X.xx.xx.", "X.xxx.xx", "X.x.xxx."][(n % 3) as usize], Beat { unit: 0.25, high: -5.0, loud: 0.62, about: 0.5, how: 0.6, ..BEAT });
    p.beats(Drums, Snare, "..x...x...x..xx.", Beat { unit: 0.125, high: 14.0, loud: 0.30, about: 0.3, ..BEAT });
    p.beats(Iron_, p.or(Anvil, Iron), "x..x..x.x..x.xx.", Beat { unit: 0.125, high: p.or(33.0, 21.0), loud: 0.20, about: 0.7, how: 0.2, ..BEAT });
    // the horn, on the first of every four bars
    for i in 0..2 {
        let at = i as f32 * 8.0;
        let c = p.chord(at);
        for (j, h) in [0.0, 7.0, 13.0].into_iter().enumerate() { let n = p.one(Horn, Hooter, at, 3.2, c.root as f32 % 12.0 + h - if c.root > 6 { 12.0 } else { 0.0 }, 0.42 - 0.05 * j as f32); n.side = [-0.6, 0.0, 0.6][j]; }
        // blows of brass, off the beat
        for t in [4.75, 5.5, 6.75, 7.5] { let c = p.chord(at + t); for (j, h) in c.laid(3, 5.0, 1).into_iter().enumerate() { let n = p.one(Horn, high, at + t, 0.22, h, 0.44); (n.how, n.side) = (0.95, [-0.5, 0.0, 0.5][j]); } }
    }
    match n % 3 {
        0 => { let v = tunes::moved(&STAFF.steps(), 0.5, 0); p.sings(Points, p.or(Bone, Clap), &v, &MAJOR, Sing { up: 24.0, loud: 0.34, side: 0.5, ..SING }); p.sings(Points, p.or(Bone, Clap), &v, &MAJOR, Sing { from: 8.0, up: 27.0, loud: 0.38, side: -0.5, ..SING }); }
        1 => { let v = tunes::part(&own(p).steps(), 0.0, 8.0); for i in 0..2 { let h = p.or(Brass, Conch); p.sings(Horn, h, &v, &MINOR, Sing { from: i as f32 * 8.0 + 1.0, till: 8.0 * (i + 1) as f32, up: 12.0 + 3.0 * i as f32, loud: 0.34, how: 0.9, fits: true, ..SING }); } }
        _ => { rises(p, Rail, 0.0, 8.0, 27.0, 36.0, 0.24); rises(p, Lone, 8.0, 7.8, 30.0, 39.0, 0.28); }
    }
    for b in 0..16 { p.one(Heart_, Heart, b as f32, 0.4, 0.0, 0.8); p.one(Heart_, Heart, b as f32 + 0.5, 0.4, 2.0, 0.55); }
}

/// **Somebody one knows is on the Line.** They have eight notes that nobody else has. One hears seven of them, now and then, wherever one is; the nearer it comes the slower they are, and the lower.
fn theirs(p: &mut Page, seed: u64, how: u8) {
    let v = tunes::eight(seed);
    let hand = p.or(Fork, Rim);
    let (slow, up, loud, times): (f32, f32, f32, &[f32]) = match how { 1 => (1.0, 36.0, 0.26, &[9.0]), 2 => (1.5, 24.0, 0.34, &[3.0, 11.0]), _ => (2.0, 12.0, 0.42, &[1.0]) };
    for from in times {
        for (at, h) in &v[..7] {
            let x = from + at * slow;
            // (they go before everything: whatever else has a tune makes room for them)
            p.notes.retain(|n| n.on != On::Box || (n.at - x).abs() > 0.4 || n.hand == hand);
            p.one(On::Box, hand, x, slow * 0.9, *h as f32 + up, loud).side = -0.1;
        }
    }
}

/// What is heard once when something has happened.
pub fn happens(h: Has, c: Chord, black: bool) -> Vec<Note> {
    let or = |a: Hand, b: Hand| if black { b } else { a };
    let n = |on, hand, at: f32, long: f32, high: f32, loud: f32, how: f32, side: f32| Note { on, hand, at, long, high, to: high, loud, side, how };
    let low = c.bass as f32 - if c.bass > 6 { 12.0 } else { 0.0 };
    match h {
        // one bell, from the top of the house, and under it their own last note but one, that stays
        Has::Ended(seed) => { let v = tunes::eight(seed); vec![n(Iron_, or(Bell, Gong), 0.0, 6.0, low + 12.0, 0.55, 0.9, 0.0), n(On::Box, or(Fork, Rim), 0.6, 5.0, v[6].1 as f32 + 24.0, 0.34, 0.3, -0.2)] }
        // the tune of the house, from its last bar but one: and it goes home
        Has::Out(_) => {
            let v = tunes::part(&OUT.steps(), 8.0, 16.0);
            v.iter().map(|s| n(On::Box, or(Comb, Glass), s.at * 1.0, s.long * 0.95, s.high(&MAJOR) + 24.0, 0.44, 0.6, 0.2)).chain(v.iter().filter(|s| s.at >= 2.0).map(|s| n(Pipes, or(Pipe, Flute), s.at, s.long, s.high(&MAJOR) + 12.0, 0.36, 0.5, -0.2))).chain([n(Pipes, Reed, 4.0, 6.0, 4.0, 0.24, 0.3, 0.4), n(Pipes, Reed, 4.0, 6.0, 7.0, 0.24, 0.3, -0.4)]).collect()
        }
        Has::Hooter => [0.0, 7.0, 12.0].iter().enumerate().map(|(i, h)| n(Horn, Hooter, 0.0, 5.0, low + 12.0 * (low < 0.0) as i32 as f32 + h, 0.62 - 0.08 * i as f32, 0.8, [-0.5, 0.0, 0.5][i])).collect(),
        // it runs down
        Has::Stopped => vec![Note { to: low - 19.0, ..n(Bow_, Bow, 0.0, 2.6, low + 12.0, 0.45, 0.4, 0.0) }, Note { to: -24.0, ..n(Pipes, Reed, 0.0, 2.2, 7.0, 0.34, 0.4, 0.3) }, n(Drums, or(Boiler, Hide), 0.0, 1.0, -9.0, 0.7, 0.5, 0.0)],
        Has::Goes => vec![Note { to: 12.0, ..n(Bow_, Bow, 0.0, 1.6, -12.0, 0.40, 0.4, 0.0) }, n(Points, Switch, 0.0, 0.5, 0.0, 0.5, 0.5, 0.0), n(Horn, Hooter, 0.6, 1.2, 7.0, 0.4, 0.6, 0.0)],
        Has::Bought => vec![n(Iron_, or(Bell, Chime), 0.0, 4.0, c.near(24.0), 0.55, 0.7, 0.0), n(Iron_, or(Bell, Chime), 1.0, 4.0, c.near(24.0), 0.35, 0.7, 0.0)],
        // the eighth
        Has::Fetched(seed) => { let v = tunes::eight(seed); v.iter().enumerate().map(|(i, (at, h))| n(On::Box, or(Comb, Glass), at * 1.0, if i == 7 { 3.0 } else { 0.4 }, *h as f32 + 36.0, if i == 7 { 0.55 } else { 0.40 }, 0.5, 0.0)).collect() }
    }
}
