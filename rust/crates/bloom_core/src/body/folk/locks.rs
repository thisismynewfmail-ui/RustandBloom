//! Hair, in blocks.
//!
//! A square cap over the skull and, standing off it, slabs laid like shingles: a fringe that hangs well out over the brow and past an eye, each slab a step further along than the one above
//! and turned only part of the way; behind it more of them down the temples, stepping outward, darker the deeper they lie. What is long enough hangs on strands that swing: a tail, a
//! curtain down the back, braids. And a lock that will not lie down stands up from the crown, crooked.
//!
//! [`STYLES`] has every way of wearing it, by its parts. How full it is and how it breaks is in the genes (waves bend a fall, curls break it up, coils stand out in a cloud); how long it
//! is, on which side it is parted and what it has been dyed is their own affair (`body::hair::HairStyle`). A hat takes the crown: what would stand above its brim is not made, and the rest
//! hangs from under it.

use super::dye::*;
use super::maker::*;
use super::measure::lerp;
use super::rings::*;
use super::sheet::*;
use super::strand::{keep, Hang};
use crate::body::build::PersonLook;
use crate::body::hair::{Back, Beard, Fringe, HairStyle};
use crate::body::wardrobe::{Form, Slot};
use crate::color::Rgb;
use crate::rng::Rng;
use glam::{Mat3, Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// How it falls over the brow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fr { Blunt, Swept, Parted, Side, Wispy, Edge, Crop, SideM, Messy, Slick, Curls, Recede, Rolls, Waves, Locs, Hawk }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tail { Low, High, Side, Twin }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plait { Back, Twin, Many }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bun { Back, Top, Twin, Sticks, Messy }

/// A way of wearing it, by its parts.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub name: &'static str,
    pub fringe: Fr,
    /// how far down the head it comes at the sides and behind, in squares from the crown; and how full it stands
    pub side: f32,
    pub back: f32,
    pub full: f32,
    /// how long the locks before the ears are, what hangs down the back, and what is cut off round the jaw
    pub locks: f32,
    pub curtain: f32,
    pub bob: f32,
    pub wave: f32,
    pub tail: Option<Tail>,
    pub braid: Option<Plait>,
    pub bun: Option<Bun>,
    pub tufts: usize,
    pub curls: usize,
    pub bald: bool,
    pub beads: bool,
    pub crown: bool,
    pub dip: bool,
    pub flick: bool,
    pub half: bool,
    pub hawk: bool,
    pub hime: bool,
    pub locs: bool,
    pub loops: bool,
    pub ringlets: bool,
    pub sharp: bool,
    pub shaved: bool,
}
const PLAIN: Style = Style {
    name: "", fringe: Fr::Crop, side: 0.0, back: 0.0, full: 0.0, locks: 0.0, curtain: 0.0, bob: 0.0, wave: 0.0, tail: None, braid: None, bun: None, tufts: 0, curls: 0, bald: false, beads: false, crown: false, dip: false, flick: false,
    half: false, hawk: false, hime: false, locs: false, loops: false, ringlets: false, sharp: false, shaved: false,
};

/// All there are. (Whoever wears one is written down with its number: new ones go at the end.)
pub static STYLES: &[Style] = &[
    Style { name: "long_straight", fringe: Fr::Blunt, side: 7.8, back: 8.0, full: 0.6, locks: 8.0, curtain: 10.0, ..PLAIN },
    Style { name: "long_waves", fringe: Fr::Swept, side: 7.8, back: 8.0, full: 0.75, locks: 8.0, curtain: 10.0, wave: 1.0, ..PLAIN },
    Style { name: "hime", fringe: Fr::Blunt, side: 7.8, back: 8.0, full: 0.6, locks: 4.6, hime: true, curtain: 11.0, ..PLAIN },
    Style { name: "shoulder", fringe: Fr::Parted, side: 7.8, back: 8.0, full: 0.65, locks: 5.4, curtain: 4.6, ..PLAIN },
    Style { name: "layered", fringe: Fr::Swept, side: 7.8, back: 8.0, full: 0.75, locks: 5.2, curtain: 5.0, wave: 0.5, flick: true, ..PLAIN },
    Style { name: "bob", fringe: Fr::Blunt, side: 8.0, back: 8.0, full: 0.78, bob: 2.4, ..PLAIN },
    Style { name: "pixie", fringe: Fr::Side, side: 5.8, back: 7.0, full: 0.7, tufts: 2, ..PLAIN },
    Style { name: "short_waves", fringe: Fr::Swept, side: 7.4, back: 8.0, full: 0.9, bob: 1.4, wave: 1.0, ..PLAIN },
    Style { name: "ponytail", fringe: Fr::Swept, side: 7.2, back: 7.8, full: 0.72, locks: 2.4, tail: Some(Tail::Low), ..PLAIN },
    Style { name: "high_ponytail", fringe: Fr::Wispy, side: 6.8, back: 7.4, full: 0.58, locks: 3.6, tail: Some(Tail::High), ..PLAIN },
    Style { name: "side_ponytail", fringe: Fr::Side, side: 7.0, back: 7.8, full: 0.66, locks: 3.0, tail: Some(Tail::Side), ..PLAIN },
    Style { name: "braid", fringe: Fr::Parted, side: 7.0, back: 7.8, full: 0.6, locks: 3.4, braid: Some(Plait::Back), ..PLAIN },
    Style { name: "twin_braids", fringe: Fr::Parted, side: 7.2, back: 7.8, full: 0.58, braid: Some(Plait::Twin), ..PLAIN },
    Style { name: "twin_tails", fringe: Fr::Blunt, side: 7.0, back: 7.4, full: 0.6, locks: 3.4, tail: Some(Tail::Twin), ..PLAIN },
    Style { name: "bun", fringe: Fr::Parted, side: 6.8, back: 7.6, full: 0.58, locks: 3.2, bun: Some(Bun::Back), ..PLAIN },
    Style { name: "updo", fringe: Fr::Side, side: 6.6, back: 7.4, full: 0.62, locks: 2.2, bun: Some(Bun::Top), ..PLAIN },
    Style { name: "space_buns", fringe: Fr::Wispy, side: 6.8, back: 7.4, full: 0.6, locks: 3.6, bun: Some(Bun::Twin), ..PLAIN },
    Style { name: "bun_sticks", fringe: Fr::Side, side: 7.0, back: 7.6, full: 0.64, locks: 4.6, bun: Some(Bun::Sticks), ..PLAIN },
    Style { name: "messy_bun", fringe: Fr::Wispy, side: 6.8, back: 7.4, full: 0.72, locks: 3.4, bun: Some(Bun::Messy), ..PLAIN },
    Style { name: "buzz", fringe: Fr::Edge, side: 4.6, back: 6.4, full: 0.12, ..PLAIN },
    Style { name: "crew", fringe: Fr::Crop, side: 4.6, back: 6.4, full: 0.36, ..PLAIN },
    Style { name: "side_part", fringe: Fr::SideM, side: 4.8, back: 6.6, full: 0.46, ..PLAIN },
    Style { name: "messy", fringe: Fr::Messy, side: 5.2, back: 6.9, full: 0.58, tufts: 6, ..PLAIN },
    Style { name: "slick_back", fringe: Fr::Slick, side: 5.2, back: 7.2, full: 0.42, ..PLAIN },
    Style { name: "undercut", fringe: Fr::SideM, side: 2.4, back: 3.6, full: 0.52, shaved: true, ..PLAIN },
    Style { name: "shaggy", fringe: Fr::Messy, side: 7.0, back: 8.0, full: 0.78, tufts: 5, bob: 1.2, locks: 2.6, ..PLAIN },
    Style { name: "swept", fringe: Fr::Swept, side: 6.4, back: 7.6, full: 0.66, ..PLAIN },
    Style { name: "curly_top", fringe: Fr::Curls, side: 4.6, back: 6.0, full: 0.6, curls: 9, ..PLAIN },
    Style { name: "long_tied", fringe: Fr::Slick, side: 6.4, back: 7.6, full: 0.48, tail: Some(Tail::Low), ..PLAIN },
    Style { name: "long_loose", fringe: Fr::Parted, side: 7.8, back: 8.0, full: 0.62, locks: 5.4, curtain: 6.0, ..PLAIN },
    Style { name: "warrior_braid", fringe: Fr::Slick, side: 2.0, back: 4.0, full: 0.48, shaved: true, braid: Some(Plait::Back), ..PLAIN },
    Style { name: "receding", fringe: Fr::Recede, side: 5.0, back: 6.8, full: 0.22, ..PLAIN },
    Style { name: "bald", bald: true, ..PLAIN },
    Style { name: "crown_braid", fringe: Fr::Parted, side: 6.8, back: 7.6, full: 0.56, locks: 3.0, crown: true, ..PLAIN },
    Style { name: "victory_rolls", fringe: Fr::Rolls, side: 7.2, back: 8.0, full: 0.66, bob: 2.2, ..PLAIN },
    Style { name: "finger_waves", fringe: Fr::Waves, side: 7.4, back: 8.0, full: 0.5, wave: 1.0, bob: 1.0, ..PLAIN },
    Style { name: "desert_coils", fringe: Fr::Parted, side: 7.2, back: 7.8, full: 0.6, braid: Some(Plait::Many), beads: true, ..PLAIN },
    Style { name: "frost_braids", fringe: Fr::Parted, side: 6.8, back: 7.6, full: 0.56, braid: Some(Plait::Twin), crown: true, beads: true, ..PLAIN },
    Style { name: "fur_mane", fringe: Fr::Messy, side: 8.0, back: 8.0, full: 0.95, curtain: 5.0, tufts: 4, locks: 4.0, ..PLAIN },
    Style { name: "leaf_locs", fringe: Fr::Locs, side: 7.2, back: 8.0, full: 0.66, locs: true, beads: true, ..PLAIN },
    Style { name: "vine_topknot", fringe: Fr::Slick, side: 6.0, back: 7.0, full: 0.5, bun: Some(Bun::Top), beads: true, ..PLAIN },
    Style { name: "court_curls", fringe: Fr::Parted, side: 7.2, back: 8.0, full: 0.72, ringlets: true, ..PLAIN },
    Style { name: "laurel_updo", fringe: Fr::Parted, side: 6.8, back: 7.6, full: 0.62, bun: Some(Bun::Back), crown: true, locks: 2.6, ..PLAIN },
    Style { name: "sleek_bob", fringe: Fr::Side, side: 8.0, back: 8.0, full: 0.5, bob: 2.2, sharp: true, ..PLAIN },
    Style { name: "crop_fade", fringe: Fr::Crop, side: 3.0, back: 4.6, full: 0.36, shaved: true, ..PLAIN },
    Style { name: "mohawk", fringe: Fr::Hawk, side: 1.0, back: 2.0, full: 0.1, shaved: true, hawk: true, ..PLAIN },
    Style { name: "half_shave", fringe: Fr::Swept, side: 7.4, back: 7.8, full: 0.72, half: true, locks: 4.6, ..PLAIN },
    Style { name: "wired_dreads", fringe: Fr::Locs, side: 5.0, back: 7.0, full: 0.55, locs: true, beads: true, shaved: true, ..PLAIN },
    Style { name: "plaits_ringed", fringe: Fr::Parted, side: 6.8, back: 7.6, full: 0.58, braid: Some(Plait::Twin), beads: true, ..PLAIN },
    Style { name: "miner_knot", fringe: Fr::Slick, side: 5.6, back: 7.0, full: 0.5, bun: Some(Bun::Back), ..PLAIN },
    Style { name: "neon_bob", fringe: Fr::Blunt, side: 8.0, back: 8.0, full: 0.66, bob: 2.6, sharp: true, dip: true, ..PLAIN },
    Style { name: "idol_tails", fringe: Fr::Blunt, side: 7.0, back: 7.4, full: 0.66, locks: 5.0, tail: Some(Tail::Twin), dip: true, ..PLAIN },
    Style { name: "wolf_cut", fringe: Fr::Messy, side: 7.8, back: 8.0, full: 0.86, curtain: 4.0, tufts: 3, flick: true, locks: 4.0, ..PLAIN },
    Style { name: "topknot", fringe: Fr::Slick, side: 4.0, back: 5.8, full: 0.4, shaved: true, bun: Some(Bun::Top), ..PLAIN },
    Style { name: "temple_loops", fringe: Fr::Parted, side: 7.2, back: 8.0, full: 0.6, loops: true, curtain: 9.0, ..PLAIN },
    Style { name: "elder_fall", fringe: Fr::Parted, side: 7.8, back: 8.0, full: 0.58, locks: 9.0, curtain: 12.0, beads: true, ..PLAIN },
];
/// The number of one of them.
pub fn named(n: &str) -> usize {
    STYLES.iter().position(|s| s.name == n).unwrap_or(0)
}
/// Which of them somebody wears. Whoever was combed before anybody counted them has the one that comes nearest.
pub fn style(h: &HairStyle, male: bool) -> usize {
    if (1..=STYLES.len()).contains(&(h.style as usize)) { return h.style as usize - 1; }
    let pick = |v: &[&str]| named(v[(h.seed >> 7) as usize % v.len()]);
    match (h.back, h.fringe) {
        (Back::Bald, _) => named("bald"), (Back::Shaved, _) => named("buzz"), (Back::Mohawk, _) => named("mohawk"),
        (Back::Topknot, _) => if male { named("topknot") } else { named("updo") },
        (Back::Short, _) if !male => named("pixie"),
        (Back::Short, Fringe::Swept) => named("side_part"), (Back::Short, Fringe::Curtain) => pick(&["shaggy", "swept"]), (Back::Short, Fringe::None) => pick(&["crew", "slick_back"]), (Back::Short, Fringe::Blunt) => named("crew"), (Back::Short, _) => named("messy"),
        (Back::Pixie, Fringe::None) if male => named("crop_fade"), (Back::Pixie, Fringe::Swept) if male => named("undercut"), (Back::Pixie, _) => if male { pick(&["crew", "messy", "swept"]) } else { named("pixie") },
        (Back::Curly, _) => if male { named("curly_top") } else { pick(&["short_waves", "court_curls"]) },
        (Back::Bob, Fringe::Blunt) => named("bob"), (Back::Bob, Fringe::Swept) => named("sleek_bob"), (Back::Bob, _) => named("short_waves"),
        (Back::Bun, Fringe::Wispy) => named("messy_bun"), (Back::Bun, Fringe::None) => named("bun_sticks"), (Back::Bun, _) => pick(&["bun", "updo"]),
        (Back::Braid, _) => named("braid"), (Back::Twin, Fringe::Blunt) => named("twin_tails"), (Back::Twin, _) => named("twin_braids"), (Back::HighTail, _) => named("high_ponytail"), (Back::Ponytail, _) => if male { named("long_tied") } else { named("ponytail") },
        (Back::Long, _) if male => named("long_loose"),
        (Back::Long, Fringe::Blunt) => if h.len > 0.6 { named("hime") } else { named("long_straight") }, (Back::Long, Fringe::Swept) => if h.len < 0.35 { named("layered") } else { named("long_waves") }, (Back::Long, _) => if h.len < 0.45 { named("shoulder") } else { named("long_straight") },
    }
}

