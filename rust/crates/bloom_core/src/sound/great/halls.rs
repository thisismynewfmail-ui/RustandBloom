//! The score of the great works: how a stroke goes, what is heard everywhere, and how it stands with one. (Hall by hall: `street.rs` for the street, the counter, and what lies above, below and behind;
//! `left.rs` for the great hall, the left wall, the floor and the fires; `shops.rs` for the right wall.)
//!
//! All of it is one piece. The clock is the same everywhere, and so is the key; on the first phrase of a stroke the walls move, and one hears that wherever one stands; in the middle
//! of it the house sinks by a semitone, and one hears that too. What is different is who has the tune, and what is done to it: on the storey where limbs come off a figure of four
//! notes loses one after the other; where the lamps are a chord goes out note by note; under the presses the tune itself is pressed, until it is one note. So whoever walks about in
//! there hears what is being done, and does not know why it frightens them.
//!
//! What each piece is meant to do to whoever hears it stands over it.
//!
//! **To write for a hall:** an [`Own`] with its hands, its figure and its scenes, and a line in [`write`]; or, for a place that is not in the great hall, a function that is given a [`Page`] for each
//! phrase of eight bars and does with it what it likes. The dice of the page make each time a little different. How loud its ten voices are stands in [`mix`].

use super::choir::Part;
use super::hands::pitched;
use super::hands::Hand::{self, *};
use super::page::On::{self, Bow as Bow_, Choir, Drums, Ground, Heart as Heart_, Horn, Iron as Iron_, Pipes, Points};
use super::page::{home, Beat, Lay, Note, Page, Said, Sing, Spin, Which, BEAT, LAY, LAYERS, PAGE, SING};
use super::tunes::{self, ground, Chord, Step, Tune, EIGHTH, HOUSE, HOUSE_K, HUNG, LAMP, MADE, MADE_K, MAJOR, MINOR, OUT, QUARTER, STAFF, THIRD};
use super::{left, shops, street, Has, Mood, State};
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
    // ---- by night there are fewer of them, and one hears what hums and what beats
    if m.hall != Title && m.hall != Lift { for (on, k) in [(On::Box, 0.30), (Horn, 0.40), (Pipes, 0.25), (Drums, 0.30), (Points, 0.20), (Ground, -0.25), (Heart_, -0.15)] { by(&mut v, on, 1.0 - k * m.night); } }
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
    if m.town && m.hall.open() { return match k { 5 => Part::Verse, 0 => Part::Still, _ => Part::Holds(0.35) }; }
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
        State::Hunted => hunt(q),
        _ => {
            match hall {
                Street => street::street(q), Title => street::title(q), Intake => street::intake(q), Row => street::row(q), Loop => street::under_the_square(q), Desk => street::desk(q), Lift => street::lift(q), Under => street::below(q), Alley => street::alley(q),
                Nave => plays(q, &left::NAVE), Wheels => plays(q, &left::WHEELS), Letters => plays(q, &left::LETTERS), Limbs => plays(q, &left::LIMBS), Necks => plays(q, &left::NECKS), Veins => plays(q, &left::VEINS), Lights => plays(q, &left::LIGHTS),
                Wires => plays(q, &left::WIRES), Teeth => plays(q, &left::TEETH), Fires => left::fires(q), Knife => plays(q, &left::KNIFE), Copy => plays(q, &left::COPY),
                Kennels => plays(q, &shops::KENNELS), Plates => plays(q, &shops::PLATES), Parlour => plays(q, &shops::PARLOUR), Mews => plays(q, &shops::MEWS), Proof => plays(q, &shops::PROOF), Lamps => plays(q, &shops::LAMPS), Gloves => plays(q, &shops::GLOVES),
                Tried => plays(q, &shops::TRIED), Pickup => shops::pickup(q),
            }
            varied(q);
            if state == State::Watched { watched(q); }
        }
    }
    if let Some((seed, how)) = yours { theirs(q, seed, how); }
    p.notes.retain(|n| n.at < PAGE - 1e-3 && n.long > 0.01);
    for n in &mut p.notes { n.side = n.side.clamp(-1.0, 1.0); }
    p
}

// ------------------------------------------------------------------------------------------------------------------------------- how a stroke goes

/// What a hall has of its own. In pairs: in Meridian, in Kurogane.
pub(super) struct Own {
    /// who has the tune there, and so many semitones higher than it is written; who answers; who holds the chords; who goes under them
    pub lead: [Hand; 2],
    pub up: f32,
    pub other: [Hand; 2],
    pub long: [Hand; 2],
    pub low: [Hand; 2],
    /// what goes on there all the time, by which one knows with one's eyes shut where one is: from which beat, to which, how loud
    pub figure: fn(&mut Page, f32, f32, f32),
    /// how a tune goes that somebody makes up in there (`Spin::cells`)
    pub cells: &'static [&'static str],
    /// phrases that nobody else has
    pub scenes: &'static [fn(&mut Page, &Own)],
}
impl Own {
    pub fn lead(&self, p: &Page) -> Hand {
        self.lead[p.black as usize]
    }
    pub fn other(&self, p: &Page) -> Hand {
        self.other[p.black as usize]
    }
    pub fn long(&self, p: &Page) -> Hand {
        self.long[p.black as usize]
    }
    pub fn low(&self, p: &Page) -> Hand {
        self.low[p.black as usize]
    }
}

/// A stroke in any hall that opens on the great one: eight phrases. With the first the walls move; with the second they come to rest, and what goes on in this hall is there again; then two of work. The
/// blow in the middle. The verse, from all who are left. One more of work; and it gathers.
///
/// Of the phrases of work two are the hall's own ([`Own::scenes`]), and between them there is one that every hall may play ([`SHARED`]): each once until all of them have been there, and then in another order.
pub(super) fn plays(p: &mut Page, o: &Own) {
    let k = p.k();
    // (in a town no walls move, and nobody's head comes off on the beat: there it is all work, and once the verse)
    let k = if p.which.town && matches!(k, 0 | 1 | 4 | 7) { 8 + k } else { k };
    match k {
        0 => { walls(p); if p.stroke() % 2 == 1 { let mut q = Page::new(p.which, 0xF1); q.chords = p.chords.clone(); (o.figure)(&mut q, 0.0, 8.0, 0.45); p.notes.extend(q.notes); } }
        1 => settles(p, |p| { let g = p.pick(&[ground::HUM, ground::NIGHT, ground::GLASS]); p.stands_on(if p.black { ground::NIGHT } else { g }); (o.figure)(p, 9.0, PAGE, 0.7); }),
        4 => {
            hum(p, 0.7, 0.9);
            let tail = p.pick(&[7.0, 9.0, 11.0, 12.5]);
            hinge(p, tail);
            p.stands_on(ground::NIGHT);
            // (what goes on there begins again after a while, as if nothing had been the matter; or it does not)
            let from = p.pick(&[8.0, 10.0, 12.0, 16.0]);
            let mut q = Page::new(p.which, 0xF2);
            q.chords = p.chords.clone();
            if from < PAGE { (o.figure)(&mut q, from, PAGE, 0.5); }
            for b in from as i32..16 { q.one(Heart_, Heart, b as f32, 0.4, 0.0, 0.26); }
            p.notes.extend(q.notes);
        }
        5 => refrain(p, o),
        7 => { gathers(p); let mut q = Page::new(p.which, 0xF3); q.chords = p.chords.clone(); (o.figure)(&mut q, 0.0, 11.0, 0.5); p.notes.extend(q.notes); }
        _ => {
            // (two of the three are the hall's own, or one would not know it again)
            let w = p.stroke() as usize;
            let many = if p.which.town { 4 } else { 2 };
            let i = match k { 2 => turn(p, w * many, o.scenes.len(), 1), 6 => turn(p, w * many + 1, o.scenes.len(), 1), 8 => turn(p, w * many + 2, o.scenes.len(), 1), 12 => turn(p, w * many + 3, o.scenes.len(), 1), 9 | 15 => o.scenes.len() + turn(p, w * 2 + (k == 15) as usize, SHARED.len(), 7), _ => o.scenes.len() + turn(p, w, SHARED.len(), 6) };
            p.scene = i + 1;
            match o.scenes.get(i) { Some(f) => f(p, o), None => SHARED[i - o.scenes.len()](p, o) }
        }
    }
}
/// The `j`-th of `all` things that go by turns: each once until all of them have been there, and then in another order; and nothing twice running, not even where the one order ends and the next begins.
pub(super) fn turn(p: &Page, j: usize, all: usize, salt: i64) -> usize {
    let order = |round: usize| { let mut r = crate::rng::Rng::new(hash(p.which.seed, &[round as i64, (p.tag / 8) as i64, all as i64, salt, 0x5CE])); let mut v: Vec<usize> = (0..all).collect(); for i in (1..all).rev() { let q = r.below(i + 1); v.swap(i, q); } v };
    let mut v = order(j / all);
    if all > 1 && j >= all && order(j / all - 1).last() == v.first() { v.rotate_left(1); }
    v[j % all]
}
/// For a place that is not in the great hall: its phrases one after another. In every second of them somebody makes something up (`between`), as whoever has to play the same waltz all day does: so the tunes that are written come
/// back, and nothing between two of them does.
pub(super) fn by_turns(p: &mut Page, v: &[fn(&mut Page)], between: fn(&mut Page)) {
    if p.which.n % 2 == 1 { between(p) } else { let i = turn(p, p.which.n as usize / 2, v.len(), 2); p.scene = i + 1; v[i](p) }
}
/// What any hall may play, in its own hands.
const SHARED: [fn(&mut Page, &Own); 9] = [slowly, in_canon, chorale, empty, beside, aloft, made_up, to_and_fro, over_the_work];

