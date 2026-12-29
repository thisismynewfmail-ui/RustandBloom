//! What has to hold for the music of the great works, whoever writes for it next.

use super::choir::Singer;
use super::halls::Hall;
use super::hands::{self, Hand, Play};
use super::page::{On, Page, LAYERS, PAGE};
use super::strands::RATE;
use super::*;
use std::collections::BTreeSet;

fn singers(n: u64) -> Vec<Singer> {
    (0..n).map(|i| Singer { id: 100 + i * 37, class: (i % 5) as u8, high: 1.0, far: 4.0 + 3.0 * i as f32, hurts: 0.0, rides: i % 3 == 0 }).collect()
}
/// All ten strips and the four mouths in one, as loud as they are mixed.
fn all_of(h: &Half, g: &[f32; LAYERS]) -> Tape {
    let mut v = vec![[0.0f32; 2]; h.long];
    for (s, g) in h.strips.iter().zip(g) { if let Some(s) = s { assert_eq!(s.len(), h.long); for (a, b) in v.iter_mut().zip(s) { a[0] += b[0] * g; a[1] += b[1] * g; } } }
    for (_, s) in h.mouths.iter().flatten() { assert_eq!(s.len(), h.long); for (a, b) in v.iter_mut().zip(s) { a[0] += b * g[On::Choir as usize] * 0.7; a[1] += b * g[On::Choir as usize] * 0.7; } }
    v
}
/// So many beats of it, from beat `from` on.
fn plays(house: u8, from: u64, beats: u64, mood: impl Fn(f64) -> Mood) -> Tape {
    let mut band = Band::new(house, 5);
    let mut levels = Levels::default();
    let mut out = vec![];
    for half in from * 2..(from + beats) * 2 {
        let beat = half as f64 * 0.5;
        let m = mood(beat);
        let h = band.goes(half, &m);
        assert_eq!(h.long, m.beat as usize * 16);
        let g = levels.goes(h.long as f32 / RATE, beat, &m);
        out.extend(all_of(&h, &g));
    }
    out
}
fn loud(v: &[[f32; 2]]) -> f32 {
    10.0 * (v.iter().map(|x| x[0] * x[0] + x[1] * x[1]).sum::<f32>() / v.len().max(1) as f32 + 1e-12).log10()
}