/// How far down the head a hat comes, in squares from the crown; and whether it is one that hair is seen above.
pub fn cover(f: Form) -> (f32, bool) {
    match f {
        Form::Straw | Form::WideBrim | Form::Fedora | Form::TopHat => (1.6, false), Form::Cap => (2.4, false), Form::Beanie => (3.0, false), Form::Beret | Form::Tricorn => (1.8, false), Form::Helmet | Form::Hard => (2.6, false), Form::Kabuto => (3.6, false),
        Form::Bonnet | Form::Coif => (6.0, false), Form::HoodUp => (8.0, false),
        _ => (0.0, true),
    }
}

/// What colour a strand has, from its root to its tip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    pub hair: Tint,
    wave: f32,
    curl: bool,
    dye: Option<Tint>,
    seed: i32,
    rose: Tint,
    light: f32,
    even: f32,
}
/// How long the sheet of strands is, texels.
const LONG: i32 = 32;
impl Tone {
    fn new(hair: Tint, wave: f32, curl: bool, dye: Option<Tint>, seed: i32) -> Tone {
        let l = lum(hair);
        let rich = ((hair.max_element() - hair.min_element()) / 150.0).clamp(0.0, 1.0);
        Tone { hair, wave, curl, dye, seed, light: l, even: if l < 0.2 { 0.42 } else if l > 0.7 { 0.8 } else { 0.9 }, rose: mix(ramp(hair, -0.32), if l > 0.5 { tint(206.0, 108.0, 104.0) } else { tint(176.0, 58.0, 70.0) }, 0.04 + rich * 0.3) }
    }
    /// A patch is a square wide and one or two long, as on a skin; every fourth or so catches the light or loses it. A band of light below the crown; rose in the shade and at the ends.
    pub fn at(&self, x: i32, y: f32, long: i32) -> Tint {
        let (s, t, yi) = (self.seed, (y / long as f32).clamp(0.0, 1.0), y as i32);
        let xx = x + if self.wave > 0.0 { ((y * 0.42).sin() * 1.3 * self.wave).round() as i32 } else { 0 };
        let mut k = if self.curl { patch(xx, yi, s, 2, 2) * 0.24 + if (x * 2 + yi).rem_euclid(5) == 0 { 0.08 } else { 0.0 } } else { patch(xx, yi, s, 2, 4) * 0.13 + patch(xx + 50, yi, s + 1, 2, 2) * 0.07 };
        k = k * self.even + if t < 0.05 { -0.06 } else if t < 0.3 { 0.08 + if t > 0.1 && t < 0.22 && patch(xx, 3, s + 7, 2, 9) > -0.6 { 0.2 } else { 0.0 } } else if t < 0.6 { 0.0 } else { -0.06 - (t - 0.6) * 0.2 };
        if self.light < 0.2 && t > 0.1 && t < 0.26 && patch(xx, 5, s + 3, 2, 9) > -0.3 { k += 0.14; }
        let mut c = ramp(self.hair, k);
        if t > 0.4 { c = mix(c, self.rose, ((t - 0.4) * 1.1).clamp(0.0, 1.0) * if patch(xx, yi, s + 9, 2, 4) > 0.0 { 0.95 } else { 0.3 }); }
        if let Some(d) = self.dye.filter(|_| t > 0.42) { c = mix(c, ramp(d, k * 0.8), ((t - 0.42) * 3.4).clamp(0.0, 1.0)); }
        c
    }
}

/// The hair's own edge on the skin of a face: behind the fringe the brow is in hair, and not bare.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub tone: Tone,
    deep: f32,
    fr: Fr,
    low: bool,
    shaved: bool,
}
impl Edge {
    /// How far down it comes in that column of the face, texels; and does the skin show through it?
    pub fn at(&self, x: i32, n: i32) -> (i32, bool) {
        let off = (x as f32 + 2.0 - 32.0).abs();
        let m = off / 32.0;
        let raw = if self.fr == Fr::Recede { 2.0 + if m > 0.72 { 6.0 } else { 0.0 } } else {
            self.deep + m.powf(2.4) * if self.low { 24.0 } else { 12.0 } - if self.fr == Fr::Parted { (8.0 - off).max(0.0) * 0.8 } else { 0.0 } + (noise(x >> 2, 3, n) - 0.4) * 7.0 - if self.shaved { 3.0 } else { 0.0 }
        };
        ((raw / 4.0).round() as i32 * 4, matches!(self.fr, Fr::Edge | Fr::Recede))
    }
}

