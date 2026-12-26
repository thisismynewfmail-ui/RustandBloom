//! What a feeling does to a whole body, all the time: how it stands, breathes, carries its
//! head, holds its arms and puts its feet down.
//!
//! The big displays (leaping, stamping, going down on hands and knees) are clips. This is
//! everything underneath them, and it is never off: two people walking down the same street
//! at the same speed, one of whom has had good news, do not look alike from behind.

use super::Style;
use crate::mood::Mood;

/// Offsets laid over whatever the body is doing. Degrees, unless it says otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Affect {
    /// spine: forward, to the right, down on the right
    pub curl: f32,
    pub twist: f32,
    pub list: f32,
    /// head: chin down, to the right, ear to the right shoulder
    pub nod: f32,
    pub shake: f32,
    pub tilt: f32,
    /// shoulders: up, and back
    pub shrug: f32,
    pub open: f32,
    /// knees, texels; and up on the toes
    pub sag: f32,
    pub toes: f32,
    /// hips: forward (a pout of the pelvis), and out to one side
    pub hips: f32,
    pub roll: f32,
    /// arms: away from the sides, bent, and how hard the fists are closed (0..1)
    pub out: f32,
    pub elbow: f32,
    pub fist: f32,
    /// hands drawn up against the chest, 0..1
    pub guard: f32,
    /// arms left to hang, 0..1
    pub limp: f32,
}

fn over(x: f32, from: f32) -> f32 {
    ((x - from) / (1.0 - from)).clamp(0.0, 1.0)
}

/// `t` runs on; `still` is 1 standing about and 0 on the move.
pub fn of(m: &Mood, t: f32, still: f32) -> Affect {
    let sad = m.sadness.max(m.grief);
    let mut a = Affect::default();
    // ---- glad: light, open, never quite still
    let j = m.joy;
    let hop = (t * 6.4).sin();
    a.curl -= 4.0 * j;
    a.nod -= 6.0 * j;
    a.tilt += 6.0 * over(j, 0.35) * (t * 1.6).sin();
    a.open += 7.0 * j;
    a.out += 5.0 * over(j, 0.4);
    a.toes += over(j, 0.45) * still * (0.5 + 0.5 * hop) * 0.9;
    a.shrug += over(j, 0.55) * still * hop.max(0.0) * 4.0;
    a.roll += over(j, 0.4) * still * (t * 3.2).sin() * 3.0;
    // ---- in love: soft, and leaning
    let l = m.love;
    a.tilt += 7.0 * l;
    a.list += 4.0 * l * (t * 0.8).sin() * still;
    a.hips += 2.0 * l;
    // ---- proud: a head taller
    let p = m.pride;
    a.curl -= 7.0 * p;
    a.open += 11.0 * p;
    a.nod -= 7.0 * p;
    a.out += 4.0 * p;
    a.hips -= 2.0 * p;
    // ---- sad: everything is heavy. Grief shakes
    let sob = (t * 4.4).sin().max(0.0).powi(3) * ((t * 0.63).sin() > -0.35) as i32 as f32 * over(sad, 0.5);
    a.curl += 17.0 * sad + 5.0 * sob;
    a.nod += 15.0 * sad - 4.0 * sob;
    a.open -= 11.0 * sad;
    a.shrug += 7.0 * sob - 3.0 * sad;
    a.sag += 1.5 * sad + 0.3 * sob;
    a.limp += 0.75 * sad;
    a.tilt += 4.0 * sad * (t * 0.31).sin();
    // ---- angry: forward, squared, wound tight, breathing through it
    let g = m.anger;
    let heave = (t * (2.6 + 1.6 * g)).sin();
    a.curl += 6.0 * g + 2.0 * g * heave;
    a.nod += 5.0 * g;
    a.shrug += 7.0 * g + 2.5 * over(g, 0.4) * heave;
    a.open += 4.0 * g;
    a.out += 11.0 * g;
    a.elbow += 20.0 * g;
    a.fist += g;
    a.sag += 0.5 * g;
    let shake = over(g, 0.6) * still;
    a.shake += shake * (t * 58.0).sin() * 0.8;
    a.twist += shake * (t * 51.0).sin() * 0.6;
    // ---- afraid: small, high in the shoulders, looking everywhere
    let f = m.fear;
    let q = over(f, 0.42);
    let jit = |k: f32| (t * (61.0 + k * 9.0)).sin() * 0.6 + (t * (43.0 + k * 5.0)).sin() * 0.4;
    a.curl += 11.0 * f + q * jit(0.0) * 1.2;
    a.shrug += 13.0 * f;
    a.open -= 10.0 * f;
    a.out -= 5.0 * f;
    a.elbow += 26.0 * f;
    a.guard += over(f, 0.45) * still * 0.85;
    a.sag += 1.6 * f + q * 0.25 * jit(1.0);
    a.shake += q * jit(2.0) * 1.3 + over(f, 0.3) * still * ((t * 0.9).sin() + (t * 2.3 + 1.0).sin() * 0.7) * 9.0;
    a.tilt += q * jit(3.0) * 1.1;
    // ---- disgusted: turned away from it
    let d = m.disgust;
    a.curl -= 5.0 * d;
    a.twist += 12.0 * d;
    a.shake += 13.0 * d;
    a.nod -= 3.0 * d;
    a.shrug += 4.0 * d;
    // ---- startled: up and back
    let s = m.surprise;
    a.curl -= 10.0 * s;
    a.nod -= 6.0 * s;
    a.shrug += 8.0 * s;
    a.out += 12.0 * s;
    a.elbow += 24.0 * s;
    a.toes += 0.9 * over(s, 0.4);
    // ---- ashamed: would like to be smaller
    let h = m.shame;
    a.curl += 13.0 * h;
    a.nod += 15.0 * h;
    a.shake += 7.0 * h;
    a.open -= 11.0 * h;
    a.shrug += 5.0 * h;
    a.out -= 5.0 * h;
    a.sag += 0.8 * h;
    // ---- hurting: bent round the place
    let o = m.pain;
    a.curl += 11.0 * o + 2.0 * over(o, 0.4) * (t * 3.0).sin();
    a.list += 6.0 * o;
    a.sag += 1.4 * o;
    a.shrug += 5.0 * o;
    // ---- bored: held up by habit
    let b = m.boredom;
    a.curl += 9.0 * b;
    a.nod += 6.0 * b + 5.0 * b * (t * 0.42).sin();
    a.tilt += 13.0 * b * ((t * 0.27).sin() * 1.6).clamp(-1.0, 1.0);
    a.roll += 6.0 * b * still * ((t * 0.19).sin() * 2.0).clamp(-1.0, 1.0);
    a.hips += 4.0 * b * still;
    a.sag += 0.7 * b;
    a.limp += 0.55 * b;
    // nobody folds in half
    a.curl = a.curl.clamp(-20.0, 40.0);
    a.nod = a.nod.clamp(-20.0, 34.0);
    a.shrug = a.shrug.clamp(-5.0, 24.0);
    a.open = a.open.clamp(-22.0, 18.0);
    a.sag = a.sag.min(3.6);
    a.toes = a.toes.min(1.2);
    a.out = a.out.clamp(-9.0, 26.0);
    a.elbow = a.elbow.min(58.0);
    (a.fist, a.guard, a.limp) = (a.fist.min(1.0), a.guard.min(0.9), (a.limp * (1.0 - g) * (1.0 - f)).clamp(0.0, 0.85));
    a
}

