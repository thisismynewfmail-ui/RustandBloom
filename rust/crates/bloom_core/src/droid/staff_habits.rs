//! What two of those who were made for the great works do of their own accord, when nobody wants anything of them (`anim/own.rs`): the Barrow shows somebody the way who has not come yet, and Fetch lies down across a step and listens.
//! (What the other two do stands with the rest of their class: `anim/habit/labour.rs`, `basic.rs`.)

use crate::anim::clip::{A, P};
use crate::anim::own::{Look, Own};

/// Two fingers to the cap; a hand out to one side: this way, please, and mind the joint in the floor. And back, for whoever has not come yet.
pub fn barrow(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.5 } else { 1.0 };
    o.looks(Look::You).puts(h, A::Crown, [0.9, 0.2, 0.8], P::Down, 0.5, 0.4).face([6.0 * k, 0.0, s * 6.0 * k], 0.4).beat(0.7).puts(h, A::Sh, [1.0, -0.30, 0.50], P::Up, 0.0, 0.7).back([6.0, s * 14.0, 0.0], 0.8).looks(Look::To(s * 60.0, -14.0)).beat(1.0);
    for n in 0..2 { o.throws(0.25, 0.0, 0.10).nods(9.0 * k, 0.10).beat(0.14).throws(0.0, 0.0, 0.2).nods(2.0 * k, 0.2).beat(0.36 + 0.1 * n as f32); }
    o.looks(Look::You).tilts(-s * 14.0 * k, 0.4).lamp(1.35, 0.2).wait(1.1).lamp(1.0, 0.3).drops(h, 0.6).eases(0.7);
}
/// Lies down across whatever there is to cross; puts its head on its feet; and only its ears are still up. Then it has heard something, and is not surprised.
pub fn fetch(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    let low = if o.stands() { 3.0 } else { 0.6 };
    o.looks(Look::To(s * 20.0, -8.0)).back([10.0, 0.0, 0.0], 1.4).nods(20.0 * k, 1.4).sinks(low, 0.0, 1.4).lids(0.5, 1.2).breath(0.3, 0.6).wait(2.4);
    o.lids(1.0, 0.08).turns(s * 26.0 * k, 0.16).nods(-6.0 * k, 0.16).breath(0.0, 0.1).looks(Look::To(s * 64.0, 4.0)).wait(1.8);
    // (forty. Thirty-eight)
    for n in 0..4 { o.lamp(1.5, 0.06).beat(0.10).lamp(1.0, 0.2).turns(s * (26.0 - 5.0 * n as f32) * k, 0.3).beat(0.62); }
    o.sinks(0.0, 0.0, 0.6).back([0.0; 3], 0.6).nods(4.0 * k, 0.6).breath(1.0, 0.6).eases(0.8);
}