/// What the hair of somebody is, before it is combed.
struct Had { st: &'static Style, tone: Tone, hc: Tint, coil: bool, curl: bool, wave: f32 }
fn had(p: &PersonLook) -> Had {
    let st = &STYLES[style(&p.hair, p.pheno.male)];
    let own = p.pheno.curl;
    let (curl, coil) = (own > 0.70, own > 0.88);
    let wave = if st.wave > 0.0 { st.wave } else if own > 0.46 && !curl { 0.6 } else { 0.0 };
    let hc = of(p.hair.dye.unwrap_or_else(|| crate::body::tone::hair(&p.pheno, p.cond.age)));
    let seed = (p.hair.seed % 99_991) as i32;
    let dip = st.dip.then(|| [tint(238.0, 92.0, 168.0), tint(92.0, 214.0, 236.0), tint(168.0, 112.0, 240.0), tint(120.0, 236.0, 170.0)][seed as usize % 4]);
    Had { st, tone: Tone::new(hc, wave, curl, dip, seed + 41), hc, coil, curl, wave }
}
/// Where hair begins on their brow, for whoever paints the face.
pub fn edge(p: &PersonLook) -> Option<Edge> {
    let h = had(p);
    if h.st.bald { return None; }
    let deep = match h.st.fringe { Fr::Blunt | Fr::Curls | Fr::Crop | Fr::Edge => 14.0, Fr::Swept | Fr::Side | Fr::Locs => 12.0, Fr::Parted | Fr::Rolls | Fr::Slick => 9.0, Fr::Wispy | Fr::Waves => 11.0, Fr::Messy | Fr::SideM => 13.0, Fr::Recede => 3.0, Fr::Hawk => return None };
    Some(Edge { tone: h.tone, deep, fr: h.st.fringe, low: h.st.side > 6.0, shaved: h.st.shaved })
}

/// Everything that is known while somebody is combed.
struct Comb {
    st: &'static Style,
    tone: Tone,
    hc: Tint,
    r: Rng,
    /// how far a hat comes down, is what is above that hidden, and is all of it in a hood
    cover: f32,
    capped: bool,
    hood: bool,
    curl: bool,
    coil: bool,
    wave: f32,
    /// how full it is; which way it is parted; how long it is, 1 being what is usual
    v: f32,
    m: f32,
    long: f32,
    seed: i32,
    grow: f32,
    head: f32,
    sheet: Rect,
    rag: Rect,
}
impl Comb {
    fn f(&mut self) -> f32 {
        self.r.f32()
    }
    /// The sides of a piece, cut from the sheet of strands: so far across it and so far down it, in squares; `ragged`: its end is.
    fn cut(&self, w: f32, h: f32, d: f32, x0: f32, y0: f32, ragged: bool) -> Faces {
        let s = if ragged { self.rag } else { self.sheet };
        let (ww, dd, hh) = (w.min(s[2]), d.min(s[2]), h.min(s[3]));
        let at = |v: f32, n: f32| s[0] + v.rem_euclid(s[2]).round().min(s[2] - n);
        let y = if ragged { s[1] + s[3] - hh } else { s[1] + y0.max(0.0).min((s[3] - hh).max(0.0)) };
        let end = |o: f32, y: f32, dd: f32| Some([at(x0 + o, ww), self.sheet[1] + y, ww, dd]);
        [Some([at(x0 + 2.0, dd), y, dd, hh]), Some([at(x0, ww), y, ww, hh]), Some([at(x0 + 5.0, dd), y, dd, hh]), Some([at(x0 + 3.0, ww), y, ww, hh]), end(1.0, 5.5, dd.min(3.0)), end(2.0, 13.0, dd.min(2.5))]
    }
}

/// A row of blocks through points.
#[derive(Clone, Copy)]
struct Fall { on: J, t: f32, out: Option<Vec3>, x0: Option<f32>, y0: f32, rag: bool, sh: f32, m: f32, lean: f32, point: bool }
const FALL: Fall = Fall { on: J::Head, t: 1.05, out: None, x0: None, y0: 0.6, rag: true, sh: 1.0, m: 1.0, lean: 0.6, point: false };
/// One block of it that faces forward.
#[derive(Clone, Copy)]
struct Slab { x0: Option<f32>, y0: Option<f32>, rag: bool, tip: f32 }
const SLAB: Slab = Slab { x0: None, y0: None, rag: false, tip: 0.0 };
/// A row of blocks that hangs.
#[derive(Clone, Copy)]
struct Hung<'a> { at: Vec3, w: f32, t: f32, len: f32, n: usize, prof: &'a [f32], keep: u8, stiff: f32, plait: bool, rag: bool, back: bool, x0: Option<f32> }
const HUNG: Hung = Hung { at: Vec3::ZERO, w: 1.0, t: 1.0, len: 4.0, n: 3, prof: &[1.0, 1.05, 0.95, 0.6], keep: keep::HEAD | keep::BACK, stiff: 0.1, plait: false, rag: true, back: true, x0: None };

const fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

impl Comb {
    #[allow(clippy::too_many_arguments)]
    fn slab(&mut self, k: &mut Maker, at: Vec3, size: Vec3, tilt: f32, sh: f32, o: Slab) {
        let x0 = match o.x0 { Some(x) => x, None => self.f() * 9.0 };
        let f = self.cut(size.x, size.y, size.z, x0, o.y0.unwrap_or((8.6 - at.y).clamp(0.0, 8.0) * 1.25), o.rag && size.y <= 3.5);
        k.piece(J::Head, at, size, &f, Set { rot: [o.tip * -0.0175, 0.0, tilt * 0.01745], sh, ..Set::default() });
    }
    /// Each on its own place along the line, turned part of the way to it. Points: where, and how wide.
    fn fall(&mut self, k: &mut Maker, pts: &[[f32; 4]], o: Fall) {
        let x0 = match o.x0 { Some(x) => x, None => self.f() * 9.0 };
        let bend = self.wave * 0.3 + if self.curl { 0.36 } else { 0.0 };
        let p: Vec<(Vec3, f32)> = pts.iter().enumerate().map(|(i, p)| (v3((p[0] + if i == 0 { 0.0 } else if i % 2 == 1 { bend } else { -bend }) * o.m, p[1], p[2]), p[3])).collect();
        let n = p.len() - 1;
        let mut y = o.y0;
        for i in 0..n {
            let ((a, wa), (b, wb)) = (p[i], p[i + 1]);
            let l = (a - b).length();
            if l < 0.05 { continue; }
            let line = (a - b) / l;
            let up = if line.y.abs() > 0.5 { v3(line.x * o.lean, line.y, line.z * o.lean).normalize() } else { line };
            let (mid, last, long) = ((a + b) * 0.5, i == n - 1, l * line.dot(up).max(0.75));
            let out = o.out.map_or(v3(mid.x * 0.22, 0.12, mid.z * 0.22), |v| v3(v.x * o.m, v.y, v.z));
            let out = (out - up * out.dot(up)).try_normalize().unwrap_or(Vec3::NEG_Z);
            let x = up.cross(-out).normalize_or(Vec3::X);
            let turn = Quat::from_mat3(&Mat3::from_cols(x, up, x.cross(up)));
            let over = if i > 0 { 0.4 } else { 0.1 };
            let w = if last && n > 1 { lerp(wa, wb, 0.45) } else { wa.max(wb * 0.94) };
            let f = self.cut(w, long, o.t, x0 + i as f32 * 0.5, y, last && o.rag && long < 3.4 && w > 0.7);
            y += long;
            k.piece(o.on, mid + up * over * 0.5, v3(w, long + over, o.t * (1.0 - i as f32 * 0.05)), &f, Set { turn: Some(turn), taper: if o.point && last { [0.4, 0.7] } else { [1.0; 2] }, sh: o.sh * if i > 0 { 1.0 } else { 0.98 }, ..Set::default() });
        }
    }
    fn hang(&mut self, k: &mut Maker, a: Hung) -> Vec<J> {
        let l = a.len / a.n as f32;
        let how = Hang { stiff: a.stiff, drag: 0.07, keep: a.keep, thick: a.t * 0.42, back: a.back, ..Hang::default() };
        let b = k.strand(J::Head, a.at, &vec![v3(0.0, -l, 0.0); a.n], how);
        let x0 = match a.x0 { Some(x) => x, None => self.f() * 9.0 };
        let wide = |f: f32| { let q = f * (a.prof.len() - 1) as f32; let i = (q as usize).min(a.prof.len() - 2); a.w * lerp(a.prof[i], a.prof[i + 1], q - i as f32) };
        for (i, j) in b.iter().enumerate() {
            let (w0, w1, last, odd) = (wide(i as f32 / a.n as f32), wide((i + 1) as f32 / a.n as f32), i == a.n - 1, i % 2 == 1);
            let s = if odd { 1.0 } else { -1.0 };
            if a.plait {
                // plaited: each block turned against the last, waisted between them
                let f = self.cut(w0, l, a.t, x0 + i as f32, 2.0 + i as f32 * 1.5, false);
                k.piece(*j, v3(0.0, -l * 0.5, 0.0), v3(w0 * 1.04, l * 0.98, a.t * (w0 / a.w)), &f, Set { rot: [0.0, s * 0.2, s * 0.17], taper: [0.7, 0.78], ..Set::default() });
                let f = self.cut(w0 * 0.7, l * 0.6, a.t * 0.7, x0 + 3.0 + i as f32, 5.0, false);
                k.piece(*j, v3(0.0, -l * 0.92, 0.0), v3(w0 * 0.74, l * 0.5, a.t * 0.74), &f, Set { rot: [0.0, 0.78, 0.0], sh: 0.86, ..Set::default() });
                continue;
            }
            let over = if i > 0 { 0.28 } else { 0.1 };
            let f = self.cut(w0, l, a.t, x0, 1.5 + i as f32 * l, last && a.rag && l < 3.4);
            k.piece(*j, v3(s * 0.08 * a.w, -l * 0.5 + over * 0.5, 0.0), v3(lerp(w0, w1, if last { 0.4 } else { 0.2 }), l + over, a.t * lerp(1.0, 0.78, i as f32 / a.n as f32)), &f, Set { sh: if i > 0 { 1.0 } else { 0.94 }, ..Set::default() });
            if self.wave > 0.0 || self.curl {
                let f = self.cut(w0 * 0.5, l * 0.7, a.t * 0.6, x0 + 4.0, 4.0 + i as f32, false);
                k.piece(*j, v3(s * w0 * 0.36, -l * 0.5, 0.12), v3(w0 * 0.5, l * 0.74, a.t * 0.95), &f, Set { rot: [0.0, 0.0, s * 0.2], ..Set::default() });
            }
        }
        b
    }
    fn tie(&self, k: usize) -> Tint {
        const TIE: [Tint; 7] = [tint(200.0, 58.0, 78.0), tint(46.0, 44.0, 54.0), tint(228.0, 196.0, 78.0), tint(86.0, 138.0, 214.0), tint(70.0, 138.0, 96.0), tint(232.0, 228.0, 218.0), tint(150.0, 82.0, 150.0)];
        TIE[(self.seed as usize + k) % 7]
    }
    fn bead(&self) -> Tint {
        [GOLD, tint(178.0, 60.0, 52.0), tint(82.0, 146.0, 150.0), tint(226.0, 220.0, 204.0)][self.seed as usize % 4]
    }
}
fn ring(k: &mut Maker, on: J, y: f32, w: f32, d: f32, c: Tint, h: f32, gloss: f32) {
    k.block(on, v3(0.0, y, 0.0), v3(w, h, d), Hard { gloss, ..Hard::new(c) }, Set::default());
}

