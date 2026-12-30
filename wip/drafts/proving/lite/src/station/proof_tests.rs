//! What has to hold in the proof, at the hand that signs, in the show house, at Pickup and for the four that go home with people, however the dice fall: what they say has happened happens once, and in its order; whatever comes on
//! the table goes off it again; whoever is asked has something to say; and whoever goes about there on two feet does not slide.

use super::cradle::{beats, COMES};
use super::*;
use crate::body::{Part, WHOLE};
use crate::check::moment;
use crate::kit::Id;
use crate::rig::Spot;
use crate::score::{Deed, What};
use std::collections::BTreeSet;

/// Where the table comes, and goes.
const AT_THE_TABLE: [&str; 3] = ["proof", "graver", "parlour"];
/// Those that go home with somebody.
const AT_HOME: [&str; 4] = ["doorward", "nightwatch", "journeyman", "wireless"];
const ALL_OF_THEM: [&str; 8] = ["pickup", "proof", "graver", "parlour", "doorward", "nightwatch", "journeyman", "wireless"];

/// As different as they come: large and small, awake or not, with both arms or one, quiet or furious.
fn somebody(option: u8, n: u64) -> Job {
    let has = if n % 13 == 12 { 0 } else { [WHOLE, WHOLE, WHOLE & !Part::ArmL.bit(), Part::Head.bit() | Part::Torso.bit(), WHOLE & !Part::LegL.bit() & !Part::LegR.bit(), WHOLE & !Part::ArmR.bit(), Part::Head.bit(), WHOLE][n as usize % 8] };
    let f = |k: u64| (crate::dice::mix(n.wrapping_mul(977) ^ k) % 1000) as f32 / 1000.0;
    let mind = Mind { there: true, on: n % 7 != 2, glad: f(1) * 2.0 - 1.0, fear: f(2), cross: f(3), mute: f(4) * f(5), class: (n % 5) as u8, ..Default::default() };
    Job { option, seed: n, has, tall: [1.65, 1.2, 2.0, 1.4, 1.8, 0.95][n as usize % 6], grade: 1 + (n % 5) as u8, awake: n % 7 != 2, cruel: f(6), fight: f(7), much: f(8), mind, temper: (n % 8) as u8, many: [0, 1, 2, 32, 16, 64, 2, 1][n as usize % 8], word: signed(["Elsie Brandt", "Magda Unger", "Vera Kuhn", ""][n as usize % 4]), kind: (n * 7 % 24) as u8, place: [0, 7, 25, 3, 30, 12, 24, 45, 5][n as usize % 9], asked: (n / 2 % 3) as u8, ..Default::default() }
}
/// A name, as a job has it.
fn signed(name: &str) -> [u8; 20] {
    let mut w = [0; 20];
    for (a, b) in w.iter_mut().zip(name.bytes()) { *a = b; }
    w
}
fn every(ids: &[&str], runs: u64, mut look: impl FnMut(&Make, &Spec, &Rig, &Job, &Score, &str)) {
    for m in ALL.iter().filter(|m| ids.contains(&m.id)) {
        for (house, long) in [(0u8, 6.0f32), (1, 6.0), (0, 13.4)] {
            if long > 10.0 && m.id != "proof" { continue; }
            let spec = Spec { long, house, variant: house };
            let rig = m.bones(&spec);
            // (the last of them, where the table comes: whoever has nothing to be done to them there)
            for o in 0..m.options.len() + AT_THE_TABLE.contains(&m.id) as usize {
                for n in 0..runs {
                    let mut j = somebody(o as u8, n);
                    if o == m.options.len() { j.option = 255; }
                    let s = (m.score)(&rig, &spec, &j);
                    look(m, &spec, &rig, &j, &s, &format!("{} {}, house {house}, {n}", m.id, m.options.get(o).map_or("nothing", |c| c.id)));
                }
            }
        }
    }
}

