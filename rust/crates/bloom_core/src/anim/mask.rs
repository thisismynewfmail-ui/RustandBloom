//! What is done to a face by something that is not whoever it belongs to: a hook that holds a lid, wires at the corners of the mouth, current
//! that runs through it and has it do everything it can.
//!
//! They go on feeling what they feel. This is laid over it at the very end, when the face has been settled (`Animator::express`), and as soon as the
//! hook lets go there is their own face again. What does it says only what it has hold of (`bloom_mill::body::Mask`); all the rest is left to them.

use super::{expr, Animator};
use crate::body::face::FaceState;
use crate::mood::Mood;
use bloom_mill::body::{Feeling, Mask};

/// A feeling as the current puts it there: all of it, and nothing else.
fn alone(f: Feeling, much: f32) -> Mood {
    let mut m = Mood::default();
    let k = much.clamp(0.0, 1.0);
    match f {
        Feeling::Joy => m.joy = k,
        Feeling::Fear => m.fear = k,
        Feeling::Grief => (m.grief, m.sadness) = (k, 0.5 * k),
        Feeling::Anger => m.anger = k,
        Feeling::Pain => m.pain = k,
        Feeling::Surprise => m.surprise = k,
        Feeling::Nothing => {}
    }
    m
}

impl Animator {
    /// Whatever has hold of the face has it.
    pub(super) fn masked(&mut self) {
        let Some(m) = self.mask else { return };
        lay_over(&mut self.face, &m, self.signs_for_mask);
    }
}
/// The same, for a face that is only a face. (Theirs on the left is the second in `FaceState`, and the first in a `Mask`.)
pub fn lay_over(f: &mut FaceState, m: &Mask, signs: expr::Signs) {
    if let Some((what, much)) = m.show {
        let g = expr::face(&alone(what, much), &signs);
        let k = much.clamp(0.0, 1.0);
        let to = |a: &mut f32, b: f32| *a += (b - *a) * k;
        for i in 0..2 {
            to(&mut f.lid[i], g.lid[i]);
            to(&mut f.squint[i], g.squint[i]);
            to(&mut f.brow[i], g.brow[i]);
            to(&mut f.furrow[i], g.furrow[i]);
            to(&mut f.pupil[i], g.pupil[i]);
        }
        for (a, b) in [(&mut f.smile, g.smile), (&mut f.open, g.open), (&mut f.wide, g.wide), (&mut f.teeth, g.teeth), (&mut f.smirk, g.smirk)] { to(a, b) }
        if what == Feeling::Nothing {
            // (there is nobody in it for as long as that lasts)
            (f.lid, f.squint, f.brow, f.furrow, f.smile, f.open) = ([1.0; 2], [0.0; 2], [0.0; 2], [0.0; 2], 0.0, 0.0);
        }
    }
    for (theirs, l) in m.lid.iter().enumerate() {
        if let Some(l) = l {
            let i = 1 - theirs;
            (f.lid[i], f.squint[i]) = (l.clamp(0.0, 1.3), if *l < 0.05 { f.squint[i] } else { 0.0 });
        }
    }
    if let Some(s) = m.smile { f.smile = s.clamp(-1.0, 1.0) }
    if let Some(p) = m.power { f.power = p.clamp(0.0, 2.0) }
    if let Some(l) = m.lips { f.open = f.open.max(0.75 * l.clamp(0.0, 1.0)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One lid is held open, and the other shuts as it likes; the mouth goes up where the wires draw it, whatever there is to smile about. And what has
    /// not been touched is as it was.
    #[test]
    fn a_hook_has_one_lid_and_leaves_the_other() {
        let mut f = FaceState { lid: [0.2, 0.2], smile: -0.6, ..Default::default() };
        let was = f;
        lay_over(&mut f, &Mask { lid: [Some(1.1), None], smile: Some(0.8), ..Default::default() }, Default::default());
        assert_eq!(f.lid, [0.2, 1.1], "their left is the second");
        assert!(f.smile == 0.8 && f.brow == was.brow && f.power == was.power);
        lay_over(&mut f, &Mask::default(), Default::default());
        assert_eq!(f.lid, [0.2, 1.1]);
        let mut g = was;
        lay_over(&mut g, &Mask { show: Some((Feeling::Fear, 1.0)), power: Some(2.0), ..Default::default() }, Default::default());
        assert!(g.lid[0] > was.lid[0] + 0.3 && g.power == 2.0, "{g:?}");
        lay_over(&mut g, &Mask { show: Some((Feeling::Nothing, 1.0)), ..Default::default() }, Default::default());
        assert!(g.smile == 0.0 && g.open == 0.0 && g.lid == [1.0; 2]);
    }
}
