//! What anybody does who is held, whoever they are: a hand towards the next one, a look over the shoulder, a breath that is not let out before a gate. Each of these is told anew every
//! time ([`Own`]), as what only this one does is (`habit`), and so it is done with the works of whoever does it: a labour robot braces itself late and with everything it
//! weighs, and a nandroid all at once and a little too far.
//!
//! The first of them are chosen like any other thing they could do about it (`held::Effort`). The rest is done when it is wanted of them, by a machine or by somebody of the staff, or because it is
//! what they are said to be doing in the books ([`Ask`], [`asked`]).

use super::clip::{A, P};
use super::own::{Look, Own, Told, L, R};
use bloom_mill::body::Ask;

fn hand_of(o: &Own) -> usize {
    if o.way < 0.0 { L } else { R }
}

/// A hand towards whoever hangs before them, or comes after: as far as the cuff goes, and then a little further; and it closes on nothing.
pub(super) fn reach(o: &mut Own) {
    let (s, i) = (o.way, hand_of(o));
    let after = o.chance(0.4);
    let far = o.about(1.0);
    o.looks(if after { Look::After } else { Look::Before });
    if after { o.back([-3.0, s * 20.0 * far, -s * 6.0], 0.55).face([0.0, s * 34.0, s * 6.0], 0.5) } else { o.back([9.0, -s * 19.0 * far, s * 5.0], 0.55).face([2.0, 0.0, -s * 8.0], 0.5) };
    o.shoulder(i, 7.0, if after { -10.0 } else { 14.0 }, 0.5).fist(i, 0.12, 0.35).wrist(i, [if after { 34.0 } else { -30.0 }, 8.0, 24.0], 0.5);
    o.arm(i, if after { [34.0, -18.0, 0.0, -14.0] } else { [4.0, 62.0, 0.0, -30.0] }, 0.6).brow(L, 0.4, 0.3).brow(R, 0.4, 0.3).wait(0.7);
    // and once more, from the shoulder
    o.fist(i, 0.0, 0.15).pulls(i, 0.55, 0.3).shoulder(i, 11.0, if after { -15.0 } else { 19.0 }, 0.3).throws(if after { -0.8 } else { 0.8 }, 0.0, 0.4).wait(0.6);
    o.fist(i, 0.85, 0.5).pulls(i, 0.0, 0.4).throws(0.0, 0.0, 0.4).wait(0.45);
    o.nods(16.0, 0.6).looks(Look::Hand(i)).eases(0.8).wait(0.5);
}

/// Tries to see what is behind them: as far round as a neck goes, and the shoulder after it. And then on the other side.
pub(super) fn behind(o: &mut Own) {
    let s = o.way;
    let sides = if o.chance(0.45) { 2 } else { 1 };
    for n in 0..sides {
        let (s, i) = if n == 0 { (s, hand_of(o)) } else { (-s, 1 - hand_of(o)) };
        o.looks(Look::To(s * 128.0, -4.0)).back([-4.0, s * 21.0, 0.0], 0.5).hips([0.0, s * 8.0, 0.0], 0.6).face([-3.0, s * 26.0, -s * 5.0], 0.4).shoulder(1 - i, 9.0, 12.0, 0.5).shoulder(i, 0.0, -9.0, 0.5).lids(1.18, 0.2).round(s * 6.0, 0.7);
        o.wait(0.8);
        // (a little further still)
        o.face([-5.0, s * 34.0, -s * 9.0], 0.25).shoulder(1 - i, 13.0, 16.0, 0.25).pulls(1 - i, 0.4, 0.25).wait(0.55).pulls(1 - i, 0.0, 0.3);
    }
    o.eases(0.5).looks(Look::Own).lids(1.0, 0.2).wait(0.35);
}