/// Comb them.
pub fn build(k: &mut Maker) {
    let p = k.look;
    let h = had(p);
    let st = h.st;
    let hat = p.outfit.get(Slot::Hat).map(|g| cover(g.def().form));
    let (cover, light) = hat.unwrap_or((0.0, true));
    let mut r = Rng::new((k.seed + 41) as u64);
    let (_, grow) = (r.f32(), k.m().grow);
    let (Some(sheet), Some(rag)) = (k.s.rect(9.0, 16.0), k.s.rect(9.0, 3.5)) else { return };
    let tone = h.tone;
    k.s.fill(sheet, |t| Some(tone.at(t.fx, t.fy as f32, LONG)));
    k.s.fill(rag, |t| { let d = [0, 1, 0, 2, 1, 3][(noise(t.fx >> 1, 3, tone.seed + 2) * 6.0) as usize % 6]; (t.fy < t.fh - d).then(|| tone.at(t.fx, (LONG - t.fh + t.fy) as f32, LONG)) });
    let thick = 0.5 * p.hair.volume + 0.5 * p.pheno.hair_thick;
    let v = st.full * if h.curl && !st.shaved { if h.coil { 1.75 } else { 1.3 } } else { 1.0 } * (0.72 + thick * 0.56) * lerp(0.9, 1.0, grow);
    let mut c = Comb {
        st, tone, hc: h.hc, r, cover, capped: hat.is_some() && !light, hood: cover > 5.0, curl: h.curl, coil: h.coil, wave: h.wave, v, m: if p.hair.part < 0.0 { -1.0 } else { 1.0 }, long: lerp(0.78, 1.22, p.hair.len), seed: (p.hair.seed % 9973) as i32, grow, head: k.m().head_w * 0.5, sheet, rag,
    };
    beard(k, &mut c);
    if st.bald {
        let head = k.s.plots.head;
        let s = &mut k.s;
        Sheet::side(&head, false, Side::Top, None, |t| if noise(t.fx, t.fy, 3) < 0.06 { s.lit(t.x, t.y, 0.3) });
        return ears(k, &c, 9.0);
    }
    (k.head.cover, k.head.volume) = (cover, v);
    scalp(k, &c);
    cap(k, &mut c);
    ears(k, &c, st.side);
    // (of whoever has a hood up one sees what comes out from under the rim of it)
    if c.hood { let was = (c.cover, c.capped); (c.cover, c.capped) = (1.1, true); fringe(k, &mut c); (c.cover, c.capped) = was; } else { fringe(k, &mut c); }
    if st.locks > 0.0 && !c.hood && (p.hair.locks || st.locks > 4.0) { sidelocks(k, &mut c); }
    if st.curtain > 0.0 { curtain(k, &mut c); }
    if st.bob > 0.0 { bob(k, &mut c); }
    if let Some(t) = st.tail { tails(k, &mut c, t); }
    if let Some(b) = st.braid { braids(k, &mut c, b); }
    if st.locs { locs(k, &mut c); }
    if st.ringlets { ringlets(k, &mut c); }
    if st.loops { loops(k, &mut c); }
    if let Some(b) = st.bun { buns(k, &mut c, b); }
    if c.capped { return; }
    if st.crown { crown(k, &mut c); }
    if st.hawk { hawk(k, &mut c); }
    if st.tufts > 0 { tufts(k, &mut c, st.tufts); }
    if st.curls > 0 || c.curl && !st.shaved && st.bun.is_none() { curls(k, &mut c, if st.curls > 0 { st.curls } else { 8 }); }
    const LIES: [&str; 11] = ["buzz", "crew", "receding", "slick_back", "mohawk", "topknot", "crop_fade", "elder_fall", "updo", "long_tied", "warrior_braid"];
    if p.hair.ahoge && grow > 0.4 && !c.curl && !LIES.contains(&st.name) { ahoge(k, &mut c); }
}

/// Under the cap the skin is hair-coloured too, so no scalp shows between the falls; a shave is only a shadow on it.
fn scalp(k: &mut Maker, c: &Comb) {
    let (st, head, s) = (c.st, k.s.plots.head, &mut k.s);
    let thin = matches!(st.fringe, Fr::Edge | Fr::Recede);
    let mut put = |t: Tx, a: f32| s.tint(t.x, t.y, ramp(c.tone.at(t.fx, t.fy as f32, LONG), -0.12), a);
    Sheet::side(&head, false, Side::Top, None, |t| put(t, if st.fringe == Fr::Recede && t.fy > 9 { 0.35 } else if thin { 0.8 } else if st.fringe == Fr::Hawk { 0.3 } else { 1.0 }));
    for f in [Side::Right, Side::Left, Side::Back] {
        Sheet::side(&head, false, f, None, |t| {
            let u = match f { Side::Back => 9, Side::Right => 15 - t.fx, _ => t.fx };
            let rows = (if f == Side::Back { st.back } else { st.side }) * 2.0 - if u < 2 && st.side < 6.0 { 2.0 } else { 0.0 };
            if (t.fy as f32) < rows { put(t, if thin { 0.8 } else { 1.0 }) } else if st.shaved && t.fy < 12 { put(t, 0.32 - (t.fy as f32 - rows) * 0.018) }
        });
    }
}

fn cap(k: &mut Maker, c: &mut Comb) {
    let (st, o, v, seed, tone) = (c.st, k.s.plots.head, c.v, c.seed, c.tone);
    if st.fringe == Fr::Hawk { return; }
    let rag = |n: i32| [0.0, 1.0, 0.0, 2.0, 1.0][(noise(n >> 1, 2, seed) * 5.0) as usize % 5];
    let under = c.cover * 2.0;
    let s = &mut k.s;
    if st.fringe == Fr::Edge {
        for f in [Side::Top, Side::Right, Side::Left, Side::Back] {
            Sheet::side(&o, true, f, None, |t| {
                let lim = if f == Side::Top { 99.0 } else { (if f == Side::Back { st.back } else { st.side }) * 2.0 - if f != Side::Back && (if f == Side::Right { 15 - t.fx } else { t.fx }) < 2 { 2.0 } else { 0.0 } };
                let y = t.fy as f32;
                if y < lim && y >= under { s.set(t.x, t.y, ramp(c.hc, (noise(t.fx, t.fy, seed) - 0.5) * 0.26)); }
            });
        }
    } else {
        // lit on the crown and round it, rose towards the nape, the parting a line of shade
        if !c.capped {
            Sheet::side(&o, true, Side::Top, None, |t| {
                let m = (t.fx as f32 - 7.5).abs();
                if st.fringe == Fr::Recede && t.fy > 8 && m < 5.0 { return; }
                s.set(t.x, t.y, ramp(tone.at(t.fx, (4 + (t.fy >> 2)) as f32, LONG), 0.05 - if t.fy < 4 { 0.05 } else { 0.0 } - if st.fringe == Fr::Parted && m < 0.6 { 0.4 } else { 0.0 }));
            });
        }
        for f in [Side::Right, Side::Left] {
            Sheet::side(&o, true, f, None, |t| {
                let (u, y) = (if f == Side::Right { 15 - t.fx } else { t.fx }, t.fy as f32);
                if y < under { return; }
                let mut lim = if st.half && (f == Side::Left) == (c.m > 0.0) { 3.0 } else { st.side * 2.0 - if t.fy > 2 { rag(u + if f == Side::Left { 30 } else { 0 }) } else { 0.0 } };
                if st.side < 6.0 { if u < 3 { lim += 2.0 } else if u < 9 { lim = lim.min(7.4) } else { lim += 1.0 } }
                if y < lim { s.set(t.x, t.y, ramp(tone.at(t.fx + 7, y * 1.5 + 1.0, 32), 0.02 - if y > lim - 2.0 { 0.08 } else { 0.0 })); }
            });
        }
        Sheet::side(&o, true, Side::Back, None, |t| { let y = t.fy as f32; if y >= under && y < st.back * 2.0 - rag(t.fx + 60) { s.set(t.x, t.y, ramp(tone.at(t.fx + 3, y * 1.6 + 1.0, 32), if t.fy < 3 { 0.08 } else { 0.0 } - if t.fy > 12 { 0.06 } else { 0.0 })); } });
        let first = match st.fringe { Fr::Recede => 0, Fr::Slick => 1, _ => 3 };
        Sheet::side(&o, true, Side::Front, None, |t| if t.fy as f32 >= under && t.fy < first { s.set(t.x, t.y, ramp(tone.at(t.fx, 2.0, LONG), -0.1)) });
    }
    // a box with a little more to it than the skull, fullest at the back of the crown, drawn in at the nape
    let (hw, g, bk) = (c.head, 0.1 + v * 0.46, 4.1 + v * 0.95);
    let q = |r: f32, y: f32, gx: f32, b: f32, sh: f32, f: f32| Ring::new(r, y, (hw + gx) * 2.0, -f, b, J::Head.w()).dark(sh);
    let rows = st.back;
    let mut list = if c.capped { vec![q(c.cover, 8.0 - c.cover, g * 0.8, bk - 0.2, 1.0, 4.1)] } else { vec![q(0.0, 8.1 + v * 0.62, g * 0.8, bk - 0.14, 1.0, 4.0), q(1.0, 7.0 + v * 0.4, g, bk, 1.0, 4.1)] };
    if rows > 5.2 && c.cover < 4.0 { list.push(q(5.0, 3.0, g, bk + 0.05, 1.0, 4.1)); }
    if rows > 6.8 && c.cover < 6.0 { list.push(q(6.6, 1.4, g * 0.86, bk - 0.25, 0.96, 4.1)); }
    let a = list[list.len() - 1];
    if rows > a.r + 0.1 { list.push(q(rows, 8.0 - rows, (a.w * 0.5 - hw) * 0.8, a.b - if rows > 6.8 { 0.45 } else { 0.1 }, 0.92, 4.1)); }
    if c.cover < rows { k.loft(&Loft { top: !c.capped, ..Loft::new(J::Head, &list, Skin::Plot(o, true)) }); }
    // drawn together at the nape: a block at either corner, the gathered middle between them
    if rows > 7.4 && v > 0.4 && st.bob == 0.0 && st.curtain == 0.0 && !c.hood {
        for q in [1.0, -1.0] { c.slab(k, v3(q * (hw + g - 1.35), 1.75, bk - 0.1), v3(2.5, 1.7, 0.9), 0.0, 0.93, Slab { y0: Some(9.0), ..SLAB }); }
        c.slab(k, v3(0.0, 2.0, bk - 0.05), v3(2.7, 1.3, 0.8), 0.0, 1.0, Slab { y0: Some(4.0), ..SLAB });
    }
}

