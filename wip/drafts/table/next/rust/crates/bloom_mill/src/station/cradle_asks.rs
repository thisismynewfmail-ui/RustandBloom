//! What is asked of whoever is at the table for two ([`super::cradle`]), and what they do while nothing is.
//!
//! At one machine on each road something is wanted that only she can do: shake hands, fold them, look at the light. It is asked for, politely. It is said; four beats of silence; it is said
//! again; three times at the most. Most do it the first time. For one in ten it is done with a clamp, and that costs a grade, and what comes of it sulks for good. If whoever has signed for
//! her wants to ask her themselves, they stand there and do, and she does it at once. In the black house nobody says anything: a card stands up with the words on it.
//!
//! And in between she looks: at what she was, at her hands, at whoever is coming up behind her. How, goes by how she takes things ([`Temper`]).
//!
//! And something goes wrong, as it does wherever anything is done by hand ([`goes_wrong`]): the light gutters, a hand comes out from under its strap and feels for the head that used to be there, the cup nods.
//! None of it stops anything. What else may go wrong at a machine, with its own tools, is its own business.

use super::cradle::{beats, Table};
use super::*;
use crate::body::{Part, FINGERS, J};
use crate::rig::Spot;
use crate::score::{Deed, Ease, Limb, Voice, What};

/// How it went.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asked {
    /// the second in which she begins to do it, or in which it begins to be done
    pub t: f32,
    /// how often it was said by then
    pub times: u8,
    /// a clamp does it
    pub helped: bool,
    /// there was nobody who could have done it: she is asleep, or not there
    pub nobody: bool,
}

/// Of a hundred who take it like that, so many have to be helped.
pub fn balks(t: Temper) -> f32 {
    match t { Temper::Pleads => 0.02, Temper::Bargains => 0.03, Temper::Talks => 0.02, Temper::Warns => 0.05, Temper::Proud => 0.15, Temper::Fights => 0.60, Temper::Numb => 0.0, _ => 0.06 }
}

