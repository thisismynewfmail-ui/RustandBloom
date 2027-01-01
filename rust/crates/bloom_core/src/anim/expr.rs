//! Emotion to muscle: a small facial action model.

use crate::body::face::{FaceState, Glint};
use crate::mood::Mood;

/// Physiological signs that show on the face whatever the person is feeling.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Signs {
    pub tired: f32,
    pub blood_loss: f32,
    pub hypoxia: f32,
    pub exertion: f32,
    pub dirt: f32,
    pub jaundice: f32,
    pub bruise: [f32; 2],
    pub ruined: [f32; 2],
    pub nosebleed: f32,
    pub mouth_blood: f32,
    pub dazed: f32,
    pub dead: bool,
    /// a face that somebody has on who was not born with it: it does not blink unless it thinks of it, and nothing comes out of its mouth when it is cold (`life::nest`)
    pub hollow: bool,
    /// ambient brightness 0..1, sets the pupils
    pub light: f32,
    /// current going through them: over a half it has them, under that it has just let go
    pub current: f32,
    pub burning: f32,
    /// of what is being pointed at them, or of what was: small at first, then all the whites of the eyes
    pub dread: f32,
    /// what they think of it
    pub scorn: f32,
    /// something finer than they have ever seen
    pub awe: f32,
    /// what a blow does to a face, before there is any feeling in it: screwed up round clenched teeth; the breath gone
    /// and the eyes wide; nobody quite at home
    pub wince: f32,
    pub gasp: f32,
    pub stun: f32,
    /// a jaw that somebody has broken for them
    pub jaw: f32,
    /// whoever thinks for them has their eyes turned away already, for shame: nobody need do it a second time
    pub averted: bool,
}

/// Resting face plus everything pulling on it.
pub fn face(m: &Mood, s: &Signs) -> FaceState {
    let mut f = FaceState::default();
    let c = |x: f32| x.clamp(0.0, 1.0);
    let (joy, sad, ang, fear) = (c(m.joy), c(m.sadness.max(m.grief)), c(m.anger), c(m.fear));
    let (dis, sur, love, shame, pain) = (c(m.disgust), c(m.surprise), c(m.love), c(m.shame), c(m.pain));

    let mut lid = 1.0 + 0.27 * fear + 0.30 * sur - 0.10 * joy - 0.26 * sad - 0.16 * dis - 0.10 * love - 0.42 * pain - 0.42 * c(s.tired) - 0.20 * c(m.boredom);
    let squint = 0.62 * joy + 0.42 * ang + 0.45 * dis + 0.85 * pain + 0.15 * love;
    let brow = 1.0 * sur + 0.90 * fear + 0.35 * joy + 0.35 * sad - 0.75 * ang - 0.35 * dis - 0.35 * pain;
    let furrow = 1.15 * ang + 0.60 * dis + 0.60 * pain - 1.1 * sad - 0.9 * fear - 0.6 * shame;
    if s.dead {
        lid = 0.55;
    }
    // real delight closes the eyes into arcs
    if joy > 0.82 && !s.dead {
        lid *= 1.0 - (joy - 0.82) * 5.0;
    }
    f.lid = [lid.clamp(0.0, 1.3); 2];
    f.squint = [c(squint); 2];
    f.brow = [brow.clamp(-1.0, 1.0); 2];
    f.furrow = [furrow.clamp(-1.0, 1.0); 2];
    f.smile = (0.12 + 0.95 * joy + 0.42 * love + 0.25 * c(m.pride) - 0.85 * sad - 0.45 * ang - 0.55 * dis - 0.30 * fear - 0.25 * shame - 0.4 * pain).clamp(-1.0, 1.0);
    f.open = c(0.75 * sur + 0.40 * fear + (joy - 0.65).max(0.0) * 1.3 + (sad - 0.7).max(0.0) * 1.1 + 0.25 * c(s.exertion));
    f.wide = c(0.30 + 0.45 * joy + 0.40 * fear - 0.55 * sur + 0.35 * pain + 0.25 * ang);
    // (each by itself is enough: what one feels less of takes nothing away from the others)
    let past = |x: f32, from: f32| (x - from).max(0.0);
    f.teeth = c(past(ang, 0.45) * 2.2 + past(pain, 0.4) * 2.2);
    f.smirk = (0.55 * dis + 0.35 * c(m.pride) - 0.0).clamp(0.0, 1.0);
    f.blush = c(0.85 * love + 0.95 * shame + 0.35 * c(s.exertion) + 0.15 * joy);
    f.tears = c(past(sad, 0.55) * 1.9 + past(pain, 0.7) * 1.4);
    f.sweat = c(fear * 0.75 + s.exertion * 0.7 + past(pain, 0.5) * 0.7 - 0.12);
    f.pallor = c(s.blood_loss * 1.3 + fear * 0.30 + if s.dead { 0.8 } else { 0.0 });
    f.cyanosis = c(s.hypoxia + if s.dead { 0.45 } else { 0.0 });
    f.jaundice = s.jaundice;
    f.tired = c(s.tired);
    f.dirt = s.dirt;
    f.bruise = s.bruise;
    f.ruined = s.ruined;
    f.nosebleed = s.nosebleed;
    f.mouth_blood = s.mouth_blood;
    // (it hangs, whatever they feel about anything)
    f.jaw = s.jaw;
    if s.jaw > 0.4 { (f.open, f.smile) = (f.open.max(0.34), f.smile.min(0.0)); }
    let dilate = 0.30 + 0.45 * (1.0 - s.light) + 0.50 * fear + 0.30 * love + 0.2 * sur;
    // one blown pupil is the classic sign of a serious head injury
    f.pupil = [c(dilate + if s.dazed > 0.75 { 0.8 } else { 0.0 }), c(dilate)];
    f.glint = if s.dead || sad > 0.92 {
        Glint::None
    } else if s.dazed > 0.45 {
        Glint::Swirl
    } else if love > 0.55 {
        Glint::Heart
    } else {
        Glint::Normal
    };
    if !s.dead {
        seized(&mut f, s);
    }
    f
}