/// An ear shows below hair that is cut short of it.
fn ears(k: &mut Maker, c: &Comb, side: f32) {
    if side >= 6.0 || c.hood { return; }
    let g = (k.look.pheno.ear * 0.62).clamp(-1.5, 1.5);
    let (sk, w, h, x) = (ramp(k.skin, -0.02), 0.4 + g * 0.1, 1.5 + g * 0.24, c.head);
    let warm = ramp(k.warm, -0.16);
    for s in [-1.0, 1.0] {
        k.block(J::Head, v3(s * (x + w * 0.5 - 0.06), 2.75, 0.35), v3(w, h, 0.95), Hard { gloss: 0.05, ..Hard::new(sk) }, Set { taper: [0.9, 0.7], rot: [0.0, s * -0.12, 0.0], ..Set::default() });
        k.block(J::Head, v3(s * (x + w - 0.04), 2.7, 0.3), v3(0.05, h * 0.55, 0.42), Hard { gloss: 0.0, ..Hard::new(warm) }, Set { rot: [0.0, s * -0.12, 0.0], ..Set::default() });
    }
}

/// How one side of a fringe is laid. (Across to the left of the picture, up from the chin, forward is below nought; what lies deeper has less light.)
struct Laying { g: f32, lid: f32, bend: f32, n: i32 }
impl Laying {
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, k: &mut Maker, c: &mut Comb, [x, mut y, mut z]: [f32; 3], [w, mut h, t]: [f32; 3], tilt: f32, sh: f32, rag: bool, more: Slab) {
        self.n += 1;
        y += if y > 7.0 { (self.g - 0.72) * 0.9 } else if y > 5.0 { (self.g - 0.72) * 0.35 } else { 0.0 };
        if c.capped {
            // under a hat only what is below its brim
            let top = y + h * 0.5;
            if y - h * 0.5 > self.lid - 0.5 { return; }
            if top > self.lid { h -= top - self.lid; y -= (top - self.lid) * 0.5; }
            z = z.min(-4.15 - t * 0.5);
        }
        let bent = if y < 7.0 { if self.n % 2 == 1 { self.bend } else { -self.bend } } else { 0.0 };
        let tip = if more.tip >= 0.0 { if y < 7.0 { 5.0 } else { 0.0 } } else { 0.0 };
        c.slab(k, v3((x + bent) * c.m, y, z - (self.g - 0.72) * 0.3), v3(w, h, t), tilt * c.m, sh, Slab { rag, tip, ..more });
    }
}
const LEVEL: Slab = Slab { tip: -1.0, ..SLAB };

fn fringe(k: &mut Maker, c: &mut Comb) {
    let st = c.st;
    let g = c.v.clamp(0.2, 1.1);
    let mut l = Laying { g, lid: if c.capped { 8.1 - c.cover } else { 99.0 }, bend: c.wave * 0.28 + if c.curl { 0.34 } else { 0.0 }, n: 0 };
    let both = [1.0f32, -1.0];
    macro_rules! s {
        ($at:expr, $size:expr, $tilt:expr, $sh:expr) => { l.put(k, c, $at, $size, $tilt, $sh, false, SLAB) };
        ($at:expr, $size:expr, $tilt:expr, $sh:expr, rag) => { l.put(k, c, $at, $size, $tilt, $sh, true, SLAB) };
        ($at:expr, $size:expr, $tilt:expr, $sh:expr, $o:expr) => { l.put(k, c, $at, $size, $tilt, $sh, false, $o) };
    }
    // the temples: blocks a step further out each, down to the cheek, in the shade of what lies over them
    macro_rules! temple {
        ($s:expr, $low:expr) => {{
            let q: f32 = $s;
            s!([q * 3.45, 7.35, -3.4], [1.8, 1.4, 2.2], 0.0, 0.76);
            s!([q * 3.72, 5.6, -3.7], [2.4, 2.35, 2.4], 0.0, 0.72);
            s!([q * 4.32, 3.78, -3.8], [1.75, 1.5, 2.2], 0.0, 0.74);
            if $low { s!([q * 4.42, 2.4, -3.8], [1.1, 1.6, 2.0], 0.0, 0.72, rag); }
        }};
    }
    match st.fringe {
        Fr::Swept => {
            // the long bang from the parting down past one eye: broad, drawn in, and broad again where it ends; the temples behind it; on the other side a short one that leans away over the
            // dark of the parting; and a strand that has come loose
            temple!(1.0, true);
            s!([0.55, 8.2, -4.0], [2.55, 2.5, 2.6], 28.0, 1.0); s!([2.3, 8.0, -3.8], [0.95, 1.2, 2.0], 28.0, 0.94); s!([2.2, 6.85, -4.75], [1.1, 2.3, 1.1], 12.0, 1.0); s!([1.6, 6.35, -5.0], [1.95, 2.5, 1.2], 28.0, 1.0); s!([2.15, 4.95, -5.25], [1.45, 1.9, 1.05], 29.0, 1.0); s!([3.12, 3.35, -5.45], [1.75, 2.6, 1.0], 38.0, 1.0, rag);
            s!([-2.8, 7.6, -4.65], [2.2, 2.35, 1.7], -27.0, 1.0); s!([-2.0, 6.6, -4.1], [3.0, 2.6, 0.7], 0.0, 0.7); s!([-4.0, 5.9, -4.0], [1.35, 2.3, 2.3], 0.0, 0.8); s!([-4.32, 4.2, -4.0], [1.65, 1.45, 2.2], 0.0, 0.78); s!([-4.6, 2.88, -4.0], [1.5, 1.5, 2.1], 0.0, 0.76, rag); s!([0.15, 5.7, -4.45], [0.85, 1.8, 0.4], 6.0, 0.96);
        }
        Fr::Parted => {
            for q in both { temple!(q, true); s!([q * 1.25, 8.2, -4.1], [2.5, 1.9, 2.5], q * 20.0, 1.0); s!([q * 2.35, 6.65, -5.05], [2.2, 2.4, 1.15], q * 27.0, 1.0); s!([q * 3.4, 4.85, -5.25], [1.8, 2.2, 1.05], q * 24.0, 1.0, rag); }
            s!([-0.35, 6.5, -4.6], [0.6, 1.5, 0.35], -9.0, 0.95);
        }
        Fr::Blunt => {
            for q in both { temple!(q, true); }
            for i in -2..3i32 {
                let (d, f) = (i.abs() as f32, i as f32);
                let o = if i.abs() % 2 == 1 { 0.16 } else { 0.0 };
                s!([f * 1.62, 8.25, -3.9], [1.72, 1.9, 2.8], f * 3.0, 1.0 - o * 0.4);
                let j = (c.f() - 0.5) * 0.3;
                s!([f * 1.7, 5.85 - d * 0.08, -4.95 - o], [1.74, 3.2 + j, 1.1], f * 2.0, 1.0 - o * 0.4, rag);
            }
        }
        Fr::Wispy => {
            for q in both { temple!(q, true); }
            for [x, y, w, h, t] in [[2.45, 6.1, 1.8, 3.0, 10.0], [0.85, 6.5, 1.35, 2.5, 4.0], [-0.7, 6.7, 1.2, 2.1, -4.0], [-2.35, 6.1, 1.8, 3.0, -10.0]] {
                s!([x * 0.92, 8.25, -3.9], [w + 0.2, 1.8, 2.7], t * 0.4, 1.0);
                let j = (c.f() - 0.5) * 0.4;
                s!([x, y, -4.95], [w, h + j, 1.0], t, 1.0, rag);
            }
        }
        Fr::Side | Fr::Waves => {
            temple!(1.0, true); temple!(-1.0, false);
            s!([-2.35, 8.3, -4.0], [2.5, 1.8, 2.6], 12.0, 1.0); s!([-0.35, 7.75, -4.85], [2.7, 2.0, 1.4], 22.0, 1.0); s!([1.45, 6.5, -5.15], [2.5, 2.3, 1.15], 30.0, 1.0); s!([2.95, 4.9, -5.35], [2.0, 2.3, 1.05], 33.0, 1.0); s!([3.85, 3.5, -5.2], [1.5, 1.9, 1.0], 30.0, 0.98, rag);
            s!([-3.55, 6.6, -4.75], [1.6, 2.4, 1.3], -8.0, 0.95); s!([-3.95, 4.7, -4.75], [1.3, 2.0, 1.2], -4.0, 0.92, rag);
        }
        Fr::Rolls => {
            for i in -2..3i32 { s!([i as f32 * 1.6, 8.0, -3.9], [1.7, 1.9, 1.7], 0.0, if i % 2 != 0 { 0.98 } else { 1.0 }); }
            for q in both { s!([q * 4.1, 5.6, -4.1], [0.8, 2.6, 0.8], q * 6.0, 0.95, rag); }
            if !c.capped { for q in both {
                let f = c.cut(3.0, 2.0, 2.5, 1.0, 3.0, false);
                let set = Set { rot: [0.12, q * 0.12, q * 0.22], ..Set::default() };
                k.piece(J::Head, v3(q * 2.25, 9.0 + g * 0.7, -2.7), v3(3.2, 2.1, 2.6), &f, set);
                k.block(J::Head, v3(q * 2.25, 9.0 + g * 0.7, -4.06), v3(1.5, 1.0, 0.3), Hard { gloss: 0.0, ..Hard::new(ramp(c.hc, -0.5)) }, set);
            } }
        }
        Fr::Slick => if !c.capped {
            for i in -2..3i32 {
                let (f, h) = (i as f32, if i.abs() % 2 == 1 { 0.16 } else { 0.0 });
                s!([f * 1.62, 8.05 + h, -3.8], [1.7, 1.7, 1.6], 0.0, 1.0 - h * 0.3, Slab { y0: Some(1.5), ..SLAB });
                let q = c.cut(1.7, 0.7, 6.4, f + 3.0, 2.0, false);
                k.piece(J::Head, v3(f * 1.66, 8.55 + g * 0.72 + h, -0.4), v3(1.72, 0.7, 6.4), &q, Set { sh: 1.0 - h * 0.3, ..Set::default() });
            }
        },
        Fr::Crop => {
            for i in 0..6 { let (x, o) = ((i as f32 - 2.5) * 1.36, (i % 2) as f32); let j = (c.f() - 0.5) * 12.0; s!([x, 7.7 + o * 0.16, -4.05], [1.4, 2.1 + o * 0.4, 1.5], j, if i % 2 == 1 { 1.0 } else { 0.96 }, LEVEL); }
            s!([0.0, 8.35, -2.2], [7.6, 0.9, 4.4], 0.0, 1.0, LEVEL);
        }
        Fr::SideM => {
            s!([-2.9, 8.35, -3.4], [2.0, 1.5, 2.4], -12.0, 0.98); s!([-0.7, 8.75, -3.9], [2.7, 1.6, 2.6], 5.0, 1.0); s!([1.75, 8.45, -4.1], [2.6, 1.7, 2.4], 16.0, 1.0); s!([3.3, 7.45, -4.2], [1.8, 1.7, 1.6], 24.0, 1.0); s!([3.95, 6.3, -4.1], [1.1, 1.5, 1.3], 12.0, 0.94, rag);
            s!([-3.8, 7.0, -3.9], [1.0, 1.8, 1.2], -4.0, 0.92); s!([-1.2, 7.3, -4.4], [3.2, 1.5, 0.7], 8.0, 0.86); s!([1.5, 7.1, -4.5], [2.8, 1.4, 0.8], 16.0, 0.92); s!([0.6, 9.05, -1.4], [5.6, 0.8, 3.4], 4.0, 1.0, LEVEL);
        }
        Fr::Messy => {
            for q in both { temple!(q, st.side > 6.0); }
            for i in 0..6 {
                let (x, o) = ((i as f32 - 2.5) * 1.42, i % 2 == 1);
                let q = if o { 9.0 } else { -9.0 } + (c.f() - 0.5) * 16.0;
                s!([x * 0.94, 8.4, -3.9], [1.7, 1.9, 2.6], q * 0.5, 1.0);
                let j = (c.f() - 0.5) * 0.6;
                s!([x + q * 0.02, 6.55 + j, -4.95 - if o { 0.3 } else { 0.0 }], [1.6, 2.6, 1.05], q, if o { 1.0 } else { 0.98 }, rag);
            }
        }
        Fr::Curls => for i in 0..8 {
            let (x, q) = ((i as f32 - 3.5) * 1.14, 1.6 + c.f() * 0.7);
            let f = c.cut(q, q, q, i as f32, (3 + i % 3) as f32, false);
            let (a, b, d, e) = (c.f() - 0.5, c.f() - 0.5, c.f() - 0.5, c.f() - 0.5);
            k.piece(J::Head, v3(x, 7.7 + g * 0.6 + a * 0.8, -4.4 - (i % 2) as f32 * 0.4), Vec3::splat(q), &f, Set { rot: [b * 0.6, d * 0.6, e * 0.8], sh: if i % 2 == 1 { 1.0 } else { 0.96 }, ..Set::default() });
        },
        Fr::Locs => {
            for q in both { temple!(q, false); }
            for i in 0..6 { let (x, q) = ((i as f32 - 2.5) * 1.5, 2.3 + c.f()); s!([x, 8.2, -3.95], [1.05, 1.9, 2.6], 0.0, 1.0); s!([x * 1.05, 6.9 - q * 0.4, -4.95], [1.0, q + 1.2, 1.0], x * 2.0, if i % 2 == 1 { 1.0 } else { 0.94 }); }
        }
        Fr::Recede => for q in both { s!([q * 3.85, 6.9, -3.7], [0.9, 1.8, 1.4], 0.0, 0.94); },
        Fr::Edge | Fr::Hawk => {}
    }
}