/// The verse, after the heads have come off: everybody who hangs near has it (`choir`), and the hall goes by what they sing. Four ways of it, by turns.
fn refrain(p: &mut Page, o: &Own) {
    let g = p.pick(&[ground::HUNG, ground::HUNG, "Cm | Ab/C | Fm/C | G7/B | Cm | Fm/Ab | Db/Ab | G7", "Cm/Eb | Bb/D | Cm Eb | G7 Ab | Cm7/Bb | Ab Eb/G | Fm6 | G4 G7"]);
    p.stands_on(g);
    hum(p, 0.55, 0.45);
    let (lead, long, low, other) = (o.lead(p), o.long(p), o.low(p), o.other(p));
    let lead = p.pick(&[lead, lead, long, other]);
    match p.stroke() % 4 {
        // with the lead; the second line in two voices
        0 => {
            p.sings(home(lead), lead, &HUNG.steps(), &MINOR, Sing { up: o.up, loud: 0.34, fits: true, ..SING });
            p.sings(home(lead), lead, &LAMP.steps(), &MINOR, Sing { from: 8.0, up: o.up, loud: 0.36, under: 1, fits: true, ..SING });
            p.lays(home(long), long, Lay { many: 3, mid: 17.0, loud: 0.17, how: 0.15, ..LAY });
            heart(p, 0.3);
        }
        // they have it to themselves, over one bass
        1 => { p.walks(home(low), low, "b---", Beat { unit: 0.5, loud: 0.28, long: 0.98, how: 0.2, ..BEAT }); (o.figure)(p, 0.0, PAGE, 0.35); }
        // somebody goes along beside it and has no words
        2 => { p.wanders(home(other), other, "2 1 1 2 2 | 3 1 2 2", o.up.min(24.0) - 5.0, 9.0, &MINOR, Sing { from: 1.0, loud: 0.28, how: 0.4, side: 0.4, ..SING }); p.lays(home(long), long, Lay { many: 3, mid: 17.0, loud: 0.16, how: 0.15, ..LAY }); heart(p, 0.24); }
        // one after another, as children sing it
        _ => { for (i, (h, up)) in [(lead, o.up), (other, o.up - 12.0), (lead, o.up)].into_iter().enumerate() { p.sings(home(h), h, &HUNG.steps(), &MINOR, Sing { from: i as f32 * 4.0, up, loud: 0.30 - 0.05 * i as f32, side: [-0.5, 0.5, 0.0][i], fits: true, ..SING }); } p.walks(home(low), low, "b-----5-", Beat { unit: 0.5, loud: 0.24, long: 0.98, how: 0.2, ..BEAT }); heart(p, 0.2); }
    }
}
/// The house's tune, twice as slow, from very far down; over it the hall goes about its work.
fn slowly(p: &mut Page, o: &Own) {
    let half = p.r.below(2);
    let text = p.or(ground::HOUSE, ground::HOUSE_K);
    p.stands_long(text, half * 4, 2);
    let v = tunes::moved(&tunes::part(&own(p).steps(), half as f32 * 8.0, half as f32 * 8.0 + 8.0), 2.0, 0);
    let s = if p.black { MINOR } else { MAJOR };
    let (low, long) = (o.low(p), o.long(p));
    p.sings(home(low), low, &v, &s, Sing { up: 0.0, loud: 0.42, how: 0.35, held: 1.0, side: -0.2, ..SING });
    if p.chance(0.5) { p.sings(home(low), low, &v, &s, Sing { up: 12.0, loud: 0.20, how: 0.3, held: 1.0, side: 0.3, ..SING }); }
    p.lays(home(long), long, Lay { from: 4.0, many: 2, mid: 21.0, loud: 0.15, how: 0.2, ..LAY });
    (o.figure)(p, 0.0, PAGE, 0.75);
    hum(p, 0.55, 0.4);
    heart(p, 0.35);
}
/// The tune, and a bar behind it the same tune. Whoever comes second does not know that it has been said.
fn in_canon(p: &mut Page, o: &Own) {
    let made = p.chance(0.4);
    let text = if made { p.or(ground::MADE, ground::MADE_K) } else { p.or(ground::HOUSE, ground::HOUSE_K) };
    p.stands_on(text);
    let v = if made { own_made(p) } else { own(p) }.steps();
    let s = if p.black { MINOR } else { MAJOR };
    let (lead, other, low) = (o.lead(p), o.other(p), o.low(p));
    let late = p.pick(&[2.0, 2.0, 1.0, 4.0]);
    p.sings(home(lead), lead, &v, &s, Sing { up: o.up, loud: 0.38, side: -0.5, ..SING });
    p.sings(home(other), other, &v, &s, Sing { from: late, up: o.up - 12.0, loud: 0.32, side: 0.5, fits: true, ..SING });
    p.walks(home(low), low, "b---", Beat { unit: 0.5, loud: 0.26, long: 0.95, how: 0.25, ..BEAT });
    if p.chance(0.5) { (o.figure)(p, 4.0, 12.0, 0.4); }
    hum(p, 0.45, 0.3);
    heart(p, 0.3);
}
/// Four voices that go from chord to chord as people move through a dark room: each as little as it can. Somebody sings over it, and has made it up.
fn chorale(p: &mut Page, o: &Own) {
    let g = p.pick(&[ground::LAMENT, ground::LAMENT, ground::NIGHT, ground::GLASS, ground::RISE]);
    p.stands_on(g);
    let (long, lead, low) = (o.long(p), o.lead(p), o.low(p));
    p.lays(home(long), long, Lay { many: 4, mid: 20.0, wide: 0, loud: 0.24, how: 0.3, ..LAY });
    p.walks(home(low), low, "b---", Beat { unit: 0.5, loud: 0.28, long: 0.98, how: 0.25, ..BEAT });
    let how = p.pick(&["3 1 2 2 | 4 2 2", "2 2 3 1 | 2 1 1 4", "4 1 1 2 | 3 1 4"]);
    p.wanders(home(lead), lead, how, o.up - 3.0, 10.0, &MINOR, Sing { from: 2.0, till: 14.0, loud: 0.34, how: 0.45, side: 0.2, ..SING });
    for on in [home(long), home(low)] { p.grows(on, &[(0.0, 0.6), (11.0, 1.2), (16.0, 0.7)]); }
    hum(p, 0.45, 0.35);
    let g = p.pick(&[0.0, 0.3, 0.4]);
    if g > 0.0 { heart(p, g); }
}
/// Hardly anything. A hum; the first notes of something, that nobody goes on with; a sound from another storey. *That is the loudest page of the score.*
fn empty(p: &mut Page, o: &Own) {
    let g = p.pick(&[ground::HUM, ground::NIGHT, ground::DEEP]);
    p.stands_on(g);
    hum(p, 0.6, 0.5);
    let (lead, other) = (o.lead(p), o.other(p));
    let v = own(p).steps();
    let s = if p.black { MINOR } else { MAJOR };
    let at = p.pick(&[3.0, 5.0, 7.0]);
    let many = p.pick(&[2.0, 4.0]);
    p.sings(home(lead), lead, &tunes::part(&v, 0.0, many), &s, Sing { from: at, up: o.up, loud: 0.24, how: 0.2, side: -0.5, ..SING });
    if p.chance(0.5) { p.sings(home(other), other, &tunes::part(&v, 0.0, 2.0), &s, Sing { from: at + 6.0, up: o.up - 12.0, loud: 0.17, how: 0.1, side: 0.6, ..SING }); }
    let (at, h) = (p.r.range(1.0, 14.0), p.r.range(-10.0, 0.0));
    let n = p.one(Iron_, Iron, at, 3.0, h.round(), 0.26); (n.how, n.side) = (1.0, 0.7);
    if p.chance(0.4) { let n = p.one(Points, Vent, 9.0, 2.6, 0.0, 0.10); n.side = -0.8; }
    for b in 0..5 { p.one(Heart_, Heart, b as f32 * 3.0 + 1.0, 0.4, 0.0, 0.26 - 0.03 * b as f32); }
}
/// Two of them play the same few notes, and the one is a hair faster than the other. They come apart, and for a while there are four of them; in the last bar they are one again.
fn beside(p: &mut Page, o: &Own) {
    p.exactly(&[home(o.lead(p)), home(o.other(p))]);
    let g = p.pick(&[ground::HUM, ground::GLASS, ground::HUNT]);
    p.stands_on(g);
    let (lead, other, low) = (o.lead(p), o.other(p), o.low(p));
    // (six notes, none of them twice running)
    let mut cell = [0usize; 6];
    for i in 0..6 { cell[i] = (cell[i.saturating_sub(1)] + 1 + p.r.below(3)) % 4; }
    if cell[5] == cell[0] { cell[5] = (cell[0] + 2) % 4; }
    let (from, mid) = (1.0, (o.up + p.pick(&[2.0, -1.0, 5.0])).min(38.0));
    for i in 0..58 {
        let at = from + i as f32 * 0.25;
        let c = p.chord(at);
        let v = c.laid(4, mid, 0);
        let h = v[cell[i % 6] % v.len()];
        let swell = (std::f32::consts::PI * at / PAGE).sin();
        let n = p.one(home(lead), lead, at, 0.3, h, 0.12 + 0.20 * swell); (n.side, n.how) = (-0.6, 0.3);
        // (one step ahead at the end of it: then the two are together again)
        let n = p.one(home(other), other, from + i as f32 * 0.25 * (57.0 / 58.0), 0.3, h - 12.0, 0.10 + 0.18 * swell); (n.side, n.how) = (0.6, 0.3);
    }
    p.walks(home(low), low, "b-------", Beat { unit: 0.5, loud: 0.24, long: 0.98, how: 0.15, ..BEAT });
    hum(p, 0.5, 0.3);
    heart(p, 0.28);
}
/// What goes by overhead: one after another they take up the first bar of what is made there, each higher than the last; and then it is over there, and here it is as it was.
fn aloft(p: &mut Page, o: &Own) {
    shops::climbs(p, 0.34);
    p.notes.retain(|n| n.at < 13.0);
    (o.figure)(p, 0.0, 5.0, 0.5);
    let from = p.pick(&[11.0, 12.0, 13.0]);
    (o.figure)(p, from, PAGE, 0.5);
    hum(p, 0.45, 0.3);
    heart(p, 0.28);
}

