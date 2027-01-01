//! What there is to a face: what of it stands still ([`FaceLook`]), and what goes on in it ([`FaceState`]).
//!
//! It is painted anew whenever that changes, and painted by whoever knows how: a face somebody was born with by `folk::mien`, and one that was made by `droid::visage`. Both are told the
//! same things, so that whatever anybody feels is felt in the same words, and shows on each in its own way.

use crate::color::{Canvas, Rgb};
use serde::{Deserialize, Serialize};

/// How large the picture of a made face is, each way. (That of a born one is `folk::mien::FACE`.)
pub const FACE: i32 = 52;

/// Fixed features: bone structure, colouring, make-up, marks.
#[derive(Clone, Debug)]
pub struct FaceLook {
    pub skin: Rgb,
    pub hair: Rgb,
    pub iris: [Rgb; 2],
    pub male: bool,
    pub age: f32,
    /// eye size multipliers and placement, in canvas texels
    pub eye_w: f32,
    pub eye_h: f32,
    pub eye_gap: f32,
    pub tilt: f32,
    pub lash: f32,
    pub brow: f32,
    pub arch: f32,
    pub nose: f32,
    pub lip: f32,
    pub freckle: f32,
    /// 0 none .. 1 heavy
    pub liner: f32,
    pub shadow: Option<Rgb>,
    pub lipstick: Option<Rgb>,
    pub stubble: f32,
    pub mole: Option<(i32, i32)>,
    /// wounds and scars on the front of the head
    pub marks: Vec<super::build::Mark>,
    pub seed: u64,
    /// a face that was made: then all the rest of this is somebody else's business (`droid::visage`)
    pub mask: Option<Box<crate::droid::visage::Mask>>,
    /// one that somebody was born with: what is where in it, and what is on it (`folk::mien`)
    pub born: Option<std::sync::Arc<super::folk::mien::Visage>>,
    /// one that nobody here has: four eyes, or a slit (`cuckoo`)
    pub cuckoo: Option<super::cuckoo::Figure>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Glint {
    Normal,
    Heart,
    /// Dazed, concussed.
    Swirl,
    /// Dead or dissociated: no light in there.
    None,
}

/// Everything about a face that can change from one frame to the next.
/// Index 0 is the person's right eye (left on the canvas).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FaceState {
    /// -1..1, positive x is toward the viewer's right, positive y up
    pub gaze: [[f32; 2]; 2],
    /// upper lid: 0 shut, 1 relaxed, 1.25 wide
    pub lid: [f32; 2],
    /// lower lid raise: 0 .. 1
    pub squint: [f32; 2],
    /// brow raise, -1 .. 1
    pub brow: [f32; 2],
    /// brow inner end: -1 worried (inner up) .. 1 angry (inner down)
    pub furrow: [f32; 2],
    pub pupil: [f32; 2],
    /// -1 frown .. 1 smile
    pub smile: f32,
    pub open: f32,
    /// 0 .. 1 wide mouth
    pub wide: f32,
    /// clenched or bared
    pub teeth: f32,
    pub smirk: f32,
    pub blush: f32,
    pub tears: f32,
    pub sweat: f32,
    pub pallor: f32,
    /// Blue lips: blood oxygen is failing.
    pub cyanosis: f32,
    pub jaundice: f32,
    pub tired: f32,
    pub dirt: f32,
    /// Periorbital bruising
    pub bruise: [f32; 2],
    /// 1 when the eye itself is destroyed: lid shut, sunken, bloody
    pub ruined: [f32; 2],
    pub nosebleed: f32,
    pub mouth_blood: f32,
    /// a jaw that is broken: it hangs open, and to one side
    #[serde(default)]
    pub jaw: f32,
    pub glint: Glint,
    /// Drives tear and sweat drops.
    pub clock: f32,
    /// how far there is any current behind it, for whoever runs on that: 0 dark .. 1, and 2 is a good deal more than there ought to
    /// be. Everybody else is always 1
    #[serde(default = "lit")]
    pub power: f32,
}
fn lit() -> f32 {
    1.0
}