/// She is asked for something: from beat `from` of the job on (its first is `t0`), and by beat `by` it is being done, by her or for her. `about`: what is said, whoever says it: the first time,
/// and with `again` and `once more` the other two (there have to be lines for all three). `sound`: whoever says it is one who says it aloud.
#[allow(clippy::too_many_arguments)]
pub fn asks(s: &mut Score, rig: &Rig, q: &Table, j: &Job, house: u8, temper: Temper, t0: f32, from: f32, by: f32, about: [&'static str; 3]) -> Asked {
    let b = |n: f32| t0 + beats(n);
    let card = rig.has("cradle.card");
    let shows = |s: &mut Score, n: f32, up: bool| if let Some(c) = card { s.go(c, crate::score::Dof::RX, b(n), 0.25, if up { 88.0 } else { 0.0 }, Ease::Snap); s.sound(b(n), "arm.mill.leaf", Spot::On(c, Vec3::ZERO), 0.4, 1.0); };
    if !q.she || !j.awake {
        // (it is said all the same: to an empty cup, to a cloth)
        if house == 0 { s.say(b(from), Voice::Head, about[0]); } else { shows(s, from, true); shows(s, by, false); }
        return Asked { t: b((from + 3.0).min(by)), times: 1, helped: false, nobody: true };
    }
    let says = |s: &mut Score, i: usize, n: f32| if house == 0 { s.say(b(n), Voice::Head, about[i]) } else { shows(s, n, true); if i > 0 { s.sound(b(n) + 0.3, "arm.mill.tap3", q.on([-0.17, 0.80, 0.0]), 0.35, 1.1); } };
    s.deed(b(from) + 0.05, Deed::Ask);
    // ---- by whoever has signed for her
    if j.asked == 1 {
        let there = Spot::At(j.at + Vec3::Y * 1.5);
        s.say(b(from - 3.0).max(0.1), Voice::Head, "here for you");
        s.sees(0, b(from - 2.4), Some(there));
        s.say(b(from), Voice::Owner, "asks her");
        if house == 1 { shows(s, by, false); }
        let t = b(from) + s.dice.range(1.0, 1.8);
        s.say(t, Voice::Victim, "for you");
        return Asked { t, times: 1, helped: false, nobody: false };
    }
    if j.asked == 2 && house == 0 { s.say(b(from - 3.0).max(0.1), Voice::Head, "did not come"); }
    // ---- by the house. (Where nobody asks aloud nearly twice as many have to be helped)
    let late = if j.asked == 2 { 0.25 } else { 0.0 };
    let helped = s.dice.chance((balks(temper) * if house == 1 { 1.9 } else { 1.0 }).min(0.92));
    let gap = ((by - from) / 3.0).clamp(2.0, 4.0);
    let n = if helped { 3 } else { match temper {
        // (whoever has given up has done it before the second word; the proud wait until somebody says please a second time)
        Temper::Numb => 0,
        Temper::Proud => 1 + s.dice.chance(0.5) as usize,
        _ => s.dice.weighted(&[0.78 - late, 0.15 + late * 0.6, 0.07 + late * 0.4]),
    } };
    for i in 0..=n.min(2) { says(s, i, from + gap * i as f32); }
    let t = if helped { b(by) } else { (b(from + gap * n as f32) + if temper == Temper::Numb { 0.25 } else { s.dice.range(1.0, 2.0) }).min(b(by)) };
    if house == 1 { shows(s, (t - t0) / cradle::BEAT + 0.6, false); }
    if helped {
        s.say(b(by - 0.8), Voice::Victim, "will not");
        if house == 0 { s.say(b(by) + 0.2, Voice::Head, "helped"); }
        // (a grade, and some of her will)
        s.deed(b(by) + 1.0, Deed::Wrong(2));
        s.cue(b(by) + 0.6, What::Dread(0.4));
    } else {
        s.say(t + if temper == Temper::Talks { 1.6 } else { 0.35 }, Voice::Victim, "does it");
    }
    Asked { t, times: n.min(2) as u8 + 1, helped, nobody: false }
}

/// How she bides her time, from `a` to `b`: what she looks at, one thing after another, and what the hands over there do meanwhile, as far as they are free (`hands`) and still hear her.
/// `work`: what is being done; `there`: whoever is doing it. (Nothing of it is written if there is nobody, or if she sleeps.)
#[allow(clippy::too_many_arguments)]
pub fn bides(s: &mut Score, q: &Table, j: &Job, temper: Temper, a: f32, b: f32, work: Spot, there: Spot, hands: [bool; 2]) {
    if !q.she || !j.awake || b <= a { return; }
    let hall = Spot::At(q.at + Vec3::new(s.dice.range(-1.5, 1.5), 1.6, -3.4));
    let behind = Spot::At(q.at + Vec3::new(3.4, 0.6, -1.6));
    let mut t = a;
    while t < b - 0.4 {
        let own = Spot::On(q.root, q.sits.wrists[s.dice.below(2)]);
        // (at the work, at whoever does it, at what she was, at the hands, at the hall, back along the road)
        let w: [f32; 6] = match temper {
            Temper::Pleads => [2.0, 4.0, 1.5, 1.0, 2.5, 0.3],
            Temper::Bargains => [2.5, 3.5, 1.0, 1.0, 2.0, 0.5],
            Temper::Fights => [4.0, 3.0, 0.8, 2.0, 0.8, 0.5],
            Temper::Talks => [0.6, 2.0, 0.4, 0.6, 4.0, 2.0],
            Temper::Warns => [1.5, 0.8, 1.0, 0.6, 1.0, 5.0],
            Temper::Proud => [0.8, 1.0, 1.5, 0.4, 4.0, 0.4],
            Temper::Numb => [1.0, 0.2, 4.0, 5.0, 0.2, 0.2],
            _ => [2.0, 1.5, 2.0, 1.5, 1.0, 0.8],
        };
        let at = [work, there, q.over_there(), own, hall, behind][s.dice.weighted(&w)];
        s.sees(0, t, Some(at));
        let long = match temper { Temper::Numb => s.dice.range(4.0, 8.0), Temper::Talks | Temper::Fights => s.dice.range(0.8, 2.4), _ => s.dice.range(1.4, 4.2) };
        // ---- and what the hands do
        let side = s.dice.below(2);
        if hands[side] && q.arms[side] && t + 1.4 < b {
            let l = Limb::On(0, side);
            match temper {
                Temper::Fights => {
                    // it pulls at the strap, twice, and the strap holds
                    for i in 0..s.dice.int(1, 3) {
                        let u = t + 0.2 + 0.45 * i as f32;
                        let far = s.dice.range(0.012, 0.030);
                        s.pin(0, [J::WristL, J::WristR][side], u, 0.10, q.wrist(side).off([far, far * 0.8, 0.0]), 1.0, Ease::Out);
                        s.pin(0, [J::WristL, J::WristR][side], u + 0.12, 0.22, q.wrist(side), 1.0, Ease::Soft);
                        s.sound(u + 0.06, "arm.mill.strap", Spot::On(q.straps[side], Vec3::ZERO), 0.25, 0.9);
                    }
                    s.bends(l, FINGERS, t + 0.15, 0.2, Some(80.0), Ease::Snap);
                    s.bends(l, FINGERS, t + 1.4, 0.5, Some(20.0), Ease::Soft);
                }
                Temper::Pleads => { s.palm(0, side, t + 0.2, 0.7, Some(Vec3::new(0.0, -0.25, if side == 0 { -1.0 } else { 1.0 }))); s.bends(l, FINGERS, t + 0.3, 0.6, Some(30.0), Ease::Soft); s.palm(0, side, t + 0.2 + long, 0.6, Some(Vec3::NEG_Y)); s.bends(l, FINGERS, t + 0.2 + long, 0.5, Some(9.0), Ease::Soft); }
                Temper::Bargains => for i in 0..3 { s.bends(l, FINGERS, t + 0.2 + 0.4 * i as f32, 0.12, Some(26.0), Ease::Snap); s.bends(l, FINGERS, t + 0.36 + 0.4 * i as f32, 0.16, Some(8.0), Ease::Soft); },
                Temper::Talks => { let v = s.dice.range(14.0, 40.0); s.bends(l, FINGERS, t + 0.2, 0.3, Some(v), Ease::Soft); s.bends(l, FINGERS, t + 0.9, 0.4, Some(9.0), Ease::Soft); }
                Temper::Numb | Temper::Proud => {}
                _ => { let v = s.dice.range(20.0, 55.0); s.bends(l, FINGERS, t + 0.3, 0.5, Some(v), Ease::Soft); s.bends(l, FINGERS, t + 1.1, 0.6, Some(9.0), Ease::Soft); }
            }
        }
        t += long;
    }
}

// ------------------------------------------------------------------------------------------------ what goes wrong

/// A time in which something may go wrong at the table without getting in anybody's way: from when to when, and what is free for so long.
#[derive(Clone, Copy, Debug)]
pub struct Gap {
    pub a: f32,
    pub b: f32,
    /// which of their hands, left and right, lie on the cloth, and nobody wants anything of them
    pub hands: [bool; 2],
    /// the arm that is still on them and that the machine has hold of, and where its wrist is (as the table is measured): the other hand may come after it
    pub held: Option<(usize, Vec3)>,
    /// how far they lean over for all of that time, in degrees; and whether they may sit otherwise for a moment
    pub leans: f32,
    pub trunk: bool,
    /// nobody has anything to do with her head
    pub cup: bool,
    /// the lamp by which the work is done, where that is neither the table's own nor a [`cradle::lamp`]
    pub lamp: Option<usize>,
}
impl Gap {
    /// Nobody wants anything of anybody from `a` to `b`.
    pub fn new(a: f32, b: f32) -> Gap {
        Gap { a, b, hands: [true; 2], held: None, leans: 0.0, trunk: true, cup: true, lamp: None }
    }
    /// The same, with the machine at that arm of theirs: its wrist is held there, and they lean over so far for it.
    pub fn at_the_arm(a: f32, b: f32, side: usize, wrist: Vec3, leans: f32) -> Gap {
        Gap { hands: [side != 0, side != 1], held: Some((side, wrist)), leans, trunk: false, ..Gap::new(a, b) }
    }
}
/// What can go wrong at any table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mishap {
    /// the light goes down to a thread, and comes again
    Gutters,
    /// a hand of theirs comes out from under its strap, goes up to where she used to be, and finds nobody there
    Feels,
    /// one hand holds on to the other arm, as one holds on to somebody who is being taken away
    HoldsOn,
    /// the lock of the cup slips, and her head nods; and it is wound up again, a tooth at a time
    Nods,
    /// their heels drum on the rest
    Drums,
    /// a lead arcs at the collar, and everything over there shuts at once
    Arcs,
    /// she has not thought of it for a moment, and it goes over forwards; and then she thinks of it
    Lolls,
}
impl Mishap {
    /// How long it takes, in seconds.
    pub fn long(self) -> f32 {
        match self { Mishap::Gutters => 1.9, Mishap::Feels => 5.4, Mishap::HoldsOn => 4.6, Mishap::Nods => 3.2, Mishap::Drums => 2.3, Mishap::Arcs => 1.7, Mishap::Lolls => 4.0 }
    }
}
/// What went wrong, from when to when, and with which hand (0 theirs left, 1 theirs right, 2 none).
pub type Wrong = (Mishap, f32, f32, usize);
/// She bides her time ([`bides`]), except while something goes wrong that has to do with her hands, or that she looks at.
#[allow(clippy::too_many_arguments)]
pub fn bides_between(s: &mut Score, q: &Table, j: &Job, temper: Temper, a: f32, b: f32, work: Spot, there: Spot, hands: [bool; 2], wrong: &[Wrong]) {
    let mut v: Vec<&Wrong> = wrong.iter().filter(|w| w.3 < 2 || w.0 == Mishap::Lolls).collect();
    v.sort_by(|x, y| x.1.total_cmp(&y.1));
    let mut t = a;
    for w in v { bides(s, q, j, temper, t, w.1 - 0.4, work, there, hands); t = t.max(w.2 + 0.2); }
    bides(s, q, j, temper, t, b, work, there, hands);
}
/// One of these, or two (`most`: how many at the most), as the dice have it and as she takes things, each in a gap in which there is room for it.
pub fn goes_wrong(s: &mut Score, rig: &Rig, q: &Table, j: &Job, temper: Temper, gaps: &[Gap], most: usize) -> Vec<Wrong> {
    use Mishap::*;
    let she = q.she && j.awake;
    const ALL: [Mishap; 7] = [Gutters, Feels, HoldsOn, Nods, Drums, Arcs, Lolls];
    let mut w: [f32; 7] = match temper {
        Temper::Fights => [1.0, 0.6, 4.0, 0.8, 4.0, 1.2, 0.3],
        Temper::Pleads => [1.0, 3.0, 3.0, 1.0, 0.8, 0.8, 0.8],
        Temper::Bargains => [1.0, 2.0, 2.5, 1.0, 1.0, 1.0, 0.8],
        Temper::Proud => [1.2, 2.5, 0.6, 2.5, 0.3, 1.0, 0.5],
        Temper::Numb => [1.2, 1.0, 0.2, 2.5, 0.0, 1.2, 4.0],
        Temper::Talks => [1.0, 1.5, 0.8, 1.2, 1.5, 1.0, 3.0],
        Temper::Warns => [1.0, 1.0, 1.5, 1.0, 2.5, 1.5, 1.0],
        _ => [1.0; 7],
    };
    // (whoever is not awake, or not there, does nothing by themselves)
    if !she { for i in [1, 2, 4, 6] { w[i] = 0.0; } }
    if !q.she { w[3] = 0.0; }
    if !q.trunk { for i in [1, 2, 4, 5, 6] { w[i] = 0.0; } }
    if j.has & (Part::LegL.bit() | Part::LegR.bit()) == 0 { w[4] = 0.0; }
    let n = 1 + s.dice.below(most.max(1));
    let mut out: Vec<Wrong> = vec![];
    for _ in 0..24 {
        if out.len() >= n || w.iter().all(|x| *x <= 0.0) { break; }
        let i = s.dice.weighted(&w);
        let (m, long) = (ALL[i], ALL[i].long());
        // ---- where there is room for it; and with which hand
        let mut fits: Vec<(Gap, usize)> = vec![];
        for g in gaps.iter().filter(|g| g.b - g.a >= long + 0.1) {
            match m {
                Gutters => if g.lamp.is_some() || q.alight(rig).is_some() { fits.push((*g, 2)); },
                Feels => for side in 0..2 { if g.hands[side] && q.arms[side] { fits.push((*g, side)); } },
                HoldsOn => if let Some((held, wrist)) = g.held { let side = 1 - held; if g.hands[side] && q.arms[side] && q.within(side, wrist, g.leans).is_some() { fits.push((*g, side)); } },
                Nods => if g.cup { fits.push((*g, 2)); },
                Drums => fits.push((*g, 2)),
                // (there has to be a lead to arc: not while she is whole)
                Arcs => if g.cup || g.trunk { fits.push((*g, 2)); },
                Lolls => if g.trunk { fits.push((*g, 2)); },
            }
        }
        if fits.is_empty() { w[i] = 0.0; continue; }
        let (g, side) = fits[s.dice.below(fits.len())];
        let t = s.dice.range(g.a, g.b - long);
        if out.iter().any(|o| t < o.2 + 0.5 && t + long > o.1 - 0.5) { continue; }
        w[i] = 0.0;
        match m {
            Gutters => q.gutters(s, rig, t, g.lamp),
            Feels => q.feels(s, side, t),
            HoldsOn => q.holds_on(s, side, t, g.held.expect("it is held").1, g.leans),
            Nods => q.nods(s, rig, t),
            Drums => q.drums(s, t, j.has),
            Arcs => q.arcs(s, t, g),
            Lolls => q.lolls(s, t, g.leans),
        }
        out.push((m, t, t + long, side));
    }
    out
}