/// The bones of a tune, and what it stands on: the house's, what is made of it, what those sing who hang there, or none at all.
fn bones(p: &mut Page) -> (Vec<Step>, tunes::Scale) {
    let s = if p.black { MINOR } else { MAJOR };
    match p.r.below(4) {
        0 => { p.stands_on(p.or(ground::HOUSE, ground::HOUSE_K)); (own(p).steps(), s) }
        1 => { p.stands_on(p.or(ground::MADE, ground::MADE_K)); (own_made(p).steps(), s) }
        2 => { p.stands_on(ground::HUNG); (HUNG.steps().into_iter().chain(LAMP.steps().into_iter().map(|q| Step { at: q.at + 8.0, ..q })).collect(), MINOR) }
        _ => { let g = p.pick(&[ground::LAMENT, ground::NIGHT, ground::GLASS, ground::RISE]); p.stands_on(g); (own(p).steps(), MINOR) }
    }
}
/// Somebody has made something up, on the bones of what is always sung there. By the next stroke it is forgotten.
fn made_up(p: &mut Page, o: &Own) {
    let (b, s) = bones(p);
    let (lead, long, low) = (o.lead(p), o.long(p), o.low(p));
    let v = p.spun(&Spin { bar: 2.0, cells: o.cells, mid: 3.0, span: 7.0, on: Some((&b, &s)) }, &s, 0.0, PAGE);
    let under = p.r.below(2);
    p.says(home(lead), lead, &v, Sing { up: o.up, loud: 0.36, how: 0.4, under, side: -0.2, ..SING });
    match p.r.below(3) {
        0 => p.lays(home(long), long, Lay { many: 3, mid: 17.0, loud: 0.18, how: 0.2, ..LAY }),
        1 => (o.figure)(p, 0.0, PAGE, 0.4),
        _ => { p.lays(home(long), long, Lay { till: 8.0, many: 2, mid: 19.0, loud: 0.15, how: 0.2, ..LAY }); (o.figure)(p, 8.0, PAGE, 0.45); }
    }
    let how = p.pick(&["b---5---", "b-----5-", "b-------", "b-3-5---"]);
    p.walks(home(low), low, how, Beat { unit: 0.5, loud: 0.28, long: 0.95, how: 0.25, ..BEAT });
    hum(p, 0.45, 0.35);
    let g = p.pick(&[0.0, 0.24, 0.34]);
    if g > 0.0 { heart(p, g); }
}
/// The one says two bars; the other says them back, the wrong way up. They do not get any farther with it.
fn to_and_fro(p: &mut Page, o: &Own) {
    let g = p.pick(&[ground::GLASS, ground::NIGHT, ground::WORK, ground::LAMENT]);
    p.stands_on(g);
    let (lead, other, low) = (o.lead(p), o.other(p), o.low(p));
    let s = if p.black { MINOR } else { MAJOR };
    for i in 0..4 {
        let from = i as f32 * 4.0;
        let mut q = Page::new(p.which, 0xD1A + i as u64 / 2);
        q.chords = p.chords.iter().map(|c| (c.0 - from, c.1)).filter(|c| c.0 > -2.0).map(|c| (c.0.max(0.0), c.1)).collect();
        // (what has been said, and as it comes back: about its first note)
        let v = q.spun(&Spin { bar: 2.0, cells: o.cells, mid: 2.0, span: 5.0, on: None }, &s, 0.0, 4.0);
        let foot = v.first().map_or(0.0, |n| n.2);
        let v: Vec<Said> = if i % 2 == 0 { v } else { v.into_iter().map(|n| (n.0, n.1, p.chord(from + n.0).near(2.0 * foot - n.2))).collect() };
        let (hand, up, side) = if i % 2 == 0 { (lead, o.up, -0.6) } else { (other, o.up - 12.0, 0.6) };
        p.says(home(hand), hand, &v, Sing { from, up, loud: 0.36 - 0.03 * i as f32, how: 0.4, side, held: 0.9, ..SING });
    }
    p.walks(home(low), low, "b-------", Beat { unit: 0.5, loud: 0.24, long: 0.95, how: 0.2, ..BEAT });
    hum(p, 0.5, 0.4);
    let (a, b) = p.pick(&[(0.0, 16.0), (4.0, 12.0), (8.0, 16.0)]);
    (o.figure)(p, a, b, 0.4);
    heart(p, 0.26);
}
/// What goes on there, as loud as it is; and very slowly over it something that somebody sings who is not listening.
fn over_the_work(p: &mut Page, o: &Own) {
    let (b, s) = bones(p);
    let long = o.long(p);
    (o.figure)(p, 0.0, PAGE, 0.95);
    let v = p.spun(&Spin { bar: 4.0, cells: &["2 1 1", "3 1", "1 1 2", "4"], mid: 3.0, span: 5.0, on: Some((&b, &s)) }, &s, 0.0, PAGE);
    let up = p.pick(&[12.0, 24.0]);
    p.says(home(long), long, &v, Sing { up, loud: 0.30, how: 0.35, held: 1.0, under: 1, ..SING });
    hum(p, 0.45, 0.4);
    heart(p, 0.34);
}