fn sidelocks(k: &mut Maker, c: &mut Comb) {
    let st = c.st;
    let (len, w, x) = (st.locks * c.long, if st.hime { 2.0 } else { 1.55 }, c.head + 0.28 + c.v * 0.55);
    for s in [1.0f32, -1.0] {
        if st.half && s == -c.m { continue; }
        let l = len + (c.f() - 0.5) * 0.8;
        if len > 4.2 {
            c.hang(k, Hung { at: v3(s * x, 3.7, -2.7), w, t: 1.6, len: l, n: if l > 6.0 { 4 } else { 3 }, prof: if st.hime { &[1.0, 1.02, 1.02, 1.0] } else { &[1.0, 1.08, 0.9, 0.42] }, keep: keep::HEAD | keep::BACK | keep::ARMS, stiff: 0.24, back: false, ..HUNG });
            c.fall(k, &[[s * (x - 0.3), 7.0, -2.3, 2.4], [s * x, 3.3, -2.7, 1.9]], Fall { out: Some(v3(s, 0.0, -0.2)), t: 1.5, rag: false, sh: 0.97, ..FALL });
        } else {
            c.fall(k, &[[s * (x - 0.35), 6.6, -2.2, 2.2], [s * x, 4.2, -2.7, 1.9], [s * (x + 0.02), 4.2 - l * 0.62, -2.8, 1.25], [s * (x + 0.3), 4.2 - l, -3.1, 0.5]], Fall { out: Some(v3(s, 0.0, -0.3)), t: 1.25, ..FALL });
        }
    }
}

/// Falls of hair side by side down the back: long, each on a strand of its own; to the shoulders, two courses of blocks on the head.
fn curtain(k: &mut Maker, c: &mut Comb) {
    let (st, v) = (c.st, c.v);
    let len = st.curtain * c.long * lerp(0.6, 1.0, c.grow);
    if len < 7.0 {
        let zb = 3.5 + v * 0.62;
        for i in 0..6 {
            let u = (i as f32 / 5.0 - 0.5) * 2.0;
            let (l, x, z, o) = (len * (0.8 + c.f() * 0.3) - 0.6, u * 3.7, zb + 0.5 - u * u * 0.7, (i % 2) as f32 * 0.22);
            c.fall(k, &[[x, 2.4, z, 1.85], [x * 1.04, 0.5, z + 0.12 + o, 2.0], [x * 1.05, 0.5 - l * 0.55, z + 0.05 + o, 1.9], [x * if st.flick { 1.2 } else { 1.0 }, 0.5 - l, z - 0.35 + if st.flick { 0.7 } else { 0.0 } + o, 1.1]], Fall { out: Some(v3(u * 0.3, 0.0, 1.0)), t: 1.15, x0: Some(i as f32 * 1.6), y0: 6.0, sh: if i % 2 == 1 { 1.0 } else { 0.94 }, ..FALL });
        }
        return;
    }
    for i in 0..5 {
        let u = (i as f32 / 4.0 - 0.5) * 2.0;
        let l = len * (1.0 - u.abs() * if st.hime { 0.0 } else { 0.14 }) + if st.hime { 0.0 } else { c.f() - 0.5 };
        let prof: &[f32] = if st.flick { &[1.0, 1.08, 1.0, 0.7] } else if st.hime { &[1.0, 1.03, 1.03, 1.02] } else { &[1.0, 1.1, 1.0, 0.5] };
        c.hang(k, Hung { at: v3(u * 3.2, 1.0, 3.35 + v * 0.6 - u.abs() * 0.8), w: 2.15, t: 1.5 - (i % 2) as f32 * 0.25, len: l, n: 4, prof, stiff: 0.08, x0: Some(i as f32 * 1.9), ..HUNG });
    }
}
fn bob(k: &mut Maker, c: &mut Comb) {
    let (st, v, sharp) = (c.st, c.v, c.st.sharp);
    let (len, zb) = (st.bob * c.long, 3.2 + v * 0.62);
    for i in 0..6 {
        let u = (i as f32 / 5.0 - 0.5) * 2.0;
        let l = len * if sharp { 1.0 } else { 0.84 + c.f() * 0.34 };
        c.fall(k, &[[u * 3.5, 2.6, zb + 0.35 - u * u * 0.6, 1.9], [u * (3.7 + v * 0.3), 0.9, zb + 0.3 - u * u * 0.6, 2.0], [u * (3.6 + v * 0.3), 0.9 - l, zb - if sharp { 0.5 } else { -0.15 } - u * u * 0.5, if sharp { 1.8 } else { 1.0 }]], Fall { out: Some(v3(u * 0.4, 0.0, 1.0)), t: 1.3, x0: Some(i as f32 * 1.7), y0: 7.0, rag: !sharp, ..FALL });
    }
    for s in [1.0f32, -1.0] { for i in 0..4 {
        if st.half && s == -c.m { continue; }
        let (z, x) = (2.3 - i as f32 * 1.6, c.head + v * 0.58);
        let l = len + 0.5 + if sharp { i as f32 * 0.4 } else { (c.f() - 0.4) * 0.5 };
        c.fall(k, &[[s * x, 3.2, z, 1.85], [s * (x + 0.16), 1.2, z, 1.95], [s * (x + if sharp { 0.02 } else { -0.25 }), 1.2 - l, z - 0.1, if sharp { 1.75 } else { 1.0 }]], Fall { out: Some(v3(s, 0.0, 0.0)), t: 1.15, x0: Some(i as f32 * 2.0 + 1.0), y0: 6.0, rag: !sharp, ..FALL });
    } }
}