/// They do not breathe until it is over; and then they do.
pub(super) fn hush(o: &mut Own) {
    o.breath(0.0, 0.15).shrugs(8.0, 0.35).back([-6.0, 0.0, 0.0], 0.4).face([-4.0, 0.0, 0.0], 0.3).lids(1.16, 0.15).fists(0.6, 0.4);
    let long = o.dice.range(1.5, 2.6);
    o.wait(long);
    o.breath(2.4, 0.1).shrugs(-3.0, 0.5).back([8.0, 0.0, 0.0], 0.6).face([11.0, 0.0, 0.0], 0.6).lids(0.55, 0.3).fists(0.1, 0.5).opens(0.35, 0.4, 0.2).wait(0.8);
    o.opens(0.0, 0.3, 0.3).lids(1.0, 0.4).breath(1.0, 0.6).eases(0.7).wait(0.4);
}

/// It goes out of them all at once, and they hang there like a coat; and then they come to with a start.
pub(super) fn slack(o: &mut Own) {
    let s = o.way;
    o.face([31.0, s * 9.0, s * 13.0], 0.5).back([15.0, s * 5.0, s * 6.0], 0.6).shrugs(-8.0, 0.5).fists(0.08, 0.3).wrists([-24.0, 0.0, 0.0], 0.5).toes(L, 14.0, 0.5).toes(R, 14.0, 0.5).lids(0.35, 0.5).breath(0.5, 0.5);
    let long = o.dice.range(1.1, 2.6);
    o.wait(long);
    o.face([-9.0, 0.0, 0.0], 0.16).back([-7.0, 0.0, 0.0], 0.2).shrugs(8.0, 0.16).fists(0.85, 0.12).wrists([12.0, 0.0, 0.0], 0.16).lids(1.2, 0.08).breath(2.0, 0.1).wait(0.55);
    o.eases(0.6).fists(0.3, 0.5).lids(1.0, 0.4).breath(1.0, 0.8).wait(0.4);
}

/// There was something. One ear to it, and then the other.
pub(super) fn hark(o: &mut Own) {
    let s = o.way;
    let yaw = o.dice.range(14.0, 34.0);
    o.breath(0.2, 0.2).face([-2.0, s * yaw, s * 17.0], 0.35).back([-2.0, s * 7.0, s * 3.0], 0.5).lids(0.78, 0.25).brow(if s > 0.0 { R } else { L }, 0.7, 0.2).fists(0.2, 0.4).wait(1.0);
    if o.chance(0.6) { o.face([1.0, -s * yaw * 0.7, -s * 15.0], 0.4).back([0.0, -s * 5.0, -s * 3.0], 0.5).wait(0.85); }
    o.lids(1.1, 0.15).face([-4.0, s * yaw * 0.4, 0.0], 0.25).breath(1.0, 0.5).wait(0.45);
    o.eases(0.5).lids(1.0, 0.3);
}

/// Everything they have got hold of they hold on to, and shut their eyes.
pub(super) fn brace(o: &mut Own) {
    let down = o.chance(0.5);
    o.fists(1.0, 0.12).shrugs(11.0, 0.22).back([if down { 9.0 } else { -8.0 }, 0.0, 0.0], 0.3).face([if down { 19.0 } else { -12.0 }, 0.0, 0.0], 0.25).legs([0.0, 13.0, 0.0, 22.0], 0.3).toes(L, -16.0, 0.3).toes(R, -16.0, 0.3);
    o.pulls(L, 0.45, 0.2).pulls(R, 0.45, 0.2).lids(0.1, 0.12).brows(-0.6, 0.2).breath(0.1, 0.2);
    let long = o.dice.range(1.1, 1.9);
    o.wait(long);
    o.eases(0.7).fists(0.2, 0.6).lids(1.0, 0.3).brows(0.0, 0.4).breath(1.8, 0.3).wait(0.5).breath(1.0, 0.5);
}

