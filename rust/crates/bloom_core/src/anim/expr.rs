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
    /// ambient brightness 0..1, sets the pupils
    pub light: f32,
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
    f.teeth = c((ang - 0.45) * 2.2 + (pain - 0.4) * 2.2);
    f.smirk = (0.55 * dis + 0.35 * c(m.pride) - 0.0).clamp(0.0, 1.0);
    f.blush = c(0.85 * love + 0.95 * shame + 0.35 * c(s.exertion) + 0.15 * joy);
    f.tears = c((sad - 0.55) * 1.9 + (pain - 0.7) * 1.4);
    f.sweat = c(fear * 0.75 + s.exertion * 0.7 + (pain - 0.5) * 0.7 - 0.12);
    f.pallor = c(s.blood_loss * 1.3 + fear * 0.30 + if s.dead { 0.8 } else { 0.0 });
    f.cyanosis = c(s.hypoxia + if s.dead { 0.45 } else { 0.0 });
    f.jaundice = s.jaundice;
    f.tired = c(s.tired);
    f.dirt = s.dirt;
    f.bruise = s.bruise;
    f.ruined = s.ruined;
    f.nosebleed = s.nosebleed;
    f.mouth_blood = s.mouth_blood;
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
    f
}