/// Whatever is written in any hall, in either house, in peace or not, for a quarter of an hour, can be played: it lies on the page, and where the instrument has it.
#[test]
fn every_page_can_be_played() {
    let mut wrong: Vec<String> = vec![];
    for house in 0..2 {
        let band = Band::new(house, 11);
        for hall in Hall::ALL {
            for state in [State::Calm, State::Watched, State::Hunted] {
                for n in 0..48 {
                    let p = band.page(n, hall, state, (n % 9 == 4).then_some((77, (n % 3) as u8 + 1)));
                    if p.notes.len() >= 1500 { wrong.push(format!("{hall:?} {state:?} {n}: {} notes", p.notes.len())); }
                    if !p.notes.iter().any(|q| q.on == On::Ground) { wrong.push(format!("{hall:?} {state:?} {n}: no ground under it")); }
                    for q in &p.notes {
                        let hz = if hands::pitched(q.hand) { DO * 2f32.powf(q.high / 12.0) } else { 440.0 };
                        let what = if !(q.at >= -1.0 && q.at < PAGE && q.long > 0.0 && q.long < 24.0) { "is not on the page" }
                            else if !(q.loud >= 0.0 && q.loud < 1.6 && q.how >= 0.0 && q.how <= 1.2 && q.side.abs() <= 1.0) { "cannot be played like that" }
                            else if !(q.high.is_finite() && q.to.is_finite() && (20.0..9000.0).contains(&hz)) { "is where the instrument has nothing" }
                            else if q.on == On::Choir { "is for whoever hangs there, and nobody writes for them" }
                            else { continue };
                        wrong.push(format!("{hall:?} {state:?}, house {house}, phrase {n}: {q:?} {what}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} faults, of which\n{}", wrong.len(), wrong.iter().step_by(1 + wrong.len() / 30).cloned().collect::<Vec<_>>().join("\n"));
}

/// What one would know a phrase by again: who begins which note when, without the hum and the heart.
fn known_by(p: &Page) -> Vec<u32> {
    let mut v: Vec<u32> = p.notes.iter().filter(|q| !matches!(q.on, On::Ground | On::Heart) && q.loud > 0.05).map(|q| (q.on as u32) << 28 | (q.hand as u32) << 20 | ((q.at * 12.0).round() as i32 + 16) as u32 & 0xFF | (((q.high * 2.0).round() as i32 + 128) as u32 & 0xFF) << 8).collect();
    v.sort_unstable();
    v.dedup();
    v
}
/// How many there are of both.
fn of_both(a: &[u32], b: &[u32]) -> usize {
    let (mut i, mut j, mut n) = (0, 0, 0);
    while i < a.len() && j < b.len() { match a[i].cmp(&b[j]) { std::cmp::Ordering::Less => i += 1, std::cmp::Ordering::Greater => j += 1, _ => { i += 1; j += 1; n += 1; } } }
    n
}
/// An hour in one place, and nothing is played twice: of no two phrases more than nineteen notes in twenty are the same. (Before the works, in the street, the chimneys take a quarter of an hour over their tune: there it is the
/// same tune, and that is meant.)
#[test]
fn nothing_is_played_twice_within_an_hour() {
    let mut wrong: Vec<String> = vec![];
    for house in 0..2 {
        let band = Band::new(house, 3);
        for hall in Hall::ALL {
            if hall == Hall::Street { continue; }
            let (scene, v): (Vec<usize>, Vec<Vec<u32>>) = (0..193).map(|n| { let p = band.page(n, hall, State::Calm, None); (p.scene, known_by(&p)) }).unzip();
            for (i, a) in v.iter().enumerate() {
                for (j, b) in v.iter().enumerate().skip(i + 1) {
                    if a.len().max(b.len()) < 12 { continue; }
                    let same = of_both(a, b) as f32 / a.len().max(b.len()) as f32;
                    if same >= 0.96 { wrong.push(format!("{hall:?}, house {house}: phrases {i} and {j} ({} and {} of the stroke, scenes {} and {}) are the same, {:.0} of 100", i % 8, j % 8, scene[i], scene[j], same * 100.0)); }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} times, of which\n{}", wrong.len(), wrong.iter().step_by(1 + wrong.len() / 90).cloned().collect::<Vec<_>>().join("\n"));
}
/// The same phrase is the same whenever somebody asks for it: nothing of it is remembered, and nothing has to be saved.
#[test]
fn a_page_is_the_same_again() {
    let (a, b) = (Band::new(1, 9), Band::new(1, 9));
    for n in [0, 5, 77] { for hall in Hall::ALL { assert_eq!(a.page(n, hall, State::Calm, None).notes, b.page(n, hall, State::Calm, None).notes); } }
}
/// Every instrument comes to an end by itself, and says nothing but numbers.
#[test]
fn every_note_ends() {
    for h in hands::all() {
        for (hz, secs) in [(94.4, 0.5), (377.6, 1.0), (1510.0, 0.2)] {
            let mut v = hands::strands(h, &Play { hz, to: hz * 1.03, secs, loud: 0.8, side: 0.3, how: 0.7, seed: 4 });
            let (mut n, mut most) = (0, 0.0f32);
            while !v.is_empty() {
                let (mut l, mut r) = (vec![0.0f32; 3200], vec![0.0f32; 3200]);
                v.retain_mut(|q| q.run(&mut l, &mut r));
                for x in l.iter().chain(&r) { assert!(x.is_finite(), "{h:?}"); most = most.max(x.abs()); }
                n += 1;
                assert!(n < 260, "{h:?} at {hz} still sounds after {} s", n / 10);
            }
            assert!(most > 0.003, "{h:?} at {hz} says nothing");
            assert!(most < 3.0, "{h:?} at {hz} is as loud as {most}");
        }
    }
}
/// It is made half a beat at a time, and one does not hear where: at the seams it goes on as it does everywhere else. And that stays so when somebody is at the wheel.
#[test]
fn there_is_no_seam() {
    let mut band = Band::new(0, 5);
    let mut ends: [Option<([f32; 2], [f32; 2])>; LAYERS] = [None; LAYERS];
    for half in 40u64..104 {
        let m = Mood { hall: Hall::Nave, beat: if half < 70 { 1165 } else { 1040 }, hangs: singers(5), ..Mood::default() };
        let h = band.goes(half, &m);
        for (i, s) in h.strips.iter().enumerate() {
            let Some(s) = s else { ends[i] = None; continue };
            // (how far it goes from one value to the next, inside)
            let bend = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| (a[0] - 2.0 * b[0] + c[0]).abs().max((a[1] - 2.0 * b[1] + c[1]).abs());
            let most = s.windows(3).map(|w| bend(w[0], w[1], w[2])).fold(0.0, f32::max);
            if let Some((a, b)) = ends[i] {
                // (what is struck on the beat may begin there: that is no seam)
                let at = bend(a, b, s[0]).max(bend(b, s[0], s[1]));
                assert!(at <= most.max(0.02) * 1.5 + 0.02, "{:?}, half beat {half}: {at} where it is never more than {most}", page::ALL[i]);
            }
            ends[i] = Some((s[s.len() - 2], s[s.len() - 1]));
        }
    }
}
/// Nobody sings but whoever hangs there; whoever is hurt is silent within a tenth of a second; and nobody sings while somebody is hunted.
#[test]
fn only_those_who_hang_there_sing() {
    let mut band = Band::new(0, 5);
    // (the verse, phrase 5 of a stroke)
    for half in 160u64..192 { let h = band.goes(half, &Mood { hall: Hall::Necks, ..Mood::default() }); assert!(h.strips[On::Choir as usize].is_none() && h.mouths.iter().all(|m| m.is_none())); }
    let mut band = Band::new(0, 5);
    let mut sang = BTreeSet::new();
    let who = singers(6);
    for half in 160u64..192 {
        let mut v = who.clone();
        if half >= 180 { v[0].hurts = 1.0; }
        let h = band.goes(half, &Mood { hall: Hall::Necks, hangs: v, ..Mood::default() });
        for (id, s) in h.mouths.iter().flatten() {
            assert!(who.iter().any(|w| w.id == *id));
            sang.insert(*id);
            if *id == who[0].id && half > 180 { assert!(s.iter().all(|x| x.abs() < 1e-4), "whoever is hurt goes on singing in half beat {half}"); }
        }
    }
    assert!(sang.len() >= 3 && sang.contains(&who[0].id), "{sang:?} sang");
    for half in 192u64..224 { let h = band.goes(half, &Mood { hall: Hall::Necks, hangs: who.clone(), hunted: 1.0, ..Mood::default() }); if half > 194 { assert!(h.mouths.iter().all(|m| m.is_none())); } }
}
/// It is never too loud, and never dead: in the great hall and beside the fires, at the walls, in the middle of a stroke, and when somebody is after one. Not even the hunt reaches the ceiling for long.
#[test]
fn it_is_never_too_loud() {
    for (house, hall, from, hunted, lo, hi) in [(0, Hall::Nave, 0u64, 0.0, -44.0, -15.0), (1, Hall::Fires, 0, 0.0, -44.0, -13.0), (0, Hall::Teeth, 64, 0.0, -44.0, -13.0), (1, Hall::Nave, 40, 1.0, -34.0, -11.0), (0, Hall::Intake, 16, 0.0, -44.0, -19.0), (1, Hall::Lamps, 32, 0.0, -48.0, -17.0)] {
        let v = plays(house, from, 16, |_| Mood { hall, hunted, hangs: singers(6), ..Mood::default() });
        let l = loud(&v);
        assert!((lo..hi).contains(&l), "{hall:?} in house {house}: {l} decibels");
        let over = v.iter().filter(|x| x[0].abs().max(x[1].abs()) > 1.0).count() as f32 / v.len() as f32;
        assert!(over < 0.004, "{hall:?} in house {house}: over the edge for {} of 1000", over * 1000.0);
    }
}
/// It follows: whoever is hunted hears it with the next beat; a new hall comes with the next bar; the great press is its drum; and the house stands a semitone lower from the middle of each stroke on.
#[test]
fn it_follows_what_happens() {
    let mut band = Band::new(0, 5);
    let calm = Mood { hall: Hall::Lamps, ..Mood::default() };
    for half in 64u64..75 { band.goes(half, &calm); }
    assert!(!band.sounds()[On::Drums as usize]);
    // hunted from the middle of a beat on
    band.goes(75, &Mood { hunted: 1.0, ..calm.clone() });
    band.goes(76, &Mood { hunted: 1.0, ..calm.clone() });
    assert_eq!(band.state, State::Hunted);
    band.goes(77, &Mood { hunted: 1.0, ..calm.clone() });
    assert!(band.sounds()[On::Drums as usize] && band.sounds()[On::Bow as usize]);
    // another hall: not before the bar
    let mut band = Band::new(0, 5);
    for half in 64u64..70 { band.goes(half, &calm); }
    for half in 70u64..72 { band.goes(half, &Mood { hall: Hall::Fires, ..calm.clone() }); assert_eq!(band.hall, Hall::Lamps); }
    band.goes(72, &Mood { hall: Hall::Fires, ..calm.clone() });
    assert_eq!(band.hall, Hall::Fires);
    // a blow on beat 37.5: there is a drum in that half beat, and not in the one before it
    let mut band = Band::new(0, 5);
    let m = Mood { hall: Hall::Lamps, blows: vec![Blow { at: 37.5, heavy: 1.0, near: 1.0 }], ..Mood::default() };
    let loud = |h: &Half| h.strips[On::Drums as usize].as_ref().map_or(0.0, |s| s.iter().map(|x| x[0].abs()).fold(0.0, f32::max));
    let v: Vec<f32> = (64u64..77).map(|half| loud(&band.goes(half, &m))).collect();
    assert!(v[11] > 0.1 && v[10] < 0.02, "{v:?}");
    // and before the greatest of them everybody holds their breath
    let mut l = Levels::default();
    for _ in 0..200 { l.goes(0.05, 30.0, &m); }
    let before = l.goes(0.05, 34.0, &m)[On::Pipes as usize];
    for _ in 0..8 { l.goes(0.05, 37.0, &m); }
    assert!(l.goes(0.05, 37.0, &m)[On::Pipes as usize] < before * 0.2);
    for _ in 0..8 { l.goes(0.05, 37.5, &m); }
    assert!(l.goes(0.05, 37.5, &m)[On::Pipes as usize] > before * 0.8);
    // somebody has seen to it that the walls do not go: there is a hole where they would be heard, and after it everything goes on
    let mut l = Levels::default();
    let m = Mood { hall: Hall::Necks, walls: false, ..Mood::default() };
    for _ in 0..200 { l.goes(0.05, 120.0, &m); }
    let before = l.goes(0.05, 127.0, &m)[On::Pipes as usize];
    for _ in 0..8 { l.goes(0.05, 128.5, &m); }
    assert!(l.goes(0.05, 136.0, &m)[On::Pipes as usize] < before * 0.2);
    for _ in 0..8 { l.goes(0.05, 144.0, &m); }
    assert!(l.goes(0.05, 144.0, &m)[On::Pipes as usize] > before * 0.8);
    // the semitone
    let mut band = Band::new(1, 5);
    let m = Mood { hall: Hall::Nave, ..Mood::default() };
    assert_eq!(band.goes(0, &m).key, 0.0);
    assert_eq!(band.goes(128, &m).key, -1.0);
    assert_eq!(band.goes(256, &m).key, 0.0);
}
/// Whatever somebody does at the wheel: a beat is as long as the house says, and all of it together stays with it, for the band is never more than half a beat ahead.
#[test]
fn it_goes_by_the_clock_of_the_house() {
    for beat in [900, 1000, 1165, 1400] { let mut band = Band::new(0, 5); let h = band.goes(0, &Mood { beat, ..Mood::default() }); assert_eq!(h.long * 1000, (beat as usize) * RATE as usize / 2); }
    // the voices follow the wheel bit by bit, and get there
    let mut band = Band::new(0, 5);
    let m = Mood { beat: 1000, ..Mood::default() };
    let first = band.goes(8, &m).key;
    let mut last = first;
    for half in 9u64..64 { let k = band.goes(half, &m).key; assert!((k - last).abs() < 0.07 || (k - last).abs() > 0.9); last = k; }
    assert!(first < 0.2 && (last - 12.0 * 1.165f32.log2()).abs() < 0.1, "{first} .. {last}");
}
/// In the works of a town no walls move: no page of it has the fall in it, the house stays in its key, and nobody holds their breath. And there too nothing is played twice within a quarter of an hour.
#[test]
fn in_a_town_no_walls_move() {
    for house in 0..2 {
        let mut band = Band::of_a_town(house, 4);
        for hall in [Hall::Nave, Hall::Limbs, Hall::Fires, Hall::Intake] {
            let v: Vec<Page> = (0..48).map(|n| band.page(n, hall, State::Calm, None)).collect();
            for p in &v { assert!(p.notes.iter().filter(|q| q.on == On::Horn && q.at > 12.0 && q.at < 14.0 && q.long < 0.2).count() < 12, "{hall:?}"); }
            for i in 0..48 { for j in i + 1..48 { let (a, b) = (known_by(&v[i]), known_by(&v[j])); if a.len().max(b.len()) >= 12 { assert!((of_both(&a, &b) as f32) < 0.96 * a.len().max(b.len()) as f32, "{hall:?}: {i} and {j}"); } } }
        }
        let m = Mood { hall: Hall::Nave, town: true, ..Mood::default() };
        assert_eq!((band.goes(0, &m).key, band.goes(160, &m).key), (0.0, 0.0));
        let mut l = Levels::default();
        for _ in 0..200 { l.goes(0.05, 10.0, &m); }
        assert_eq!(l.goes(0.05, 14.5, &m), l.goes(0.05, 10.5, &m));
    }
}
/// It breaks off without a click, when somebody has to wait for the next bar; and goes on from there as if nothing had been the matter.
#[test]
fn it_breaks_off_and_goes_on() {
    let mut band = Band::new(0, 5);
    let m = Mood { hall: Hall::Fires, hangs: singers(4), ..Mood::default() };
    let mut last = 0.0;
    for half in 64u64..90 { last = all_of(&band.goes(half, &m), &[1.0; LAYERS]).last().map_or(0.0, |x| x[0]); }
    let v = all_of(&band.rests(90, 24000), &[1.0; LAYERS]);
    assert!((v[0][0] - last).abs() < 0.12, "from {last} to {}", v[0][0]);
    assert!(loud(&v[20000..]) < loud(&v[..4000]) - 20.0, "{} decibels, and in the end {}", loud(&v[..4000]), loud(&v[20000..]));
    let on = loud(&all_of(&band.goes(96, &m), &[1.0; LAYERS]));
    assert!(on > -40.0, "{on} decibels");
}
/// What anybody would call the same loudness: every instrument, played with all it has, within a few decibels of the others.
#[test]
fn hands_are_level() {
    for h in hands::all() {
        if matches!(h, Hand::Knock | Hand::Heart | Hand::Tick | Hand::Tic | Hand::Hum | Hand::Switch | Hand::Clap) { continue; }
        let mut v = hands::strands(h, &Play { hz: DO * 2.0, to: DO * 2.0, secs: 1.0, loud: 1.0, side: 0.0, how: 0.5, seed: 2 });
        let (mut l, mut r) = (vec![0.0f32; 12800], vec![0.0f32; 12800]);
        v.retain_mut(|q| q.run(&mut l, &mut r));
        let d = 10.0 * (l.iter().chain(&r).map(|x| x * x).sum::<f32>() / 12800.0 + 1e-12).log10();
        assert!((-34.0..-6.0).contains(&d), "{h:?}: {d:.1} decibels");
    }
}
/// Whoever says a verse that everybody knows there sings it, from the next bar on, on the notes that belong to its words; and with the second line of it the next one comes in. Somebody who is not there does not; and nobody does whom somebody is after.
#[test]
fn whoever_says_a_verse_sings_it() {
    let who = singers(4);
    for verse in 0..tunes::VERSES.len() as u8 {
        let t = tunes::VERSES[verse as usize].tune;
        let mut band = Band::new(verse as u64 as u8 & 1, 5);
        // (in the seventh phrase of a stroke, in which nobody has the tune)
        let says = |half: u64| if half >= 197 { vec![(1, Has::Sings(who[2].id, verse))] } else { vec![] };
        let (mut first, mut second, mut loud) = (vec![], BTreeSet::new(), 0.0f32);
        for half in 192u64..224 {
            let mut hangs = who.clone();
            hangs.iter_mut().for_each(|w| w.rides = false);
            let h = band.goes(half, &Mood { hall: Hall::Necks, hangs, has: says(half), ..Mood::default() });
            for (id, high, tune) in band.choir.who() {
                if !tune { continue; }
                if id == who[2].id { first.push((half, high)); } else { second.insert((half, id)); }
            }
            if let Some(m) = h.mouths.iter().flatten().find(|m| m.0 == who[2].id) { if (200..200 + t.long() as u64 * 2).contains(&half) { loud = loud.max(m.1.iter().fold(0.0, |a, x| a.max(x.abs()))); } }
        }
        // it begins with the bar after the one in which it was said, and lasts as long as the verse
        assert_eq!(first.first().map(|f| f.0), Some(200), "verse {verse}");
        assert!(first.last().is_some_and(|f| (f.0 as f32 - (199.0 + t.long() * 2.0)).abs() <= 1.0), "verse {verse}: {first:?}");
        assert!(loud > 0.05, "verse {verse}: one hears nothing of it, {loud}");
        // it goes up and down as the tune does
        let v = t.steps();
        let (up, down) = (v.iter().map(|s| s.step).max().unwrap_or(0), v.iter().map(|s| s.step).min().unwrap_or(0));
        let (hi, lo) = (first.iter().map(|f| f.1).fold(f32::MIN, f32::max), first.iter().map(|f| f.1).fold(f32::MAX, f32::min));
        assert!(hi - lo >= (up - down) as f32 && hi - lo <= (up - down) as f32 * 2.0 + 2.0, "verse {verse}: from {lo} to {hi}");
        // the next one, and nobody else, with the second line
        if t.long() > 4.5 {
            assert_eq!(second.first().map(|s| s.0), Some(208), "verse {verse}");
            assert_eq!(second.iter().map(|s| s.1).collect::<BTreeSet<_>>().len(), 1);
        } else { assert!(second.is_empty()); }
    }
    // somebody is after one: nobody sings
    let mut band = Band::new(0, 5);
    for half in 192u64..224 {
        band.goes(half, &Mood { hall: Hall::Necks, hangs: who.clone(), hunted: 1.0, has: vec![(1, Has::Sings(who[2].id, 1))], ..Mood::default() });
        assert!(half < 195 || band.choir.who().next().is_none());
    }
    // and nobody sings who is not there
    let mut band = Band::new(0, 5);
    for half in 192u64..224 { band.goes(half, &Mood { hall: Hall::Necks, has: vec![(1, Has::Sings(99, 1))], ..Mood::default() }); assert!(!band.choir.sings()); }
}
/// One's own heart is quicker as long as one is afraid; it comes to rest in the great one, on its beat, and then nobody hears it any more.
#[test]
fn ones_own_heart_comes_to_rest() {
    for phase in [0u64, 3, 7] {
        let mut own = Own::default();
        let mut v = vec![];
        for half in 0u64..400 {
            let m = Mood { hunted: if half < 21 + phase { 1.0 } else { 0.0 }, ..Mood::default() };
            if let Some((off, hard)) = own.goes(half, &m) { v.push((half as f32 * HALF + off, hard)); }
        }
        let gaps: Vec<f32> = v.windows(2).map(|w| w[1].0 - w[0].0).collect();
        assert!(gaps[4..12].iter().all(|g| *g < 0.62), "{gaps:?}");
        assert!(gaps.iter().all(|g| (0.45..1.35).contains(g)), "{gaps:?}");
        let last = v[v.len() - 1];
        assert!((last.0 - last.0.round()).abs() < 0.06 && last.1 < 0.27, "it stops at {last:?}");
        assert!((40.0..110.0).contains(&last.0), "it is heard until beat {}", last.0);
    }
    let mut own = Own::default();
    assert!((0u64..200).all(|half| own.goes(half, &Mood::default()).is_none()));
}
