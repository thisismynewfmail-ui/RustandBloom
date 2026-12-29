//! What stands in a scrap works has stood there for as long as the house has. It was a desk like any other, a locker, a bench; by now soot, oil and hands have made one thing of all of it. The boards are black and
//! cut, white plates are iron with rust out of every rivet, cloth has the colour of whatever it was used for, and no lamp there burns white.
//!
//! Such a piece says so by how well off its owners are: [`WORN`] and more (`Prop::tier`); and a bench of the works by its people, ten for the municipal house and eleven for the black one.

use crate::world::props::{Quad, Q_GLOW};
use crate::world::tex;
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

/// From here on it is the furniture of a works: this, and what it was when it was bought, 0 .. 4.
pub const WORN: u8 = 5;

/// What it was made of, and what has become of that: in the municipal house, and in the black one.
const NOW: &[(&[&str], [&str; 2])] = &[
    (&["panel_white", "panel_oak", "panel_dark", "cladding_white", "cladding_black", "cladding_blue", "concrete_white"], ["iron_patch", "iron_black"]),
    (&["birch_planks", "teak_planks", "oak_planks", "spruce_planks", "grey_planks", "cherry_planks", "dark_planks", "crate", "oak_log"], ["charred", "charred_black"]),
    (&["steel", "brushed", "steel_dark", "rust_plate", "rust_heavy", "tin", "corrugated_rust"], ["iron_weep", "iron_black"]),
    (&["tile_white", "marble", "ceramic", "porcelain"], ["teeth_hands", "jet_hands"]),
    (&["hazard"], ["warned", "warned"]),
];

/// All of a piece, as it is now.
pub fn aged(q: &mut [Quad], black: bool) {
    static T: [OnceLock<FxHashMap<u16, u16>>; 2] = [const { OnceLock::new() }; 2];
    let t = T[black as usize].get_or_init(|| NOW.iter().flat_map(|(was, now)| was.iter().map(|w| (tex::id(w), tex::id(now[black as usize])))).collect());
    for q in q.iter_mut() {
        let [r, g, b] = q.tint.map(|v| v as f32);
        if q.flags & Q_GLOW != 0 { q.tint = [r, g * 0.70, b * 0.40].map(|v| v as u8); continue; }
        // (whatever was red or blue or green once: the grime of a house is the same on all of it)
        let grey = r * 0.30 + g * 0.59 + b * 0.11;
        let (keeps, by) = match t.get(&q.layer) { Some(l) => { q.layer = *l; (0.45, [1.0, 0.94, 0.86]) } None => (0.55, if black { [0.40, 0.33, 0.29] } else { [0.56, 0.46, 0.35] }) };
        q.tint = std::array::from_fn(|i| { let c = [r, g, b][i]; ((grey + (c - grey) * keeps) * by[i]).clamp(0.0, 255.0) as u8 });
    }
}