fn tails(k: &mut Maker, c: &mut Comb, t: Tail) {
    let v = c.v;
    let kind = if c.capped && t == Tail::High { Tail::Low } else { t };
    let (col, g) = (c.tie((t == Tail::Low) as usize), lerp(0.7, 1.0, c.grow));
    // out of the tie one full block, hinged across its middle, and a tip set off to one side
    let mut tail = |k: &mut Maker, c: &mut Comb, at: Vec3, len: f32, w: f32, out: Vec3, mid: Vec3| {
        let segs = [0.8 * g, len * 0.34, len * 0.34, len * 0.32];
        let ways = [out.normalize(), mid.normalize(), Vec3::NEG_Y, Vec3::NEG_Y];
        let links: Vec<Vec3> = ways.iter().zip(segs).map(|(d, l)| *d * l).collect();
        let b = k.strand(J::Head, at, &links, Hang { stiff: 0.045, root: 0.6, drag: 0.045, keep: keep::HEAD | keep::BACK, thick: 0.8, back: true, ..Hang::default() });
        let (dir, turn, sd) = (ways[0], Quat::from_rotation_arc(Vec3::NEG_Y, ways[0]), c.m);
        let put = |k: &mut Maker, c: &Comb, n: usize, at: Vec3, s: [f32; 3], x0: f32, y0: f32, rag: bool, set: Set| { let f = c.cut(s[0], s[1], s[2], x0, y0, rag); k.piece(b[n], at, Vec3::from(s), &f, set) };
        let set = Set::default();
        put(k, c, 0, dir * 0.35 * g, [1.9, 1.7 * g, 1.7], 0.0, 3.0, false, Set { turn: Some(turn), sh: 0.9, ..set });
        k.block(b[0], dir * 0.5, v3(2.15, 0.6, 1.95), Hard { gloss: 0.3, ..Hard::new(col) }, Set { turn: Some(turn), ..set });
        put(k, c, 1, v3(0.0, -segs[1] * 0.5 + 0.3, 0.1), [w, segs[1] + 0.7, w * 0.62], 1.0, 1.5, false, set);
        put(k, c, 1, v3(-sd * w * 0.36, -segs[1] * 0.62, 0.34), [w * 0.44, segs[1] * 1.05, w * 0.5], 5.0, 3.0, false, Set { rot: [0.0, 0.0, sd * -0.09], sh: 0.96, ..set });
        put(k, c, 2, v3(0.0, -segs[2] * 0.5 + 0.12, 0.06), [w * 0.97, segs[2] + 0.4, w * 0.58], 1.0, 5.5, segs[2] < 3.2, set);
        put(k, c, 2, v3(sd * w * 0.34, -segs[2] * 0.62, 0.3), [w * 0.42, segs[2] * 1.1, w * 0.46], 4.0, 7.0, segs[2] < 3.0, Set { rot: [0.0, 0.0, sd * 0.1], sh: 0.95, ..set });
        put(k, c, 3, v3(-sd * w * 0.2, -segs[3] * 0.4 + 0.12, 0.0), [w * 0.44, segs[3] + 0.6, w * 0.4], 3.0, 10.0, segs[3] < 2.8, set);
    };
    let len = match kind { Tail::High => 9.4, Tail::Twin => 9.0, _ => 7.8 } * g * c.long;
    match kind {
        Tail::Low => tail(k, c, v3(0.0, 1.3, 3.6 + v * 0.8), len, 3.7, v3(0.0, -0.35, 1.0), v3(0.0, -1.0, 0.12)),
        Tail::High => tail(k, c, v3(0.0, 6.7, 4.0 + v * 0.8), len, 3.5, v3(0.0, 0.35, 1.0), v3(0.0, -1.0, 0.5)),
        Tail::Side => tail(k, c, v3(-3.9 - v * 0.5, 2.2, 1.3), len * 0.95, 3.1, v3(-1.0, -0.3, 0.2), v3(-0.25, -1.0, 0.0)),
        Tail::Twin => for s in [1.0, -1.0] { tail(k, c, v3(s * (3.8 + v * 0.55), if c.capped { 2.6 } else { 5.9 }, 1.7), len, 2.9, v3(s, 0.15, 0.35), v3(s * 0.35, -1.0, 0.1)) },
    }
}

fn braids(k: &mut Maker, c: &mut Comb, t: Plait) {
    let (v, g, beads, bead) = (c.v, lerp(0.68, 1.0, c.grow), c.st.beads, c.bead());
    let col = c.tie(2);
    let one = |k: &mut Maker, c: &mut Comb, at: Vec3, len: f32, w: f32, stiff: f32| {
        let n = ((len / 1.45).round() as usize).max(2);
        let b = c.hang(k, Hung { at, w, t: w * 0.94, len, n, plait: true, prof: &[1.0, 1.0, 0.92, 0.72], keep: keep::HEAD | keep::BACK | keep::ARMS, stiff, ..HUNG });
        let (e, l) = (b[b.len() - 1], len / n as f32);
        ring(k, e, -l + 0.05, w * 0.82, w * 0.82, if beads { bead } else { col }, 0.5, 0.35);
        let f = c.cut(w * 0.6, 1.4, w * 0.5, 2.0, 9.0, true);
        k.piece(e, v3(0.0, -l - 0.75, 0.0), v3(w * 0.62, 1.4, w * 0.55), &f, Set { taper: [0.6; 2], ..Set::default() });
        if beads && n > 3 { for i in [1, 3] { if let Some(j) = b.get(i) { ring(k, *j, -0.05, w * 1.02, w, if i == 1 { bead } else { ramp(bead, -0.2) }, 0.36, 0.35); } } }
    };
    let long = g * c.long;
    match t {
        Plait::Back => one(k, c, v3(0.0, 1.2, 3.35 + v * 0.7), 9.2 * long, 1.95, 0.1),
        Plait::Twin => for s in [1.0, -1.0] { one(k, c, v3(s * (3.75 + v * 0.55), 1.7, 0.7), 8.2 * long, 1.6, 0.14) },
        Plait::Many => for i in 0..7 { let u = (i as f32 / 6.0 - 0.5) * 2.0; one(k, c, v3(u * 4.0, 1.3, 3.5 - u * u * 3.2), (6.0 - u.abs() * 1.3) * long, 0.95, 0.16) },
    }
}
fn locs(k: &mut Maker, c: &mut Comb) {
    let g = lerp(0.7, 1.0, c.grow);
    for i in 0..9 {
        let a = (i as f32 / 8.0 - 0.5) * 3.9;
        let l = (4.6 + c.f() * 2.6) * g * c.long;
        if c.st.shaved && a.abs() > 1.3 { continue; }
        let b = c.hang(k, Hung { at: v3(a.sin() * 4.3, 2.4, a.cos() * 4.0), len: l, n: 3, prof: &[1.0, 1.04, 1.0, 0.9], rag: false, stiff: 0.18, keep: keep::HEAD | keep::BACK | keep::ARMS, ..HUNG });
        if c.st.beads && i % 2 == 0 { ring(k, b[2], -0.6, 1.14, 1.14, [GOLD, tint(120.0, 200.0, 130.0), tint(200.0, 90.0, 60.0), tint(96.0, 200.0, 224.0)][(c.seed as usize + i) % 4], 0.42, 0.35); }
    }
}
fn ringlets(k: &mut Maker, c: &mut Comb) {
    for i in 0..7 {
        let u = (i as f32 / 6.0 - 0.5) * 2.0;
        let b = k.strand(J::Head, v3(u * 3.95, 1.7, 3.5 - u * u * 4.2), &[1.3, 1.3, 1.2, 1.1].map(|l| v3(0.0, -l * c.long, 0.0)), Hang { drag: 0.08, weight: 0.8, keep: keep::HEAD | keep::BACK | keep::ARMS, thick: 0.55, ..Hang::default() });
        for (q, n) in b.iter().enumerate() {
            let (l, w) = ((1.3 - q as f32 * 0.07) * c.long, 1.3 - q as f32 * 0.1);
            for e in 0..2 {
                let s = if e == 1 { 1.0 } else { -1.0 };
                let f = c.cut(1.2, 0.8, 1.2, (q * 2 + e) as f32, (3 + q) as f32, false);
                k.piece(*n, v3(s * 0.2, -l * (0.25 + e as f32 * 0.5), -s * 0.14), v3(w, l * 0.56, w), &f, Set { rot: [0.0, 0.4 * s, s * 0.34], ..Set::default() });
            }
        }
    }
}
fn loops(k: &mut Maker, c: &mut Comb) {
    for s in [1.0, -1.0] {
        for i in 0..6 {
            let a = i as f32 / 5.0 * PI * 1.7 - 0.4;
            let f = c.cut(0.95, 1.5, 1.0, i as f32, 3.0, false);
            k.piece(J::Head, v3(s * (4.6 + c.v * 0.5), 2.6 + a.cos() * 1.7, 0.7 + a.sin() * 1.7), v3(1.0, 1.5, 1.05), &f, Set { rot: [-a + PI * 0.5, 0.0, 0.0], ..Set::default() });
        }
        k.block(J::Head, v3(s * (4.65 + c.v * 0.5), 4.2, -0.4), v3(1.2, 0.36, 1.2), Hard { gloss: 0.5, ..Hard::new(GOLD) }, Set::default());
    }
}
fn buns(k: &mut Maker, c: &mut Comb, t: Bun) {
    if c.hood { return; }
    let (v, col) = (c.v, c.tie(1));
    let ball = |k: &mut Maker, c: &Comb, at: Vec3, r: f32, rot: [f32; 3]| {
        for [a, b, d, q, sh] in [[2.0, 1.75, 1.75, 1.0, 1.0], [1.6, 2.1, 1.5, 4.0, 1.0], [1.5, 1.5, 2.12, 6.0, 0.97]] { let f = c.cut(r * a, r * b, r * d, q, 3.0, false); k.piece(J::Head, at, v3(r * a, r * b, r * d), &f, Set { rot, sh, ..Set::default() }); }
        let f = c.cut(r * 1.7, r * 1.7, r * 1.7, 2.0, 4.0, false);
        k.piece(J::Head, at, Vec3::splat(r * 1.72), &f, Set { rot: [0.78, 0.4, 0.3], sh: 0.96, ..Set::default() });
    };
    let band = |k: &mut Maker, at: Vec3, s: Vec3, rot: [f32; 3]| k.block(J::Head, at, s, Hard { gloss: 0.3, ..Hard::new(col) }, Set { rot, ..Set::default() });
    match if c.capped { Bun::Back } else { t } {
        Bun::Back => { ball(k, c, v3(0.0, 3.2, 4.7 + v), 1.65, [0.0; 3]); band(k, v3(0.0, 3.2, 3.8 + v), v3(2.5, 2.4, 0.4), [0.0; 3]); }
        Bun::Top => { ball(k, c, v3(0.0, 9.6 + v * 0.95, 0.9), 1.75, [0.0; 3]); band(k, v3(0.0, 8.35 + v, 0.9), v3(2.4, 0.5, 2.4), [0.0; 3]); if c.st.beads { let q = c.bead(); ring(k, J::Head, 8.9 + v, 1.2, 1.2, q, 0.5, 0.4); } }
        Bun::Twin => for s in [1.0, -1.0] { ball(k, c, v3(s * 3.2, 9.0 + v * 0.8, 1.0), 1.5, [0.0, 0.0, -s * 0.3]); band(k, v3(s * 2.8, 8.1 + v * 0.85, 1.0), v3(2.0, 0.45, 2.0), [0.0, 0.0, -s * 0.3]); },
        Bun::Sticks => {
            ball(k, c, v3(0.9, 8.4 + v * 0.8, 2.9), 1.65, [0.0; 3]);
            for s in [1.0, -1.0] {
                k.block(J::Head, v3(0.9, 8.8 + v * 0.8, 2.9), v3(0.24, 0.24, 6.2), Hard { gloss: 0.4, ..Hard::new(tint(226.0, 218.0, 200.0)) }, Set { rot: [0.5, s * 0.75, 0.0], ..Set::default() });
                k.block(J::Head, v3(0.9 + s * 2.05, 10.2 + v * 0.8, 0.9), Vec3::splat(0.5), Hard { gloss: 0.6, ..Hard::new(tint(190.0, 52.0, 52.0)) }, Set::default());
            }
        }
        Bun::Messy => {
            ball(k, c, v3(0.3, 9.1 + v * 0.85, 1.7), 1.65, [0.3, 0.3, 0.2]);
            for _ in 0..7 {
                let (a, y) = (c.f() * 6.3, 9.6 + v * 0.85);
                let up = c.f();
                c.fall(k, &[[0.3 + a.sin() * 1.3, y, 1.7 + a.cos() * 1.3, 0.9], [0.3 + a.sin() * 2.3, y + 0.5 + up, 1.7 + a.cos() * 2.3, 0.3]], Fall { out: Some(Vec3::Y), t: 0.45, ..FALL });
            }
            band(k, v3(0.2, 8.1 + v * 0.95, 1.6), v3(2.4, 0.45, 2.4), [0.0; 3]);
        }
    }
}
/// A braid laid right round the head.
fn crown(k: &mut Maker, c: &mut Comb) {
    for i in 0..13 {
        let a = i as f32 / 13.0 * TAU;
        let r = 4.15 + c.v * 0.66;
        let s = if i % 2 == 1 { 1.0 } else { -1.0 };
        let f = c.cut(2.3, 1.1, 1.1, i as f32, (3 + i % 3) as f32, false);
        k.piece(J::Head, v3(a.sin() * r, 6.9 + c.v * 0.4 + if a.cos() < -0.5 { 0.3 } else { 0.0 }, a.cos() * r), v3(2.3, 1.2, 1.2), &f, Set { rot: [s * 0.3, a, s * 0.2], taper: [0.84; 2], ..Set::default() });
    }
}
fn hawk(k: &mut Maker, c: &mut Comb) {
    for i in 0..8 {
        let (z, h) = (-3.8 + i as f32 * 1.1, 2.6 + (i as f32 / 7.0 * PI).sin() * 1.6);
        let x = (c.f() - 0.5) * 0.3;
        c.fall(k, &[[0.0, 7.6, z, 1.5], [0.0, 7.8 + h * 0.6, z + 0.2, 1.4], [x, 7.8 + h, z + 0.7, 0.5]], Fall { out: Some(Vec3::X), t: 1.35, x0: Some(i as f32), ..FALL });
    }
}
fn tufts(k: &mut Maker, c: &mut Comb, n: usize) {
    for _ in 0..n {
        let (a, r, y) = (c.f() * TAU, 1.2 + c.f() * 2.2, 7.9 + c.v * 0.95);
        let (x, z, up) = (a.sin() * r, a.cos() * r * 0.9 + 0.4, c.f() * 0.5);
        c.fall(k, &[[x, y, z, 1.7], [x + a.sin() * 1.1, y + 0.45, z + a.cos() * 1.1, 1.4], [x + a.sin() * 2.1, y + 0.2 + up, z + a.cos() * 2.1, 0.4]], Fall { out: Some(Vec3::Y), t: 0.75, ..FALL });
    }
}
fn curls(k: &mut Maker, c: &mut Comb, n: usize) {
    let v = c.v;
    for i in 0..n + 9 {
        let a = i as f32 / (n + 9) as f32 * TAU + c.f() * 0.4;
        let top = i % 3 == 0;
        let r = if top { 2.4 + c.f() } else { 4.1 + v * 0.62 };
        let y = if top { 8.2 + v * 0.95 } else { 5.2 + c.f() * 2.6 };
        let z = a.cos() * r;
        if !top && (z < -3.1 && y < 7.2 || y < 8.0 - c.st.side + 1.0) { continue; }
        let s = 1.6 + c.f() * 0.8;
        let rot = [c.f() * 0.8, c.f() * 1.5, c.f() * 0.8];
        let f = c.cut(s, s, s, i as f32, (3 + i % 4) as f32, false);
        k.piece(J::Head, v3(a.sin() * r, y, z), v3(s, s * 0.9, s), &f, Set { rot, ..Set::default() });
    }
}
/// The lock that will not lie down: up from the crown, over, and down at its tip, on a joint of its own, for it bobs.
fn ahoge(k: &mut Maker, c: &mut Comb) {
    let (s, t) = (c.m, 0.3);
    let b = k.strand(J::Head, v3(-1.2 * s, 8.15 + c.v * 0.62, -1.4), &[v3(s * 0.35, 0.94, -0.04).normalize() * 1.85, v3(s * 0.95, 0.3, -0.04).normalize() * 1.15], Hang { stiff: 0.42, drag: 0.05, weight: 0.4, keep: 0, thick: 0.2, ..Hang::default() });
    let f = |w: f32, h: f32, x0: f32| c.cut(w, h, t, x0, 7.0, false);
    for (j, at, size, face, turn, sh) in [(b[0], v3(s * 0.62, 0.16, 0.0), v3(1.05, 0.5, t), f(1.0, 0.5, 1.0), 0.2, 0.86), (b[0], v3(s * 0.32, 0.92, 0.0), v3(0.74, 1.9, t), f(0.8, 1.9, 2.0), -0.35, 0.92), (b[1], v3(s * 0.86, 0.22, 0.0), v3(0.7, 0.95, t), f(0.7, 1.0, 4.0), -0.36, 0.84)] {
        k.piece(j, at, size, &face, Set { rot: [0.0, 0.0, s * turn], sh, ..Set::default() });
    }
}