impl Default for FaceState {
    fn default() -> Self {
        FaceState {
            gaze: [[0.0; 2]; 2],
            lid: [1.0; 2],
            squint: [0.0; 2],
            brow: [0.0; 2],
            furrow: [0.0; 2],
            pupil: [0.5; 2],
            smile: 0.12,
            open: 0.0,
            wide: 0.3,
            teeth: 0.0,
            smirk: 0.0,
            blush: 0.0,
            tears: 0.0,
            sweat: 0.0,
            pallor: 0.0,
            cyanosis: 0.0,
            jaundice: 0.0,
            tired: 0.0,
            dirt: 0.0,
            bruise: [0.0; 2],
            ruined: [0.0; 2],
            nosebleed: 0.0,
            mouth_blood: 0.0,
            jaw: 0.0,
            glint: Glint::Normal,
            clock: 0.0,
            power: 1.0,
        }
    }
}

impl FaceState {
    /// Quantised so that invisible changes do not trigger a repaint.
    pub fn key(&self) -> u64 {
        let mut h = 0u64;
        let mut f = |v: f32, q: f32| h = crate::rng::splitmix(h ^ ((v * q).round() as i64 as u64));
        for i in 0..2 {
            f(self.gaze[i][0], 9.0);
            f(self.gaze[i][1], 7.0);
            f(self.lid[i], 11.0);
            f(self.squint[i], 6.0);
            f(self.brow[i], 5.0);
            f(self.furrow[i], 5.0);
            f(self.pupil[i], 5.0);
            f(self.bruise[i], 5.0);
            f(self.ruined[i], 3.0);
        }
        for v in [
            self.smile, self.open, self.wide, self.teeth, self.smirk, self.blush, self.pallor, self.cyanosis,
            self.jaundice, self.tired, self.dirt, self.nosebleed, self.mouth_blood, self.jaw,
        ] {
            f(v, 7.0);
        }
        f(self.glint as u8 as f32, 1.0);
        if self.tears > 0.05 || self.sweat > 0.05 {
            f(self.clock, 8.0);
            f(self.tears, 5.0);
            f(self.sweat, 5.0);
        }
        if self.power < 0.995 || self.power > 1.005 {
            f(self.power, 9.0);
        }
        h
    }
}

/// Whatever is lit on a face goes down with the current, and what is only painted there stays as it is.
fn dimmed(mut c: Canvas, power: f32) -> Canvas {
    for p in &mut c.px {
        // (what shines by itself is marked in alpha, and so is what is only lit from behind: `person.gdshader`)
        if (210..252).contains(&p[3]) {
            let k = 0.10 + 0.90 * power;
            *p = [(p[0] as f32 * k) as u8, (p[1] as f32 * k) as u8, (p[2] as f32 * k) as u8, if power < 0.12 { 255 } else { p[3] }];
        }
    }
    c
}
/// And when there is more of it than it was wired for, whatever is lit on it is white. There is no colour in it any more, nor anybody
/// looking out: only the lamp. `k` 0..1.
fn burnt(mut c: Canvas, k: f32) -> Canvas {
    let k = k.clamp(0.0, 1.0);
    for p in &mut c.px {
        if (210..252).contains(&p[3]) {
            let to = |v: u8, w: f32| (v as f32 + (w - v as f32) * (k * 1.25).min(1.0)) as u8;
            *p = [to(p[0], 250.0), to(p[1], 253.0), to(p[2], 255.0), if k > 0.2 { super::paint::GLOW } else { p[3] }];
        }
    }
    c
}

/// The face of somebody as it is at this moment: theirs, if they were born with it (`folk::mien`), and otherwise what the works has given them (`droid::visage`).
pub fn paint(look: &FaceLook, st: &FaceState) -> Canvas {
    if let Some(f) = &look.cuckoo { return super::cuckoo::paint(f, st) }
    if let Some(m) = &look.mask {
        let c = crate::droid::visage::paint(m, st);
        return if st.power < 0.995 { dimmed(c, st.power) } else if st.power > 1.005 { burnt(c, st.power - 1.0) } else { c };
    }
    match &look.born {
        Some(f) => super::folk::mien::paint(look, f, st),
        // (nobody at all: a head with nothing on it)
        None => Canvas::filled(FACE, FACE, look.skin),
    }
}