pub fn what_happens_there_is_said_once_and_before_they_have_gone() {
    let mut bad = vec![];
    every(&ALL_OF_THEM, 12, |m, _, _, _, s, name| {
        let mut say = |t: f32, what: String| if bad.len() < 40 { bad.push(format!("{name}: at {t:.2} {what}")) };
        let (mut served, mut left, mut gone) = (0, 0, vec![]);
        for c in &s.cues {
            let What::Deed(d) = c.what else { continue };
            if c.t > s.long + 0.001 { say(c.t, format!("{d:?} comes after the end")); }
            match d {
                Deed::Serve(_) => { served += 1; if left > 0 && m.id != "pickup" { say(c.t, "it is served when they have gone".into()); } }
                Deed::Pass(_) | Deed::Frame(_) => left += 1,
                Deed::Out(k, _) | Deed::Fit(k) => { if gone.contains(&k) { say(c.t, format!("the {k}. goes out twice")); } gone.push(k); }
                _ => {}
            }
        }
        if served > 1 { say(s.long, format!("it is served {served} times")); }
        if AT_THE_TABLE.contains(&m.id) && left != 1 { say(s.long, format!("a table leaves {left} times")); }
    });
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Whatever is taken off the cloth lies there again when the table goes, as it lay when it came, or has gone out another way; and she is in the cup.
pub fn what_comes_on_the_table_goes_off_it_again() {
    let mut bad = vec![];
    every(&AT_THE_TABLE, 6, |m, spec, rig, j, s, name| {
        let goes = s.cues.iter().find(|c| matches!(c.what, What::Deed(Deed::Pass(_) | Deed::Frame(_)))).map_or(s.long, |c| c.t);
        let fig = crate::body::Figure { has: j.has, ..crate::body::Figure::new(j.tall) };
        let table = rig.bone("cradle") as usize;
        let at = |t: f32| { let (_, f, who) = moment(m, spec, rig, Some(s), &fig, t); let x = f.bones[table].inverse(); (f.things.iter().map(|q| x * *q).collect::<Vec<_>>(), s.held(rig, &rig.still(), &f, &who, t).first().and_then(|h| h.apart).map(|h| x * h)) };
        let ((a, she), (z, too)) = (at(COMES + 0.02), at(goes));
        let out: Vec<u8> = s.cues.iter().filter_map(|c| match c.what { What::Deed(Deed::Out(k, _)) => Some(k), _ => None }).collect();
        for (i, (a, z)) in a.iter().zip(&z).enumerate() {
            let far = a.translation.distance(z.translation);
            if far > 0.03 && !out.contains(&(i as u8)) && bad.len() < 40 { bad.push(format!("{name}: the {i}. lies {far:.2} m from where it lay")); }
        }
        if let (Some(a), Some(z)) = (she, too) { let far = a.translation.distance(z.translation); if far > 0.03 && bad.len() < 40 { bad.push(format!("{name}: she is {far:.2} m from the cup")); } }
    });
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Which beat one stands there for: the twenty-seventh after the table stands; where it takes less than that, the one on which it falls.
fn waited_for(m: &Make, option: u8) -> f32 {
    match (m.id, m.options.get(option as usize).map_or("", |o| o.id)) { ("graver", "once") => 16.0, ("graver", "number") => 8.0, ("graver", "blank") => 4.0, _ => 27.0 }
}
/// And on that beat something happens in every one of them that one hears, or feels.
pub fn the_moment_is_on_the_twenty_seventh_beat() {
    let mut bad = vec![];
    every(&AT_THE_TABLE, 9, |m, _, _, j, s, name| {
        if j.option == 255 || j.has == 0 { return; }
        let t = COMES + beats(waited_for(m, j.option));
        let near = s.cues.iter().filter(|c| matches!(c.what, What::Deed(_) | What::Jolt(_) | What::Dread(_) | What::Sound(..))).map(|c| (c.t - t).abs()).fold(9.0, f32::min);
        if near > 0.09 { bad.push(format!("{name}: the nearest is {near:.2} s off")); }
    });
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Whatever a score says that somebody says there is a line for; and there is none that nobody ever says.
pub fn whoever_is_asked_there_has_something_to_say() {
    let mut asked: BTreeSet<(&str, String, &str)> = BTreeSet::new();
    let hears = |asked: &mut BTreeSet<(&'static str, String, &'static str)>, m: &Make, s: &Score| for c in &s.cues { if let What::Say(who, about) = c.what { asked.insert((m.id, format!("{who:?}"), about)); } };
    every(&ALL_OF_THEM, 72, |m, _, _, _, s, _| hears(&mut asked, m, s));
    // (and if nobody has said what it is that is made: then it is not always the same either)
    every(&AT_THE_TABLE, 40, |m, spec, rig, j, _, _| hears(&mut asked, m, &(m.score)(rig, spec, &Job { kind: 0, place: 0, ..*j })));
    // (the four that go home have one book between them)
    let book = |id: &'static str| if AT_HOME.contains(&id) { AT_HOME[0] } else { id };
    let asked: BTreeSet<(&str, String, &str)> = asked.into_iter().map(|a| (book(a.0), a.1, a.2)).collect();
    let mut bad = vec![];
    for m in ALL.iter().filter(|m| ALL_OF_THEM.contains(&m.id) && book(m.id) == m.id) {
        // (what all of those that run on a head say stands with them)
        let shared: BTreeSet<(String, &str)> = if m.sort == Sort::Head { lines("frame").iter().map(|l| (format!("{:?}", l.who), l.about)).collect() } else { BTreeSet::new() };
        let there: BTreeSet<(&str, String, &str)> = lines(m.id).iter().map(|l| (m.id, format!("{:?}", l.who), l.about)).collect();
        bad.extend(asked.iter().filter(|a| a.0 == m.id && !there.contains(a) && (m.sort != Sort::Head || !lines("frame").is_empty()) && !shared.contains(&(a.1.clone(), a.2))).map(|a| format!("{}: {} has nothing to say about {:?}", a.0, a.1, a.2)));
        bad.extend(there.iter().filter(|a| !asked.contains(a)).map(|a| format!("{}: nobody ever says what {} has to say about {:?}", a.0, a.1, a.2)));
        assert!(lines(m.id).len() >= 100, "{} has only {} lines", m.id, lines(m.id).len());
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The Customer has all the time in the world: a foot of it that is down stays where it is until it is lifted.
pub fn whoever_walks_there_does_not_slide() {
    let mut bad = vec![];
    every(&["proof", "parlour"], 2, |m, spec, rig, j, s, name| {
        // (on the stair it steps off the top, where there is nothing)
        if m.option("stair") == Some(j.option) { return; }
        let feet = [rig.bone("cust.foot.l") as usize, rig.bone("cust.foot.r") as usize];
        let mut was: Option<[Vec3; 2]> = None;
        let dt = 1.0 / 20.0;
        let mut worst = (0.0f32, 0.0f32);
        for i in 0..(s.long / dt) as usize {
            let t = i as f32 * dt;
            let mut p = rig.still();
            let now = Now { clock: t, run: t, rate: 1.0, t: Some(t), seed: 1, ..Default::default() };
            (m.habit)(rig, spec, &mut p, &now);
            s.pose(&mut p, t);
            let f = rig.solve(&p, &[]);
            let at = feet.map(|b| Vec3::from(f.bones[b].translation));
            if let Some(w) = was {
                // (whichever of the two is lower, or did not rise, carries it)
                let slid = (0..2).map(|k| (at[k] - w[k]).with_y(0.0).length() + (at[k].y - w[k].y).abs()).fold(9.0, f32::min);
                if slid > worst.0 { worst = (slid, t); }
            }
            was = Some(at);
        }
        // (going down on its knees, or slipping with one foot, the other one is still)
        if worst.0 > 0.035 && bad.len() < 30 { bad.push(format!("{name}: at {:.2} both its feet move, {:.0} mm in a twentieth of a second", worst.1, worst.0 * 1000.0)); }
    });
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// What rides on a hand, or on anything else, is worked out after it: whatever it rides on has been made before it. (Otherwise it lies on the ground in the middle of everything for as long.)
pub fn whatever_rides_on_something_was_made_after_it() {
    let mut bad = BTreeSet::new();
    every(&ALL_OF_THEM, 3, |m, spec, rig, j, s, _| {
        // (an arm is worked out as a whole when it is the turn of its foot)
        let turn = |b: Id| rig.arms.iter().find(|a| [a.upper, a.fore, a.wrist, a.tool].contains(&b) || a.fingers.iter().any(|f| f.0 == b)).map_or(b, |a| a.foot);
        for i in 0..(s.long / 0.4) as usize {
            let mut p = rig.still();
            (m.habit)(rig, spec, &mut p, &Now { clock: i as f32 * 0.4, run: i as f32 * 0.4, rate: 1.0, t: Some(i as f32 * 0.4), ..Default::default() });
            s.pose(&mut p, i as f32 * 0.4);
            for (b, r) in &p.rides {
                for at in [r.from.0, r.to.0] {
                    let Spot::On(on, _) = at else { continue };
                    if turn(on) >= *b { bad.insert(format!("{} {}: {} rides on {}, which was made after it", m.id, m.options[j.option as usize].id, rig.bones[*b as usize].name, rig.bones[on as usize].name)); }
                }
            }
        }
    });
    assert!(bad.is_empty(), "{}", bad.into_iter().take(60).collect::<Vec<_>>().join("\n"));
}

/// Four who are given the same differ: in what they are answered, in how long it takes, or in the order of it.
pub fn no_two_are_treated_alike() {
    let mut bad = vec![];
    for m in ALL.iter().filter(|m| ALL_OF_THEM.contains(&m.id)) {
        let spec = Spec { long: if m.id == "proof" { 13.4 } else { 6.0 }, ..Default::default() };
        let rig = m.bones(&spec);
        // (the first seven of those that run on a head are the same for all of them, and stand with those)
        for o in if m.sort == Sort::Head { 7 } else { 0 }..m.options.len() {
            // (what is heard and what happens, and when, to a twentieth of a second)
            let of = |seed: u64| -> Vec<(i32, String)> {
                let mind = Mind { there: true, on: true, class: 1, ..Default::default() };
                let j = Job { option: o as u8, seed, has: WHOLE, tall: 1.65, awake: true, fight: 0.4, mind, ..Default::default() };
                (m.score)(&rig, &spec, &j).cues.iter().map(|c| ((c.t * 20.0) as i32, match c.what { What::Sound(n, ..) => n.to_string(), w => format!("{w:?}") })).collect()
            };
            let v: Vec<_> = (0..4).map(of).collect();
            for a in 0..4 { for b in 0..a {
                let same = v[a].iter().filter(|q| v[b].contains(q)).count() as f32 / v[a].len().max(1) as f32;
                if same > 0.93 { bad.push(format!("{} {}: {a} and {b} are the same to {:.0} in a hundred", m.id, m.options[o].id, same * 100.0)); }
            } }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
pub const EACH: &[(&str, fn())] = &[("what_happens_there_is_said_once_and_before_they_have_gone", what_happens_there_is_said_once_and_before_they_have_gone), ("what_comes_on_the_table_goes_off_it_again", what_comes_on_the_table_goes_off_it_again), ("the_moment_is_on_the_twenty_seventh_beat", the_moment_is_on_the_twenty_seventh_beat), ("whoever_is_asked_there_has_something_to_say", whoever_is_asked_there_has_something_to_say), ("whoever_walks_there_does_not_slide", whoever_walks_there_does_not_slide), ("whatever_rides_on_something_was_made_after_it", whatever_rides_on_something_was_made_after_it), ("no_two_are_treated_alike", no_two_are_treated_alike)];