/// Where a face is dragged by something stronger than a mood: the eyes, lid by lid, the mouth, and what comes out of
/// the skin.
struct Grip {
    lid: [f32; 2],
    squint: [f32; 2],
    brow: [f32; 2],
    furrow: [f32; 2],
    pupil: f32,
    open: f32,
    wide: f32,
    teeth: f32,
    smile: f32,
    smirk: f32,
    /// at least so much: tears, sweat, flush, pallor, blue lips, soot
    skin: [f32; 6],
}
const fn grip(lid: f32, squint: f32, brow: f32, furrow: f32, pupil: f32, mouth: [f32; 3], smile: f32, skin: [f32; 6]) -> Grip {
    Grip { lid: [lid; 2], squint: [squint; 2], brow: [brow; 2], furrow: [furrow; 2], pupil, open: mouth[0], wide: mouth[1], teeth: mouth[2], smile, smirk: 0.0, skin }
}
const CURRENT: Grip = grip(1.3, 0.0, 0.7, 0.5, 0.0, [0.1, 1.0, 1.0], -0.75, [0.0, 0.4, 0.0, 0.0, 0.15, 0.0]);
const LET_GO: Grip = grip(0.55, 0.0, 0.2, -0.4, 0.9, [0.45, 0.2, 0.0], -0.1, [0.0, 0.6, 0.0, 0.4, 0.3, 0.0]);
const BURNING: Grip = grip(0.1, 1.0, -0.2, 0.9, 0.0, [1.0, 0.8, 1.0], -0.7, [0.9, 1.0, 0.6, 0.0, 0.0, 0.5]);
const DREAD: Grip = grip(1.15, 0.0, 0.5, -0.75, 0.15, [0.0, 0.15, 0.0], -0.5, [0.0, 0.35, 0.0, 0.6, 0.0, 0.0]);
const TERROR: Grip = grip(1.3, 0.0, 1.0, -1.0, 0.0, [0.55, 0.75, 1.0], -0.6, [0.0, 0.9, 0.0, 0.7, 0.0, 0.0]);
const SCORN: Grip = Grip { lid: [0.62, 0.78], squint: [0.35, 0.1], brow: [-0.5, 0.65], furrow: [0.35, -0.1], smirk: 0.95, ..grip(0.7, 0.2, 0.0, 0.0, 0.5, [0.0, 0.35, 0.0], -0.25, [0.0; 6]) };
const WINCE: Grip = grip(0.04, 1.0, -0.55, 0.95, 0.2, [0.1, 0.85, 1.0], -0.6, [0.36, 0.35, 0.25, 0.0, 0.0, 0.0]);
const GASP: Grip = grip(1.3, 0.0, 0.95, -0.7, 0.05, [0.85, 0.22, 0.0], -0.4, [0.0, 0.25, 0.0, 0.25, 0.0, 0.0]);
const STUN: Grip = Grip { lid: [0.48, 0.80], brow: [0.05, 0.45], ..grip(0.6, 0.1, 0.2, -0.45, 0.8, [0.36, 0.22, 0.0], -0.2, [0.0, 0.2, 0.0, 0.3, 0.0, 0.0]) };
const AWE: Grip = grip(1.2, 0.0, 0.85, -0.35, 0.95, [0.45, 0.15, 0.0], 0.25, [0.0; 6]);

