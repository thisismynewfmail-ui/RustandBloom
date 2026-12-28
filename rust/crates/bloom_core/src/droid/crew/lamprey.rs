//! (lamprey, to be drawn.)
use crate::body::face::FaceState;
use crate::color::Canvas;
use crate::droid::book::Mould;
use crate::droid::kit::*;
use crate::droid::shell::Coat;
use crate::droid::visage::Mask;
use crate::droid::{book, labor, misc, Seat};

pub static MOULD: Mould = labor::STUMP;
fn old() -> &'static misc::Art { match misc::MODELS[1].art { book::Art::Misc(a) => a, _ => unreachable!("it is one of these") } }
pub fn part(k: &mut Kit) { (old().part)(k) }
pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) { (old().paint)(c, q, seat) }
pub fn face(m: &Mask, st: &FaceState) -> Canvas { (old().face)(m, st) }
