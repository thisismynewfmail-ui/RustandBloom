//! (clinker, to be drawn.)
use crate::body::face::FaceState;
use crate::color::Canvas;
use crate::droid::book::Mould;
use crate::droid::kit::*;
use crate::droid::shell::Coat;
use crate::droid::visage::Mask;
use crate::droid::{labor, nights, Seat};

pub static MOULD: Mould = labor::BELL;
pub fn part(k: &mut Kit) { nights::slag(k) }
pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) { nights::slag_paint(c, q, seat) }
pub fn face(m: &Mask, st: &FaceState) -> Canvas { nights::slag_face(m, st) }
