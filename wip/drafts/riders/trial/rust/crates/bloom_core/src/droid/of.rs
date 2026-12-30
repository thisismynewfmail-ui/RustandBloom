//! What a gunsmith has to know of somebody, to make a weapon that one can see it was them.
//!
//! Weapons are drawn in a crate of their own that knows nothing of androids (`bloom_arms`). It is told a few plain numbers beforehand, under the number of the page: which model, seven colours as they
//! are now, holes, and how good it is (`bloom_arms::of`). The same numbers serve wherever a thing is drawn out of colours alone and not out of the limb itself.

use super::wrought::Drawn;
use super::{shell, Limb};
use crate::color::Rgb;
use bloom_arms::of::Of;

fn packed(c: Rgb) -> u32 {
    (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32
}
/// Out of one limb, with that hair and those eyes.
pub fn of(l: &Limb, hair: u32, iris: u32, grade: u8, steel: bool) -> Of {
    let t = shell::tints(l, &l.model().paint);
    Of { class: l.class as u8, model: l.model, holes: l.holes, grade, shell: packed(t.shell), second: packed(t.second), trim: packed(t.trim), gaps: packed(t.rubber), glow: packed(t.glow), hair, iris, steel, glass: 0 }
}
/// Out of what there is to be drawn of a thing.
pub fn of_drawn(d: &Drawn, grade: u8) -> Option<Of> {
    d.parts.first().or(d.head.as_ref()).map(|l| of(l, d.hair, d.iris, grade, d.steel))
}