/// Leans out to see what there is past the one before them.
pub(super) fn crane(o: &mut Own) {
    let (s, i) = (o.way, hand_of(o));
    let far = o.about(1.0);
    o.looks(Look::To(s * 7.0, -3.0)).back([8.0, -s * 6.0, s * 16.0 * far], 0.6).hips([0.0, 0.0, -s * 8.0], 0.6).face([-7.0, -s * 4.0, -s * 11.0], 0.5).shoulder(i, -7.0, 4.0, 0.5).shoulder(1 - i, 10.0, 0.0, 0.5);
    o.throws(0.5, s * 1.6, 0.7).pulls(1 - i, 0.35, 0.5).lids(1.1, 0.3).wait(1.0);
    o.face([-10.0, s * 5.0, -s * 6.0], 0.3).toes(L, 12.0, 0.4).toes(R, 12.0, 0.4).wait(0.7);
    if o.chance(0.5) { o.back([6.0, -s * 9.0, s * 19.0 * far], 0.3).wait(0.5); }
    o.eases(0.7).lids(1.0, 0.3).wait(0.3);
}

// ------------------------------------------------------------------------------------------ and what is wanted of them

/// Who tells what has been asked for. (Nothing: what only this one does.)
pub(super) fn asked(a: Ask) -> Option<Told> {
    Some(match a {
        Ask::Plead => plead,
        Ask::Bargain => bargain,
        Ask::Talk => talk,
        Ask::Warn => warn,
        Ask::Names => names,
        Ask::Sing => sing,
        Ask::Count => count,
        Ask::Friend(_) => friend,
        Ask::Word => word,
        Ask::GiveUp => gives_up,
        Ask::Nod => nod,
        Ask::No => no,
        Ask::Raise(_) => raise,
        Ask::Wink(_) => wink,
        Ask::Reach(_) => reach,
        Ask::Behind => behind,
        Ask::Hush => hush,
        Ask::Slack => slack,
        Ask::Hark => hark,
        Ask::Brace | Ask::Pull(_) => brace,
        Ask::Crane => crane,
        Ask::Own => return None,
    })
}
/// And which side that is about: -1 their left, 1 their right, 0 whichever they like.
pub(super) fn side_of(a: Ask) -> f32 {
    match a { Ask::Pull(n) | Ask::Reach(n) | Ask::Friend(n) | Ask::Raise(n) | Ask::Wink(n) => if n == 0 { -1.0 } else { 1.0 }, _ => 0.0 }
}