/// How somebody walks, feeling as they do: a spring in it, or a shuffle, or a march.
pub fn gait(s: Style, m: &Mood) -> Style {
    let sad = m.sadness.max(m.grief);
    Style {
        sway: s.sway * (1.0 + 0.45 * m.love + 0.30 * m.joy + 0.25 * m.pride + 0.45 * m.boredom - 0.35 * m.fear - 0.3 * m.anger - 0.3 * m.shame).clamp(0.3, 2.2),
        bounce: s.bounce * (1.0 + 2.0 * m.joy + 0.5 * m.love + 0.9 * m.anger - 0.75 * sad - 0.45 * m.boredom - 0.4 * m.fear - 0.3 * m.shame).clamp(0.15, 3.4),
        stride: s.stride * (1.0 + 0.10 * m.joy + 0.18 * m.anger + 0.09 * m.pride - 0.20 * sad - 0.24 * m.fear - 0.12 * m.boredom - 0.12 * m.shame - 0.15 * m.pain).clamp(0.62, 1.35),
        swing: s.swing * (1.0 + 0.85 * m.joy + 0.55 * m.anger + 0.35 * m.pride - 0.75 * sad - 0.65 * m.fear - 0.35 * m.boredom - 0.55 * m.shame - 0.4 * m.pain).clamp(0.10, 2.4),
        slouch: (s.slouch + 0.25 * m.boredom - 0.35 * m.pride).clamp(-1.4, 1.6),
        width: s.width * (1.0 + 0.40 * m.anger + 0.22 * m.pride - 0.35 * m.fear - 0.25 * m.shame).clamp(0.5, 1.8),
        fidget: (s.fidget + 0.4 * m.fear + 0.3 * m.boredom + 0.25 * m.joy).min(1.35),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every feeling there is shows in the body, and no two of them the same way.
    #[test]
    fn each_feeling_has_its_own_shape() {
        let mean = |a: &dyn Fn(f32) -> Affect| {
            let mut v = [0.0f32; 8];
            for i in 0..400 {
                let q = a(i as f32 * 0.05);
                for (x, y) in v.iter_mut().zip([q.curl, q.nod, q.open, q.shrug, q.out, q.sag * 6.0, q.elbow * 0.5, (q.shake.abs() + q.tilt.abs()) * 1.5]) {
                    *x += y / 400.0;
                }
            }
            v
        };
        let calm = mean(&|t| of(&Mood::default(), t, 1.0));
        let all: Vec<(&str, [f32; 8])> = Mood::NAMES
            .iter()
            .filter(|n| **n != "grief")
            .map(|n| {
                let mut m = Mood::default();
                m.add(n, 1.0);
                (*n, mean(&|t| of(&m, t, 1.0)))
            })
            .collect();
        let far = |a: &[f32; 8], b: &[f32; 8]| a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f32>().sqrt();
        for (n, v) in &all {
            assert!(far(v, &calm) > 7.0, "{n} hardly shows: {v:?}");
        }
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert!(far(&a.1, &b.1) > 7.0, "{} and {} look alike", a.0, b.0);
            }
        }
        // and all of them at once is still a person
        let mut m = Mood::default();
        Mood::NAMES.iter().for_each(|n| m.add(n, 1.0));
        let a = of(&m, 3.0, 1.0);
        assert!(a.curl <= 40.0 && a.shrug <= 24.0 && a.sag <= 3.6);
        let g = gait(Style::default(), &m);
        assert!(g.stride > 0.5 && g.bounce > 0.0);
    }
}