/// Nothing is ever played twice in the same way. Whoever has the tune says a long note twice, or steps on it from below; leaves one out that nobody would miss; goes down an octave for a line; and somebody may go along. Whoever has a
/// chord puts one finger elsewhere; whoever beats time puts one in between. (But not where something is written to the hair, `Page::exact`; and not where the walls fall, or in the middle of a stroke.)
fn varied(p: &mut Page) {
    let k = if p.which.town { 2 } else { p.k() };
    let falls = |at: f32| k == 0 && at > 7.8 || k == 4 && at < 4.0;
    let all = std::mem::take(&mut p.notes);
    let mut out: Vec<Note> = Vec::with_capacity(all.len() + 80);
    // ---- how each of them takes it this time
    let mut ways: Vec<((On, Hand), usize, f32)> = vec![];
    for n in &all { if !ways.iter().any(|w| w.0 == (n.on, n.hand)) { let q = (p.r.below(8), p.r.range(-0.4, 0.4)); ways.push(((n.on, n.hand), q.0, q.1)); } }
    let high = |on: On, hand: Hand| all.iter().filter(|n| n.on == on && n.hand == hand).fold((f32::MAX, f32::MIN), |a, n| (a.0.min(n.high), a.1.max(n.high)));
    // (an octave down or up, but only where that instrument still has it)
    let by: Vec<f32> = ways.iter().map(|w| {
        let (lo, hi) = high(w.0 .0, w.0 .1);
        let (a, b) = match w.0 .0 { On::Box | Points => (14.0, 53.0), Horn => (-14.0, 20.0), Bow_ => (-10.0, 42.0), _ => (-5.0, 42.0) };
        let fits = |d: f32| lo + d >= a && hi + d <= b;
        if w.2 > 0.0 && fits(-12.0) { -12.0 } else if fits(12.0) { 12.0 } else if fits(-12.0) { -12.0 } else { 0.0 }
    }).collect();
    // (where there are few of them more is done to each)
    let few = (90.0 / all.iter().filter(|n| !matches!(n.on, Ground | Heart_) && !p.exact[n.on as usize] && n.long < 5.0).count().max(1) as f32).clamp(1.3, 2.6);
    let mut i = 0;
    while i < all.len() {
        let n = all[i];
        // (what is struck together, by the same hands, is a chord)
        let mut j = i + 1;
        while j < all.len() && all[j].on == n.on && all[j].hand == n.hand && (all[j].at - n.at).abs() < 1e-3 { j += 1; }
        let chord = &all[i..j];
        i = j;
        if matches!(n.on, Ground | Heart_) || p.exact[n.on as usize] || falls(n.at) || n.long >= 5.0 { out.extend_from_slice(chord); continue; }
        let w = ways.iter().position(|w| w.0 == (n.on, n.hand)).unwrap_or(0);
        let ((_, _), way, side) = ways[w];
        let first = (n.at % 2.0).abs() < 1e-3;
        let beat = n.at.fract().abs() < 1e-3;
        let sings = pitched(n.hand);
        let c = p.chord(n.at);
        // ---- one that nobody would miss
        if !beat && n.long < 1.0 && p.r.chance(if way == 0 { 0.20 } else { 0.06 * few }) || !sings && !first && p.r.chance(0.07 * few) { continue; }
        for (k, q) in chord.iter().enumerate() {
            let mut q = *q;
            // ---- half of it an octave elsewhere; or it comes up, or goes away
            if way == 1 && sings && by[w] != 0.0 && (n.at < 8.0) == (side > 0.0) && q.to == q.high { q.high += by[w]; q.to = q.high; }
            if way == 2 { q.loud *= 0.7 + n.at / PAGE * 0.55; } else if way == 3 { q.loud *= 1.2 - n.at / PAGE * 0.5; }
            q.side = (q.side + side).clamp(-1.0, 1.0);
            // ---- a finger elsewhere: not the lowest, and only where there is room
            if chord.len() >= 3 && k > 0 && sings && q.to == q.high && c.has(q.high) && p.r.chance(0.12 * few) {
                let to = c.near(q.high + if p.r.chance(0.5) { 3.4 } else { -3.4 });
                if chord.iter().all(|o| (o.high - to).abs() > 0.5) { q.high = to; q.to = to; }
            }
            out.push(q);
        }
        if chord.len() >= 3 { continue; }
        if sings && n.to == n.high {
            let near = |d: f32| { let h = c.near(n.high + d); if (h - n.high).abs() < 0.5 { c.near(n.high + 2.0 * d) } else { h } };
            if (0.9..2.6).contains(&n.long) && p.r.chance(0.15 * few) {
                // ---- a long note is said twice, or goes to the one beside it and stays there
                let d = if p.r.chance(0.5) { 3.0 } else { -3.0 };
                let h = if p.r.chance(0.35) { n.high } else { near(d) };
                if let Some(q) = out.last_mut() { q.long *= 0.5; }
                out.push(Note { at: n.at + n.long * 0.5, long: n.long * 0.45, high: h, to: h, loud: n.loud * 0.8, ..n });
            } else if n.long >= 0.4 && n.at >= 0.25 && p.r.chance(if way == 4 { 0.30 } else { 0.05 * few }) {
                // ---- one steps on it from below, or from above
                let h = n.high + if p.r.chance(0.7) { -2.0 } else { 2.0 };
                out.push(Note { at: n.at - 0.125, long: 0.12, high: h, to: h, loud: n.loud * 0.55, ..n });
            } else if !beat && chord.len() == 1 && n.long < 0.9 && n.at < 14.0 && p.r.chance(0.09 * few) {
                // ---- between two beats there is more than one way
                if let Some(q) = out.last_mut() { q.high = near(if p.r.chance(0.5) { 3.0 } else { -3.0 }); q.to = q.high; }
            } else if way == 5 && n.long >= 0.7 && n.at < 15.0 && p.r.chance(0.6) {
                // ---- from the other side of the room somebody says it after
                out.push(Note { at: n.at + 0.75, long: n.long.min(0.6), loud: n.loud * 0.40, side: (-n.side - 0.3).clamp(-1.0, 1.0), ..n });
            } else if way == 6 && chord.len() == 1 && n.long >= 0.45 && beat {
                // ---- somebody goes along, a third above or under it
                let h = near(if side > 0.0 { 4.0 } else { -4.0 });
                out.push(Note { high: h, to: h, loud: n.loud * 0.5, side: (n.side + 0.4).min(1.0), ..n });
            }
        } else if !sings && n.long < 1.0 && n.at < 15.5 && p.r.chance(if way == 7 { 0.22 } else { 0.08 * few }) {
            // ---- and one in between
            out.push(Note { at: n.at + if p.r.chance(0.6) { 0.25 } else { 0.125 }, loud: n.loud * 0.45, ..n });
        }
    }
    p.notes = out;
    // ---- and something from elsewhere in the house, that has nothing to do with it: one of those is never quite still
    let all = p.or([(Iron_, Iron, -5.0, 8.0, 0.12), (Points, Link, 30.0, 44.0, 0.10), (On::Box, Comb, 36.0, 48.0, 0.08), (On::Box, Fork, 24.0, 36.0, 0.08), (Iron_, Tin, 5.0, 16.0, 0.09)], [(Iron_, Iron, -7.0, 7.0, 0.12), (Points, Clap, 20.0, 40.0, 0.10), (On::Box, Glass, 30.0, 45.0, 0.08), (On::Box, Neck, 0.0, 14.0, 0.09), (Bow_, Rim, 24.0, 36.0, 0.07)]);
    for _ in 0..if few > 1.6 { 3 } else { 1 + p.r.below(2) } {
        let (at, side) = (p.r.range(0.3, 15.0), p.r.range(-1.0, 1.0));
        let (on, hand, lo, hi, loud) = p.pick(&all);
        let h = p.r.range(lo, hi);
        if falls(at) { continue; }
        let h = p.chord(at).near(h);
        let n = p.one(on, hand, at, 1.4, h, loud); (n.side, n.how) = (side, 0.7);
    }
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
pub(super) fn pressed(v: &[Step], much: f32) -> Vec<Step> {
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

/// **While the walls move.** Eight beats out to the edge; four in which they hang there and nothing is done; two in which all of them fall by a storey, faster and faster, and opposite everything rises by one. One knock. And then a
/// beat in which there is nothing at all. What is played on the way out is not always the same ([`OUTWARD`]), nor what is there while they hang ([`hang`]); how they fall is. *It is to be as large as the thing itself, and to
/// have no pity in it. Whoever hears it for the third time holds their breath before it.*
pub(super) fn walls(p: &mut Page) {
    let g = if p.stroke() % 4 == 3 { 1.12 } else { 0.95 };
    let w = p.stroke() as usize;
    p.stands_on(p.or("C | Am | Em7 | C | G4 | G4 | G7 | C!", "Cm | Ab | Gm7 | Fm | G4 | G4 | G7 | C!"));
    // ---- out to the edge. (The first time one hears them it is the tune)
    let i = if w == 0 { 0 } else { turn(p, w, OUTWARD.len(), 3) };
    OUTWARD[i](p, g);
    // (the slab, under all of it)
    let n = p.one(Bow_, Saw, 0.0, 7.8, -7.0, 0.26 * g); (n.to, n.how, n.side) = (-2.0, 0.7, -0.6);
    hang(p);
    let s = if p.black { MINOR } else { MAJOR };
    let (low, skin) = p.or((Brass, Boiler), (Conch, Hide));
    // ---- and fall, as things fall: seven steps of a scale and seven more, the farther the faster; and what rises rises with them
    let s = p.pick(&[s, s, tunes::PHRYGIAN, [0, 2, 4, 6, 8, 10, 11]]);
    let light = p.pick(&[p.or(Celesta, Glass), p.or(Celesta, Glass), p.or(Bone, Clap), p.or(Glass, Wire)]);
    for i in 0..14 {
        let at = 12.0 + 2.0 * (i as f32 / 14.0).sqrt();
        let high = |k: i8| Step { at: 0.0, long: 0.0, step: k, off: 0 }.high(&s);
        let n = p.one(Horn, low, at, 0.16, high(14 - i), 0.34 * g + 0.018 * i as f32); (n.side, n.how) = (-0.6, 0.8);
        let n = p.one(Iron_, Iron, at, 0.3, high(14 - i) + 12.0, 0.20 * g + 0.02 * i as f32); (n.side, n.how) = (-0.7, 0.3);
        let n = p.one(On::Box, light, at, 0.2, high(i) + 24.0, 0.26 * g); n.side = 0.7;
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
/// What is played while the walls move out to the edge: on the left it goes down, on the right it goes up.
const OUTWARD: [fn(&mut Page, f32); 6] = [with_the_tune, opens_like_the_hall, bells_change, counted_out, out_of_the_fire, one_by_one];
fn pounds(p: &mut Page, g: f32) {
    let skin = p.or(Boiler, Hide);
    let how = p.pick(&[p.or("X...x...|X...x.x.", "X..x..x.|x..x.xx."), p.or("X...x.x.|X..xx...", "X.x.x...|X..x..xx"), p.or("X......x|X...x...", "X..x....|X..x.xx.")]);
    p.beats(Drums, skin, how, Beat { till: 8.0, unit: EIGHTH, high: -7.0, loud: 0.48 * g, about: 0.45, how: 0.4, ..BEAT });
}
/// On the left the house's tune in the brass; on the right the same tune turned over, in the pipes.
fn with_the_tune(p: &mut Page, g: f32) {
    // (its first half, or its second)
    let from = if p.stroke() == 0 { 0.0 } else { p.pick(&[0.0, 0.0, 8.0]) };
    let (a, b) = (tunes::part(&own(p).steps(), from, from + 8.0), tunes::part(&own_made(p).steps(), from, from + 8.0));
    let s = if p.black { MINOR } else { MAJOR };
    let low = p.or(Brass, Conch);
    if from > 0.0 { p.stands_on(p.or("Am7 | C/G | G6 | G/B | G4 | G4 | G7 | C!", "Gm/Bb | Cm/G | Fm7 | Gm | G4 | G4 | G7 | C!")); }
    p.sings(Horn, low, &a, &s, Sing { till: 8.0, up: 0.0, loud: 0.62 * g, how: 0.7, side: -0.45, under: if p.black { 0 } else { 1 }, ..SING });
    p.sings(Pipes, p.or(Pipe, Flute), &b, &s, Sing { till: 8.0, up: 24.0, loud: 0.42 * g, how: 0.6, side: 0.45, ..SING });
    p.lays(Pipes, p.or(Reed, Stopped), Lay { till: 8.0, many: 3, mid: 19.0, loud: 0.24 * g, how: 0.4, ..LAY });
    pounds(p, g);
    for i in 0..8 { let n = p.one(Iron_, Iron, i as f32, 0.9, p.chord(i as f32).near(14.0 - i as f32), 0.26 * g); (n.side, n.how) = (-0.6, 0.35); }
}
/// One note, in the middle; with every beat there is one more on either side of it, and the distance between them is as wide as the hall.
fn opens_like_the_hall(p: &mut Page, g: f32) {
    let (low, high) = p.or((Brass, Pipe), (Conch, Flute));
    let s = if p.black { MINOR } else { MAJOR };
    p.chords = tunes::chords("C5 | C5 | C5 | C5 | G4 | G4 | G7 | C!");
    for i in 0..8i8 {
        let h = |k: i8| Step { at: 0.0, long: 0.0, step: k, off: 0 }.high(&s);
        let u = i as f32;
        // (whoever is there already stays: every second one of them)
        let long = if i % 2 == 0 { 8.0 - u } else { 0.95 };
        let n = p.one(Horn, low, u, long, h(7 - i), (0.34 + 0.025 * u) * g); (n.side, n.how) = (-0.2 - 0.09 * u, 0.3 + 0.06 * u);
        let n = p.one(Pipes, high, u, long, h(7 + i) + 12.0, (0.26 + 0.02 * u) * g); (n.side, n.how) = (0.2 + 0.09 * u, 0.3 + 0.05 * u);
        let n = p.one(Drums, p.or(Boiler, Hide), u, 0.5, -7.0, (0.30 + 0.05 * u) * g); n.side = -0.3;
    }
}
/// Four castings in their order, and then in another; it is done as bells are rung, by people who count and do not listen.
fn bells_change(p: &mut Page, g: f32) {
    let (bell, low) = p.or((Bell, Reed), (Gong, Conch));
    let of = p.or([12.0, 7.0, 4.0, 0.0], [12.0, 7.0, 3.0, 0.0]);
    let rows: [[usize; 4]; 8] = [[0, 1, 2, 3], [1, 0, 3, 2], [1, 3, 0, 2], [3, 1, 2, 0], [3, 2, 1, 0], [2, 3, 0, 1], [2, 0, 3, 1], [0, 2, 1, 3]];
    let from = p.r.below(8);
    for i in 0..16 {
        let at = i as f32 * 0.5;
        let k = rows[(from + i / 4) % 8][i % 4];
        let n = p.one(Iron_, if i % 4 == 0 { bell } else { Iron }, at, 1.4, of[k] + if i % 4 == 0 { 0.0 } else { 12.0 }, (0.30 + 0.012 * i as f32) * g); (n.side, n.how) = (-0.75 + 0.5 * k as f32, 0.5);
    }
    p.walks(home(low), low, "b---", Beat { till: 8.0, unit: 0.5, loud: 0.36 * g, long: 0.95, how: 0.5, ..BEAT });
    let how = p.pick(&["X.......", "X.....x.", "X...x..."]);
    p.beats(Drums, p.or(Boiler, Hide), how, Beat { till: 8.0, unit: EIGHTH, high: -7.0, loud: 0.46 * g, ..BEAT });
}
/// It is done quietly: a tick on every half beat, and one note, that goes down by as little as there is. Opposite somebody goes up in the same way. *That is the worst of them, for one knows how it ends.*
fn counted_out(p: &mut Page, g: f32) {
    let (a, b) = p.or((Reed, Celesta), (Stopped, Glass));
    p.chords = tunes::chords("Cm | B+ | Bb4 | F/A | G4 | G4 | G7 | C!");
    p.beats(Points, Tick, "x o x o", Beat { till: 12.0, unit: 0.25, loud: 0.34, side: 0.0, about: 0.0, loose: 0.0, ..BEAT });
    p.exactly(&[Points]);
    for i in 0..8 { let u = i as f32; let n = p.one(Pipes, a, u, 0.8, 12.0 - u, 0.30 * g); (n.side, n.how) = (-0.5, 0.2); let n = p.one(On::Box, b, u + 0.5, 0.6, 24.0 + u, 0.24 * g); n.side = 0.5; }
    let n = p.one(Bow_, Bow, 0.0, 8.2, -5.0, 0.24 * g); (n.to, n.how) = (-7.0, 0.1);
}
/// The chant of the fires, in bare fifths, as if the whole floor came up.
fn out_of_the_fire(p: &mut Page, g: f32) {
    p.chords = tunes::chords("C5 | C5 | Db | C5 | G4 | G4 | G7 | C!");
    let (a, b) = p.or((Brass, Pipe), (Conch, Reed));
    let v = tunes::part(&tunes::FIRE.steps(), 0.0, 8.0);
    for (h, up, w, side) in [(a, 0.0, 0.62, -0.4), (a, 7.0, 0.44, -0.1), (b, 12.0, 0.34, 0.3), (b, 19.0, 0.26, 0.5)] { p.sings(home(h), h, &v, &tunes::PHRYGIAN, Sing { till: 8.0, up, loud: w * g, how: 0.7, side, ..SING }); }
    p.beats(Drums, p.or(Boiler, Hide), "X..x..x.|X..x.xx.", Beat { till: 8.0, unit: EIGHTH, high: -7.0, loud: 0.50 * g, about: 0.5, how: 0.5, ..BEAT });
    p.beats(Iron_, Anvil, "x.......|x.....x.", Beat { till: 8.0, unit: EIGHTH, high: 24.0, loud: 0.24 * g, about: 0.6, how: 0.6, ..BEAT });
}
/// The first two bars of the tune, and again, and again: each time from someone else, each time higher. The first of them has long been at the bottom.
fn one_by_one(p: &mut Page, g: f32) {
    let s = if p.black { MINOR } else { MAJOR };
    let v = tunes::part(&own(p).steps(), 0.0, 4.0);
    let all = p.or([(Brass, 0.0), (Reed, 12.0), (Pipe, 24.0), (Celesta, 36.0)], [(Conch, 0.0), (Stopped, 12.0), (Flute, 24.0), (Glass, 36.0)]);
    for (i, (h, up)) in all.into_iter().enumerate() { p.sings(home(h), h, &v, &s, Sing { from: i as f32 * 1.5, till: 8.0, up, loud: (0.52 - 0.06 * i as f32) * g, how: 0.5, side: -0.6 + 0.4 * i as f32, fits: true, ..SING }); }
    pounds(p, g * 0.9);
}
/// They hang over the edge, four beats, and nothing is done to them. There is one note; or two, that cannot stand one another; or only something that ticks; or somebody begins to hum, and leaves off.
fn hang(p: &mut Page) {
    let n = p.one(Bow_, Bow, 8.0, 4.3, -5.0, 0.24); n.how = 0.1;
    match p.r.below(4) {
        0 => { let n = p.one(Bow_, p.or(Lone, Rail), 7.9, 4.6, 24.0, 0.30); (n.to, n.how, n.side) = (23.0, 0.2, 0.1); }
        1 => for (h, side) in [(23.0, -0.5), (24.0, 0.5f32)] { let n = p.one(Bow_, p.or(Rim, Lone), if side < 0.0 { 8.0 } else { 8.5 }, 3.9, h, 0.22); (n.how, n.side) = (0.2, side); },
        2 => { for b in 0..4 { p.one(Points, Tic, 8.0 + b as f32, 0.05, 34.0 - b as f32, 0.30).side = -0.4; } p.one(Iron_, Iron, 9.5, 1.6, -7.0, 0.14).how = 0.2; }
        _ => { let h = p.or(Stopped, Flute); for (i, x) in [7.0, 7.0, 3.0].into_iter().enumerate() { let n = p.one(Pipes, h, 9.0 + THIRD * i as f32, if i == 2 { 1.6 } else { THIRD * 0.9 }, x + 12.0, 0.17); (n.how, n.side) = (0.1, 0.4); } }
    }
}
/// They are drawn in: six beats of something, as if from the next room; two in which it is still; and from beat 24 of the stroke on there is what `after` writes.
pub(super) fn settles(p: &mut Page, after: impl Fn(&mut Page)) {
    after(p);
    p.notes.retain(|n| n.at >= 7.9);
    let c = p.chords.clone();
    p.stands_on(p.or("Am7 | C/G | G6 | G4 | C | C | C | C", "Gm/Bb | Cm/G | Fm7 | G4 | Cm | Cm | Cm | Cm"));
    let s = if p.black { MINOR } else { MAJOR };
    let (low, pipe) = p.or((Brass, Pipe), (Conch, Flute));
    match turn(p, p.stroke() as usize, 5, 4) {
        // the second half of the tune, from the left and from the right
        0 => {
            p.sings(Horn, low, &tunes::part(&own(p).steps(), 8.0, 14.0), &s, Sing { up: 0.0, till: 6.0, loud: 0.30, how: 0.15, side: -0.4, ..SING });
            p.sings(Pipes, pipe, &tunes::part(&own_made(p).steps(), 8.0, 14.0), &s, Sing { up: 24.0, till: 6.0, loud: 0.24, how: 0.3, side: 0.4, ..SING });
        }
        // a pawl, that falls more and more slowly
        1 => { let (mut at, mut gap) = (0.0f32, 0.22f32); while at < 6.0 { p.one(Points, Link, at, 0.05, 33.0, 0.24).side = -0.5; p.one(Iron_, Plate, at + 0.02, 0.2, -5.0, 0.12).side = -0.5; at += gap; gap *= 1.22; } let n = p.one(Pipes, p.or(Reed, Stopped), 1.0, 5.0, 7.0, 0.22); (n.to, n.how) = (5.0, 0.1); }
        // two chords, as somebody lets go of a breath
        2 => p.lays(Pipes, p.or(Reed, Stopped), Lay { till: 6.0, many: 4, mid: 15.0, loud: 0.26, how: 0.15, held: 0.9, ..LAY }),
        // one voice, and nobody with it
        3 => p.sings(Bow_, p.or(Lone, Rim), &tunes::part(&own(p).steps(), 8.0, 14.0), &s, Sing { up: 12.0, till: 6.0, loud: 0.34, how: 0.25, ..SING }),
        // the first bar of it, and once more, farther off
        _ => for i in 0..2 { p.sings(On::Box, p.or(Chime, Rim), &tunes::part(&own(p).steps(), 0.0, 2.0), &s, Sing { from: 0.5 + 3.0 * i as f32, up: 24.0 - 12.0 * i as f32, loud: 0.30 - 0.1 * i as f32, side: -0.6 + 1.2 * i as f32, fits: true, ..SING }); },
    }
    let n = p.one(Bow_, Saw, 0.0, 5.6, -2.0, 0.13); (n.to, n.how, n.side) = (-6.0, 0.5, -0.6);
    // (the seventh, that ought to go home)
    let n = p.one(Horn, low, 6.0, 1.7, -1.0, 0.26); (n.how, n.side) = (0.1, -0.4);
    hum(p, 0.45, 0.3);
    for b in 0..16 { p.one(Heart_, Heart, b as f32, 0.4, 0.0, if b < 8 { 0.36 } else { 0.42 }); }
    p.chords = p.chords.iter().copied().filter(|q| q.0 < 8.0).chain(c.into_iter().filter(|q| q.0 >= 8.0)).collect();
}
/// The same, for whoever is not in the hall: behind the wall something very large has fallen. In the counting room the water in the carafe has shivered. Nobody mentions it.
pub(super) fn next_door(p: &mut Page, loud: f32) {
    if p.k() != 0 || p.which.town { return; }
    p.one(Heart_, Knock, 14.0, 2.0, -2.0, loud);
    p.one(Iron_, Iron, 14.0, 2.0, -12.0, loud * 0.35).how = 0.6;
    p.hush(14.05, 15.0, &[Heart_, Iron_, Ground]);
}
/// **The middle of a stroke:** the heads come off, everywhere at once, and the house sinks by a semitone. One blow. There is nothing at all; and then, after a while, one very high note that has been there all the time; or all that was
/// sounding, that lets itself down by half a note; or somebody who begins to say something, on one note, and does not know what. *It is over before one has heard it. What one hears is what is missing.*
pub(super) fn hinge(p: &mut Page, tail: f32) {
    let (skin, high) = p.or((Boiler, Rim), (Hide, Rail));
    p.one(Drums, skin, 0.0, 1.0, -9.0, 1.05);
    p.one(Iron_, Plate, 0.0, 2.0, 5.0, 0.55).how = 0.8;
    for (h, g) in [(-12.0, 0.7), (0.0, 0.5), (6.0, 0.38), (11.0, 0.30)] { p.one(Iron_, Iron, 0.0, 3.0, h, g).how = 0.95; }
    let from = p.r.range(2.4, 4.4);
    match turn(p, p.stroke() as usize, 4, 5) {
        0 => { let h = p.pick(&[47.0, 43.0, 45.0, 50.0, 41.0]); let n = p.one(Bow_, high, from, tail, h, 0.15); n.side = 0.3; if p.chance(0.4) { let n = p.one(Bow_, high, from + 2.0, tail - 1.5, h - 1.0, 0.11); n.side = -0.4; } }
        1 => { let hand = p.or(Pipe, Stopped); let third = p.or(28.0, 27.0); let up = p.pick(&[0.0, -5.0, 3.0]); for (i, h) in [13.0, 20.0, 25.0, third].into_iter().enumerate() { let n = p.one(Pipes, hand, from + 0.3 * i as f32, 4.9, h + up, 0.17); (n.to, n.how, n.side) = (h + up - 1.0, 0.1, -0.6 + 0.4 * i as f32); } }
        2 => { let hand = p.or(Comb, Glass); let (h, more) = (p.pick(&[36.0, 31.0, 38.0, 28.0]), p.pick(&[0.5, 0.25, 1.0])); let mut at = from; for i in 0..6 { p.one(On::Box, hand, at, 1.0, h, 0.28 - 0.03 * i as f32).side = -0.3; at += 1.0 + more * i as f32; if at > tail + 3.0 { break; } } }
        _ => { let hand = p.or(Lone, Flute); let h = p.pick(&[19.0, 15.0, 22.0, 24.0]); for (at, long, d) in [(from + 1.5, 3.6, 0.0), (from + 5.5, 2.0, -1.0), (from + 8.0, 2.5, 2.0)] { if d > 0.0 && !p.chance(0.4) { break; } let n = p.one(home(hand), hand, at, long, h + d, 0.20); (n.how, n.side) = (0.1, -0.3); } }
    }
    // (not even the heart)
    p.notes.retain(|n| n.on != Heart_ || n.at < 0.3 || n.at >= 3.9);
}

/// The last phrase of a stroke, wherever one hears the hall: a bass that goes round and round and comes no farther, drums that find themselves, one note that rises; and four beats before the
/// end a bell, and everybody breathes in.
pub(super) fn gathers(p: &mut Page) {
    let g = p.pick(&[0usize, 1, 2]);
    p.stands_on(p.or(["C5 | C5 | Db | C5 | C5 | Db | Dø | G4 G7", "Cm | Fm | Cm | Fm | Ab | Fo | Dø | G4 G7", "C5 | B! | C5 | B! | C! | Db! | D! | G4 G7"], ["Cm | Cm | Db | Cm | Cm | Db | Fm/Ab | G4 G7", "Cm | Eb | F#o7 | Fm | Ab | Gm7 | Dø | G4 G7", "C! | C! | B! | C! | C! | Db! | D! | G4 G7"])[g]);
    hum(p, 0.6, 0.8);
    heart(p, 0.6);
    let (skin, low, bell) = p.or((Boiler, Brass, Bell), (Hide, Conch, Gong));
    let how = p.pick(&[
        "o..o..o.|o..o..o.|x..x..x.|x..x.xx.|x..x..x.|x..x.xx.|X..x..x.|X.xx.xxx",
        "o.......|o...o...|x...x...|x...x.x.|x.x.x.x.|x.x.xxx.|X.x.x.x.|XxXxXxXx",
        "o....o..|..o....o|x..x..x.|..x..x..|x..x..x.|x.xx.xx.|X.xX.xX.|XxxXxxXx",
    ]);
    p.beats(Drums, skin, how, Beat { unit: EIGHTH, high: -7.0, loud: 0.48, about: 0.5, ..BEAT });
    let bass = p.pick(&["b---b---", "b-----5-", "b-b-5-b-"]);
    p.walks(Horn, low, bass, Beat { unit: QUARTER, loud: 0.36, long: 0.9, how: 0.4, ..BEAT });
    let iron = p.pick(&["x..x..x.", "x.x..x..", "x...x..x"]);
    p.beats(Iron_, Iron, iron, Beat { unit: EIGHTH, high: 12.0, loud: 0.20, about: 0.6, how: 0.3, ..BEAT });
    p.grows(Iron_, &[(0.0, 0.2), (15.0, 1.6)]);
    p.grows(Drums, &[(0.0, 0.5), (15.0, 1.25)]);
    p.grows(Horn, &[(0.0, 0.5), (14.0, 1.2)]);
    match p.r.below(3) {
        0 => { let hand = p.or(Rail, Lone); rises(p, hand, 4.0, 11.6, 23.0, 35.0, 0.30); }
        // step by step, whoever is there
        1 => { let hand = p.or(Pipe, Flute); let mut h = 16.0; for i in 0..12 { let at = 4.0 + i as f32; let c = p.chord(at); h = c.near(h + 2.2).max(h + 0.5); let n = p.one(Pipes, hand, at, 0.95, h.min(38.0), 0.16 + 0.016 * i as f32); n.how = 0.3 + 0.04 * i as f32; } }
        // the tune, as slowly as it can be sung, and it gets as far as its fourth note
        _ => { let v = tunes::moved(&tunes::part(&own(p).steps(), 0.0, 4.0), 3.0, 0); let s = if p.black { MINOR } else { MAJOR }; let hand = p.or(Pipe, Conch); p.sings(home(hand), hand, &v, &s, Sing { from: 2.0, till: 14.0, up: 12.0, loud: 0.30, how: 0.5, held: 1.0, fits: true, ..SING }); let hand = p.or(Rail, Lone); rises(p, hand, 9.0, 6.6, 28.0, 35.0, 0.26); }
    }
    p.one(Points, Edge, 11.0, 4.9, 0.0, 0.55).how = 1.0;
    p.one(Iron_, bell, 12.0, 3.0, p.or(12.0, -5.0), 0.75).how = 0.7;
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
fn hunt(p: &mut Page) {
    let g = p.pick(&[ground::HUNT, ground::HUNT, "Cm | Cm | Bm | Bm | Bbm | Bbm | Am | G7", "Cm | Db | Cm | Db | F#m | G7 | F#m | G7"]);
    p.stands_on(g);
    let (low, skin, high) = p.or((Bow, Boiler, Brass), (Neck, Hide, Conch));
    hum(p, 0.5, 1.0);
    let n = p.which.n;
    // how it goes: with all it has; at first only the feet, and then all of it; half as fast, and twice as heavy; or it stops every other bar, and one hears one's own steps
    let how = turn(p, n as usize, 4, 8);
    let all = if how == 1 { 8.0 } else { 0.0 };
    // the feet
    p.walks(Bow_, low, ["bbbb5bb7|bbbb7b5b", "bbbb5bb7|bbbb7b5b", "b.bbb.bb|5.b7b.b.", "bb.bb.b5|bb.b7.b."][how], Beat { unit: 0.25, high: 0.0, loud: 0.42, long: 0.7, how: 0.75, side: -0.2, ..BEAT });
    p.walks(Bow_, p.or(Pizz, Neck), "8.8.8.8.|8.8.88.8", Beat { from: all, unit: 0.25, loud: 0.30, long: 0.5, side: 0.4, how: 0.8, ..BEAT });
    let beat = if how == 2 { "X.......|x.....xx" } else { p.pick(&["X.xx.xx.", "X.xxx.xx", "X.x.xxx.", "X..xx.x."]) };
    p.beats(Drums, skin, beat, Beat { from: all, unit: 0.25, high: if how == 2 { -9.0 } else { -5.0 }, loud: if how == 2 { 0.85 } else { 0.62 }, about: 0.5, how: 0.6, ..BEAT });
    let rattle = p.pick(&["..x...x...x..xx.", "x..x..x...x.x...", "....x.......x.xx"]);
    p.beats(Drums, Snare, rattle, Beat { unit: 0.125, high: 14.0, loud: 0.28, about: 0.3, ..BEAT });
    let iron = p.pick(&["x..x..x.x..x.xx.", "x.x..x..x.x..x..", "x...x..x..x...x."]);
    p.beats(Iron_, p.or(Anvil, Iron), iron, Beat { from: all, unit: 0.125, high: p.or(33.0, 21.0), loud: 0.20, about: 0.7, how: 0.2, ..BEAT });
    // the horn, on the first of every four bars
    for i in 0..2 {
        let at = i as f32 * 8.0;
        if at < all { continue; }
        let c = p.chord(at);
        for (j, h) in [0.0, 7.0, 13.0].into_iter().enumerate() { let n = p.one(Horn, Hooter, at, 3.2, c.root as f32 % 12.0 + h - if c.root > 6 { 12.0 } else { 0.0 }, 0.42 - 0.05 * j as f32); n.side = [-0.6, 0.0, 0.6][j]; }
        // blows of brass, off the beat
        let off = p.pick(&[[4.75, 5.5, 6.75, 7.5], [4.5, 5.25, 6.0, 7.75], [3.5, 5.75, 6.5, 7.25]]);
        for t in off { let c = p.chord(at + t); for (j, h) in c.laid(3, 5.0, 1).into_iter().enumerate() { let n = p.one(Horn, high, at + t, 0.22, h, 0.44); (n.how, n.side) = (0.95, [-0.5, 0.0, 0.5][j]); } }
    }
    match n % 3 {
        0 => { let v = tunes::moved(&STAFF.steps(), 0.5, 0); p.sings(Points, p.or(Bone, Clap), &v, &MAJOR, Sing { up: 24.0, loud: 0.34, side: 0.5, ..SING }); p.sings(Points, p.or(Bone, Clap), &v, &MAJOR, Sing { from: 8.0, up: 27.0, loud: 0.38, side: -0.5, ..SING }); }
        1 => { let v = tunes::part(&own(p).steps(), 0.0, 8.0); for i in 0..2 { let h = p.or(Brass, Conch); p.sings(Horn, h, &v, &MINOR, Sing { from: i as f32 * 8.0 + 1.0, till: 8.0 * (i + 1) as f32, up: 12.0 + 3.0 * i as f32, loud: 0.34, how: 0.9, fits: true, ..SING }); } }
        _ => { rises(p, Rail, 0.0, 8.0, 27.0, 36.0, 0.24); rises(p, Lone, 8.0, 7.8, 30.0, 39.0, 0.28); }
    }
    for b in 0..16 { p.one(Heart_, Heart, b as f32, 0.4, 0.0, 0.8); p.one(Heart_, Heart, b as f32 + 0.5, 0.4, 2.0, 0.55); }
    // ---- all of them stand still, and so does whoever is behind one
    if how == 3 { for at in [7.0, 15.0] { p.hush(at, at + 1.0, &[Heart_, Ground]); for t in [0.0, 0.25, 0.5] { p.one(Points, Clap, at + t, 0.04, 9.0, 0.22).side = 0.7 - 0.5 * t; } } }
}

/// **Somebody one knows is on the Line.** They have eight notes that nobody else has. One hears seven of them, now and then, wherever one is; the nearer it comes the slower they are, and the lower.
fn theirs(p: &mut Page, seed: u64, how: u8) {
    let v = tunes::eight(seed);
    let hand = p.or(Fork, Rim);
    let (slow, up, loud, times): (f32, f32, f32, &[f32]) = match how { 1 => (1.0, 36.0, 0.26, &[9.0]), 2 => (1.5, 24.0, 0.34, &[2.0, 9.0]), _ => (2.0, 12.0, 0.42, &[1.0]) };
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
        // four strokes, each a step lower, and the last of them stays
        Has::Four => (0..4).map(|i| n(Iron_, or(Bell, Gong), i as f32 * 2.0, if i == 3 { 6.0 } else { 2.0 }, low + 19.0 - [0.0, 2.0, 4.0, 7.0][i], 0.50 - 0.05 * i as f32, 0.6, 0.0)).collect(),
        // (that is for whoever says it, and for the choir)
        Has::Sings(..) => vec![],
        // the eighth
        Has::Fetched(seed) => { let v = tunes::eight(seed); v.iter().enumerate().map(|(i, (at, h))| n(On::Box, or(Comb, Glass), at * 1.0, if i == 7 { 3.0 } else { 0.4 }, *h as f32 + 36.0, if i == 7 { 0.55 } else { 0.40 }, 0.5, 0.0)).collect() }
    }
}