fn seized(f: &mut FaceState, s: &Signs) {
    let on = |x: f32, from: f32, to: f32| ((x - from) / (to - from)).clamp(0.0, 1.0);
    let has = on(s.current, 0.50, 0.72);
    for (g, k) in [(&AWE, s.awe), (&SCORN, s.scorn), (&DREAD, on(s.dread, 0.05, 0.45)), (&TERROR, on(s.dread, 0.62, 0.95)), (&STUN, s.stun), (&GASP, s.gasp), (&WINCE, s.wince), (&LET_GO, on(s.current, 0.06, 0.35) * (1.0 - has)), (&BURNING, s.burning), (&CURRENT, has)] {
        let k = k.clamp(0.0, 1.0);
        if k < 0.01 {
            continue;
        }
        let to = |a: &mut f32, b: f32| *a += (b - *a) * k;
        for i in 0..2 {
            to(&mut f.lid[i], g.lid[i]);
            to(&mut f.squint[i], g.squint[i]);
            to(&mut f.brow[i], g.brow[i]);
            to(&mut f.furrow[i], g.furrow[i]);
            to(&mut f.pupil[i], g.pupil);
        }
        to(&mut f.open, g.open);
        to(&mut f.wide, g.wide);
        to(&mut f.teeth, g.teeth);
        to(&mut f.smile, g.smile);
        to(&mut f.smirk, g.smirk);
        for (a, b) in [&mut f.tears, &mut f.sweat, &mut f.blush, &mut f.pallor, &mut f.cyanosis, &mut f.dirt].into_iter().zip(g.skin) {
            *a = a.max(b * k);
        }
    }
    if (s.current > 0.12 && has < 0.3 || s.stun > 0.5) && f.glint != Glint::None {
        f.glint = Glint::Swirl;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pain by itself bares the teeth and brings tears, whatever they are not feeling besides.
    #[test]
    fn one_feeling_is_enough() {
        let s = Signs { light: 1.0, ..Default::default() };
        let of = |n: &str, v: f32| {
            let mut m = Mood::default();
            m.add(n, v);
            face(&m, &s)
        };
        assert!(of("pain", 1.0).teeth > 0.45 && of("pain", 1.0).tears > 0.3, "{:?}", of("pain", 1.0));
        assert!(of("sadness", 1.0).tears > 0.3 && of("fear", 1.0).sweat > 0.5 && of("anger", 1.0).teeth > 0.45);
        let calm = of("joy", 0.0);
        assert!(calm.teeth == 0.0 && calm.tears == 0.0 && calm.sweat == 0.0);
    }

    /// Each of the things that take hold of a face can be told from the others, and none of them moves the dead.
    #[test]
    fn what_takes_hold_of_a_face_shows() {
        let m = Mood::default();
        let of = |f: &dyn Fn(&mut Signs)| {
            let mut s = Signs { light: 1.0, ..Default::default() };
            f(&mut s);
            face(&m, &s)
        };
        let all = [of(&|_| {}), of(&|s| s.current = 1.0), of(&|s| s.current = 0.4), of(&|s| s.burning = 1.0), of(&|s| s.dread = 0.5), of(&|s| s.dread = 1.0), of(&|s| s.scorn = 1.0), of(&|s| s.awe = 1.0), of(&|s| s.wince = 1.0), of(&|s| s.gasp = 1.0), of(&|s| s.stun = 1.0)];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert!(a.key() != b.key(), "{a:?}\n{b:?}");
            }
        }
        assert!(all[1].teeth > 0.9 && all[3].open > 0.9 && all[6].brow[0] < all[6].brow[1] && all[7].pupil[0] > 0.8);
        let dead = |c: f32| face(&m, &Signs { dead: true, current: c, burning: c, dread: c, ..Default::default() }).key();
        assert_eq!(dead(0.0), dead(1.0));
    }
}
