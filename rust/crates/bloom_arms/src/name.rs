//! What a weapon is called.

use crate::load::Load;
use crate::piece::Piece;

pub fn name(p: &Piece) -> String {
    if let Some(s) = p.story() {
        return s.name.to_string();
    }
    let mut v: Vec<&str> = vec![];
    if let Some(q) = crate::quirk::at(p.quirk[0]) {
        v.push(q.id);
    }
    if p.load != Load::Plain {
        v.push(p.load.word());
    }
    v.push(p.class.name());
    v.join(" ")
}