/// To whoever is there, with both hands open.
fn plead(o: &mut Own) {
    let s = o.way;
    o.looks(Look::You).back([11.0, 0.0, s * 4.0], 0.5).face([5.0, 0.0, s * 12.0], 0.45).shrugs(6.0, 0.4).fists(0.05, 0.3).wrists([10.0, 0.0, 58.0], 0.45).brows(0.85, 0.25);
    for i in [L, R] { o.puts(i, A::Heart, [2.2, 1.0, 3.4], P::Up, 0.1, 0.5); }
    o.wait(0.4).lips(0.5, 1.3).nod(7.0, 0.32).nod(6.0, 0.32).wait(0.5).throws(0.7, 0.0, 0.4).wait(0.5);
    if o.chance(0.6) { o.lips(0.4, 0.8).tilts(-s * 9.0, 0.5).wait(0.8); }
    o.eases(0.7).brows(0.0, 0.5).fists(0.3, 0.6);
}
/// What one has against what one gets: first on the one hand, and then on the other.
fn bargain(o: &mut Own) {
    let (s, i) = (o.way, hand_of(o));
    o.looks(Look::You).face([0.0, 0.0, s * 7.0], 0.4).back([4.0, 0.0, 0.0], 0.4);
    for (k, i) in [i, 1 - i].into_iter().enumerate() {
        let s = Own::sign(i);
        o.puts(i, A::Front, [3.4, 0.6, 0.6], P::Up, 0.15, 0.4).fist(i, 0.1, 0.2).wrist(i, [8.0, 0.0, 62.0], 0.35).back([4.0, 0.0, s * 7.0], 0.4).tilts(s * 9.0, 0.4).shoulder(i, 6.0, 4.0, 0.35).lips(0.45, 0.7).wait(0.8);
        if k == 0 { o.fist(i, 0.5, 0.3).wrist(i, [0.0; 3], 0.4).shoulder(i, 0.0, 0.0, 0.4); }
    }
    o.brows(0.6, 0.2).tilts(0.0, 0.3).nod(9.0, 0.45).wait(0.5);
    o.eases(0.6).brows(0.0, 0.4);
}
/// To whoever hangs next to them, as over a fence.
fn talk(o: &mut Own) {
    let (s, i) = (o.way, hand_of(o));
    let to = if o.about.you.is_some() && o.chance(0.4) { Look::You } else if o.chance(0.5) { Look::Before } else { Look::After };
    o.looks(to).face([0.0, 0.0, s * 6.0], 0.4).lips(0.6, 1.5);
    for _ in 0..o.many(2, 3) {
        let (a, b, c) = (o.dice.range(-8.0, 6.0), o.dice.range(-9.0, 9.0), o.dice.range(-7.0, 9.0));
        o.face([a, b, s * c], 0.3).fist(i, 0.15, 0.2).wrist(i, [18.0, 0.0, 30.0], 0.25).wait(0.35).wrist(i, [-6.0, 0.0, 0.0], 0.3).fist(i, 0.4, 0.3).wait(0.3);
    }
    o.lips(0.4, 0.5).nod(8.0, 0.45).eases(0.5);
}
/// Back to whoever comes after: not here, not that one.
fn warn(o: &mut Own) {
    let s = o.way;
    o.looks(Look::After).back([-3.0, s * 20.0, 0.0], 0.35).face([0.0, s * 16.0, 0.0], 0.3).shrugs(7.0, 0.25).lids(1.15, 0.15).brows(-0.3, 0.2).round(s * 9.0, 0.5).wait(0.45).lips(0.75, 0.9);
    o.shake(11.0, 4, 0.13).wait(0.3).fists(0.0, 0.1).wrists([26.0, 0.0, 40.0], 0.2).wait(0.35);
    o.lips(0.6, 0.4).nod(9.0, 0.35).eases(0.5).lids(1.0, 0.3).brows(0.0, 0.3);
}
/// Over the names of whoever hangs before them, and whoever comes after.
fn names(o: &mut Own) {
    let s = o.way;
    for n in 0..o.many(3, 4) {
        let to = [Look::Before, Look::After, Look::You][n % 3];
        o.looks(if to == Look::You && o.about.you.is_none() { Look::To(s * 40.0, 4.0) } else { to }).face([2.0, 0.0, s * 4.0], 0.35).wait(0.35).lips(0.45, 0.4).nod(8.0, 0.5).wait(0.25);
    }
    o.looks(Look::To(0.0, 24.0)).lids(0.5, 0.3).lips(0.25, 0.9).wait(0.9).lids(1.0, 0.3).eases(0.5);
}
/// One swing of the frame is a bar of it.
fn sing(o: &mut Own) {
    let s = o.way;
    o.lids(0.45, 0.4).face([-7.0, 0.0, 0.0], 0.5).fists(0.1, 0.4);
    for n in 0..4 {
        let s = if n % 2 == 0 { s } else { -s };
        o.back([-3.0, 0.0, s * 8.0], 1.0).tilts(-s * 7.0, 1.0).throws(0.0, s * 1.3, 0.6).opens(if n % 2 == 0 { 0.55 } else { 0.32 }, if n < 2 { 0.25 } else { 0.6 }, 0.22).breath(1.6, 0.4).beat(0.80).opens(0.12, 0.3, 0.25).beat(0.365);
    }
    o.opens(0.0, 0.3, 0.3).eases(0.9).lids(1.0, 0.5);
}
/// One after another, with the chin.
fn count(o: &mut Own) {
    let (s, n) = (o.way, o.many(5, 8));
    for i in 0..n {
        o.looks(Look::To(s * (-44.0 + 88.0 * i as f32 / (n - 1).max(1) as f32), -3.0)).beat(0.16).lips(0.25, 0.14).nod(7.5, 0.30);
    }
    o.looks(Look::To(0.0, 26.0)).lips(0.3, 0.5).wait(0.7).eases(0.4);
}
/// To the one beside them, for good.
fn friend(o: &mut Own) {
    let (s, i) = (o.way, hand_of(o));
    let to = if s < 0.0 { Look::Before } else { Look::After };
    o.looks(to).back([2.0, s * 11.0, s * 4.0], 0.7).face([3.0, s * 8.0, s * 12.0], 0.6).round(s * 14.0, 1.0).smiles(0.5, 0.5).fist(i, 0.1, 0.5).wrist(i, [0.0, 10.0, 30.0], 0.6).wait(0.9).lips(0.35, 0.8).nod(6.0, 0.55).wait(0.9);
    o.lids(0.5, 0.4).wait(0.5).lids(1.0, 0.3).eases(0.9);
}
/// Low, so that not everybody hears it: tell so-and-so.
fn word(o: &mut Own) {
    let (s, i) = (o.way, hand_of(o));
    o.looks(Look::After).back([4.0, s * 13.0, s * 6.0], 0.4).face([8.0, s * 6.0, s * 10.0], 0.4).shoulder(i, 9.0, 0.0, 0.4).lips(0.3, 1.1).wait(1.1);
    o.looks(Look::To(-s * 60.0, 0.0)).turns(-s * 8.0, 0.25).wait(0.4).looks(Look::After).nod(9.0, 0.4).nod(7.0, 0.4).eases(0.6);
}
/// That was that.
fn gives_up(o: &mut Own) {
    let s = o.way;
    o.face([24.0, s * 5.0, s * 8.0], 1.6).back([13.0, 0.0, s * 4.0], 1.8).shrugs(-7.0, 1.5).fists(0.12, 1.2).wrists([-16.0, 0.0, 0.0], 1.4).lids(0.4, 1.2).breath(0.5, 1.0).looks(Look::Feet).wait(3.4);
    o.eases(1.6).lids(0.7, 0.8).breath(1.0, 1.0);
}
fn nod(o: &mut Own) {
    o.looks(Look::You).nod(13.0, 0.5).nod(9.0, 0.45).wait(0.2);
}
fn no(o: &mut Own) {
    o.looks(Look::You).face([5.0, 0.0, 0.0], 0.2).shake(16.0, 4, 0.2).wait(0.2).eases(0.4);
}
/// A hand goes up, that one; and it looks as if it had not known that it would.
fn raise(o: &mut Own) {
    let (s, i) = (o.way, hand_of(o));
    o.looks(Look::Hand(i)).puts(i, A::Sh, [0.34, 0.58, 0.30], P::Out, 0.05, 0.8).fist(i, 0.0, 0.4).wrist(i, [20.0, 0.0, 30.0], 0.5).shoulder(i, 13.0, 0.0, 0.6).back([-2.0, 0.0, -s * 6.0], 0.6).tilts(-s * 6.0, 0.5).pulls(i, 0.3, 0.4).wait(1.6);
    o.fist(i, 0.4, 0.3).wait(0.3).eases(0.8);
}
/// One eye shut, as at a keyhole.
fn wink(o: &mut Own) {
    let i = hand_of(o);
    o.face([2.0, 0.0, o.way * 6.0], 0.3).lid(i, 0.0, 0.12).brow(1 - i, 0.5, 0.2).wait(2.2).lid(i, 1.0, 0.2).brow(1 - i, 0.0, 0.3).eases(0.4);
}