/// (The mouth is the face's, and lies a little under one square over the chin: a moustache stands above it, a beard below and round the jaw.)
fn beard(k: &mut Maker, c: &mut Comb) {
    let p = k.look;
    let kind = p.hair.beard;
    if p.cond.age < 16.0 || !p.pheno.male || matches!(kind, Beard::None | Beard::Stubble) { return; }
    // (what is worn before the mouth hides it)
    if p.outfit.get(Slot::Face).is_some_and(|g| matches!(g.def().form, Form::Mask | Form::Bandana | Form::Respirator)) { return; }
    let (z, head, j) = (-4.02, k.m().head_w * 0.5, k.m().chin_w * 0.5);
    let front = Some(v3(0.0, 0.1, -1.0));
    let o = Fall { y0: 5.0, ..FALL };
    let both = [1.0f32, -1.0];
    if kind != Beard::Chops {
        let long = kind == Beard::Moustache;
        for s in both { c.fall(k, &[[s * 0.1, 1.42, z - 0.1, 0.5], [s, 1.25, z - 0.12, 0.52], [s * if long { 1.9 } else { 1.5 }, if long { 0.75 } else { 0.95 }, z - 0.02, 0.26]], Fall { out: front, t: 0.42, ..o }); }
    }
    match kind {
        Beard::Moustache => return,
        Beard::Chops => {
            for s in both { c.fall(k, &[[s * (head - 0.05), 4.6, -2.7, 1.9], [s * (head - 0.1), 2.6, -2.9, 2.5], [s * (j + 1.5), 0.9, -3.3, 1.5]], Fall { out: Some(v3(s, 0.0, -0.5)), t: 0.7, ..o }); }
            return;
        }
        Beard::Goatee => return c.fall(k, &[[0.0, 0.5, z - 0.05, 2.0], [0.0, -0.35, z - 0.12, 1.7], [0.0, -1.2, z + 0.05, 0.6]], Fall { out: front, t: 0.7, ..o }),
        _ => {}
    }
    let full = matches!(kind, Beard::Long);
    let len = match kind { Beard::Long => 2.7 + 1.2 * p.hair.volume, Beard::Short => 1.1, Beard::Full => 1.7, _ => 2.2 };
    for s in both {
        c.fall(k, &[[s * (head - 0.02), 4.4, -1.9, 1.7], [s * (head + 0.02), 2.4, -2.3, 2.3], [s * (j + 1.2), 0.6, -3.0, 2.2], [s * j * 0.7, -0.2 - len * 0.3, -3.6, 1.6]], Fall { out: Some(v3(s, 0.0, -0.55)), t: 0.8, rag: false, ..o });
        c.fall(k, &[[s * (j + 0.9), 1.5, -3.75, 1.5], [s * (j + 0.2), 0.3, z - 0.02, 1.7], [s * j * 0.45, -0.3 - len * 0.5, z + 0.05, 1.3]], Fall { out: Some(v3(s * 0.4, 0.0, -1.0)), t: 0.75, ..o });
    }
    c.fall(k, &[[0.0, 0.42, z - 0.02, 2.5], [0.0, -0.4, z - 0.15, 2.9], [0.0, -0.5 - len, z + 0.15, if full { 1.0 } else { 1.7 }]], Fall { out: front, t: 1.1, ..o });
    if full { c.fall(k, &[[0.7, -0.6, z - 0.2, 1.4], [0.45, -1.4 - len * 0.7, z, 0.5]], Fall { out: front, t: 0.7, ..o }); }
    if matches!(kind, Beard::Braided | Beard::Forked) {
        let metal = if c.seed % 2 == 0 { SILVER } else { tint(206.0, 148.0, 66.0) };
        for s in if kind == Beard::Forked { &both[..] } else { &[0.0][..] } {
            let b = k.strand(J::Head, v3(s * 0.95, -1.5, z + 0.1), &[1.2, 1.1, 0.9].map(|l| v3(0.0, -l, 0.0)), Hang { stiff: 0.24, keep: keep::BACK, thick: 0.5, ..Hang::default() });
            for (i, n) in b.iter().enumerate() {
                let f = c.cut(1.3, 1.1, 1.1, i as f32 * 2.0, 4.0 + i as f32, false);
                k.piece(*n, v3(0.0, -0.55, 0.0), v3(1.35 - i as f32 * 0.18, 1.1, 1.1 - i as f32 * 0.15), &f, Set { rot: [0.0, 0.0, if i % 2 == 1 { 0.2 } else { -0.2 }], taper: [0.72, 0.8], ..Set::default() });
            }
            ring(k, b[1], -0.02, 1.36, 1.2, metal, 0.4, 0.6);
            ring(k, b[2], -0.8, 1.02, 0.92, metal, 0.4, 0.6);
        }
    }
}
/// A colour somebody's hair has, however it came by it.
pub fn colour(p: &PersonLook) -> Rgb {
    rgb(had(p).hc)
}
