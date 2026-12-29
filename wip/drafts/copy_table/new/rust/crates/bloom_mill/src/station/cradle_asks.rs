//! What is asked of whoever is at the table for two ([`super::cradle`]), and what they do while nothing is.
//!
//! At one machine on each road something is wanted that only she can do: shake hands, fold them, look at the light. It is asked for, politely. It is said; four beats of silence; it is said
//! again; three times at the most. Most do it the first time. For one in ten it is done with a clamp, and that costs a grade, and what comes of it sulks for good. If whoever has signed for
//! her wants to ask her themselves, they stand there and do, and she does it at once. In the black house nobody says anything: a card stands up with the words on it.
//!
//! And in between she looks: at what she was, at her hands, at whoever is coming up behind her. How, goes by how she takes things ([`Temper`]).

use super::cradle::{beats, Table};
use super::*;
use crate::body::{FINGERS, J};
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
