//! Clothes: cut from the same table that the other mode has them from, and made the way such things are made.
//!
//! What the wardrobe says of a garment ([`Piece`], [`Sewn`]: the same words as `bloom_core::body::folk::cut` has) is how long it is, how it is fastened, what its collar is and what it is
//! tied with. Here that is cut on the body itself ([`crate::body`]), so it fits whoever wears it: a neckline is a line round a neck, a hem one round the hips; cloth goes straight over what
//! stands out and hangs from it as far as it is loose; it folds where it is pulled and where it is pushed together; and what is stitched, buckled or riveted on it is a thing of its own.
//!
//! Each layer knows how far off the skin the ones under it lie ([`Lift`]), and none of what is hidden under something closed is made at all.

pub mod bits;
pub mod coat;
pub mod hat;
pub mod legs;
pub mod shoe;
pub mod stuff;
pub mod token;
pub mod top;
pub mod trim;

use crate::body::*;
use crate::cloth::*;
use crate::hair::Swing;
use crate::head::{Fine, Lines, Seat};
use crate::math::*;
use crate::mesh::*;
use crate::paint::*;
use crate::skin::*;
use bits::Kit;
use glam::Vec3;
use stuff::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Kind { #[default] Shirt, Tee, Tank, Sweater, Tunic, Robe, Dress, Corset, Mail, Wrap }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Nk { #[default] Crew, V, Scoop, Laced, Flaps, Collar, Stand, High, Turtle, Hood, Ruffle, Cross, Off, Torn, Strap, Square, Lace }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Sl { #[default] Plain, Puff, Wide, Rolled }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Fall { Straight, Tight, Wrap, #[default] Regular, Loose, Flared, Full, Pleated }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tied { #[default] None, Belt, Sash, Knot, Obi }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coat { Denim, Biker, Suit, Long, Lab, Tech, Haori, Puffer, Gown, Mourning, Plate, Cloak }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shoe { Boot, Sneaker, Loafer, Oxford, Flat, Heel, Sandal, Geta, Clog, Wraps }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trim {
    Stitch, Nails, Shawl, Plates, Rivets, Gauge, Hose, Gaiters, Greatcape, Coins, Disc, Gauze, Folds, FurTrim, Toggles, Runes, Leaves, Vines, Feathers, Petals, Brocade, Epaulettes, Clockheart,
    Strings, Stripes, Bag, Choker, Reflect, Scrap, Ribs, Chains, Rags, Gems, Toolbelt, Knot, Scales, Circuit, Litspine, Carapace, Biolume, Bonespine,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hem { Stitch, Patchwork, Plated, Coins, Fur, Rune, Leaf, Key, Tiers, Sport, Rags, Knot, Circuit, Glow }
/// How the second colour lies on a garment in large: nowhere, at its sides, over its shoulders, or as a warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Panel { #[default] None, Sides, Yoke, Hazard }

/// How it is made. (The same fields, and the same names, as where it is written down.)
#[derive(Clone, Copy, Debug, Default)]
pub struct Sewn {
    pub kind: Kind, pub neck: Nk, pub sleeve: Sl, pub fall: Fall, pub tied: Tied, pub coat: Option<Coat>, pub shoe: Option<Shoe>,
    pub yoke: bool, pub cuffs: bool, pub buttons: bool, pub tie: bool, pub bow: bool, pub waistcoat: bool, pub apron: bool, pub pocket: bool, pub laced: bool, pub stole: bool, pub plate: bool, pub quilted: bool, pub badge: bool, pub tag: bool,
    pub zip: bool, pub tabard: bool, pub scarf: bool, pub mesh: bool, pub seams: bool, pub crease: bool, pub cargo: bool, pub stripe: bool, pub gathered: bool, pub patches: bool, pub torn: bool, pub fur: bool, pub bib: bool, pub hakama: bool,
    pub tight: bool, pub loose: bool,
}

/// A garment on somebody. Heights and lengths are centimetres on the body that wears it.
#[derive(Clone, Debug)]
pub struct Piece {
    pub how: Sewn,
    pub cloth: Cloth,
    /// where it begins and ends on the trunk, how high
    pub top: f32,
    pub hem: f32,
    /// how far down an arm it goes, from the joint; nought, if it has no sleeves
    pub arm: f32,
    /// how high its legs end; and how high whatever hangs from it does, if anything, and how wide that is cut, 0..1
    pub leg: Option<f32>,
    pub skirt: Option<(f32, f32)>,
    pub panel: Panel,
    /// what it is buckled with, the leather of that, and the fur it is edged with
    pub metal: Hue,
    pub leather: Hue,
    pub fur: Option<Hue>,
    pub trims: Vec<Trim>,
    pub edge: Option<Hem>,
    pub seed: u32,
}
impl Piece {
    pub fn plain(cloth: Cloth) -> Piece {
        Piece { how: Sewn::default(), cloth, top: 0.0, hem: 0.0, arm: 0.0, leg: None, skirt: None, panel: Panel::None, metal: hex(0xD0A44C), leather: hex(0x54382A), fur: None, trims: vec![], edge: None, seed: 7 }
    }
    pub fn has(&self, t: Trim) -> bool {
        self.trims.contains(&t)
    }
}

/// Everything somebody has on, from the neck down and round it.
#[derive(Clone, Debug, Default)]
pub struct Outfit {
    /// next to the skin: what is seen of it in the neck of something open, and socks (and how high those go)
    pub inner: Option<Piece>,
    pub socks: Option<(Cloth, f32)>,
    pub bottom: Option<Piece>,
    pub top: Option<Piece>,
    pub coat: Option<Piece>,
    pub shoes: Option<Piece>,
    /// how far up an arm they go, from the wrist, and what kind they are
    pub gloves: Option<(Piece, GloveKind)>,
    pub belt: Option<Piece>,
    pub tools: bool,
    pub neck: Option<(Piece, NeckWear)>,
    pub back: Option<(Piece, BackWear)>,
    /// and whatever small things they have put on besides
    pub tokens: Vec<token::Worn>,
    pub under: Hue,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GloveKind { Work, Long, Iron, Wraps }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeckWear { Scarf, Tie, Pendant }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackWear { Pack, Quiver }

/// How far off the skin the outside of whatever is on already lies: by heights on the trunk, by lengths on the arms, by heights on the legs.
#[derive(Clone, Debug)]
pub struct Lift { trunk: [f32; 48], arm: [[f32; 24]; 2], leg: [f32; 48], lo: f32, hi: f32, reach: f32, sole: f32, split: f32, skirt: f32 }
impl Lift {
    pub fn new(b: &Body) -> Lift {
        Lift { trunk: [0.0; 48], arm: [[0.0; 24]; 2], leg: [0.0; 48], lo: b.split - 6.0 * b.b.k, hi: b.b.chin, reach: b.reach().0 + 2.0, sole: 0.0, split: b.split, skirt: 0.0 }
    }
    fn get(v: &[f32], t: f32) -> f32 {
        let q = t.clamp(0.0, 1.0) * (v.len() - 1) as f32;
        let i = (q as usize).min(v.len() - 2);
        lerp(v[i], v[i + 1], q - i as f32)
    }
    pub fn trunk(&self, y: f32) -> f32 {
        Self::get(&self.trunk, (y - self.lo) / (self.hi - self.lo))
    }
    pub fn arm(&self, side: usize, s: f32) -> f32 {
        Self::get(&self.arm[side], s / self.reach)
    }
    pub fn leg(&self, y: f32) -> f32 {
        Self::get(&self.leg, (y - self.sole) / (self.split - self.sole))
    }
    /// Something lies there now, so far off. (`f` says how far, or nothing where there is none of it.)
    pub fn lay_trunk(&mut self, f: impl Fn(f32) -> Option<f32>) {
        for i in 0..48 { let y = lerp(self.lo, self.hi, i as f32 / 47.0); if let Some(v) = f(y) { self.trunk[i] = self.trunk[i].max(v); } }
    }
    /// Something is tied round it there: nothing stands out further under that.
    pub fn draw_in(&mut self, lo: f32, hi: f32, most: f32) {
        for i in 0..48 { let y = lerp(self.lo, self.hi, i as f32 / 47.0); if y > lo && y < hi { self.trunk[i] = self.trunk[i].min(most); } }
    }
    pub fn lay_arm(&mut self, side: usize, f: impl Fn(f32) -> Option<f32>) {
        for i in 0..24 { let s = self.reach * i as f32 / 23.0; if let Some(v) = f(s) { self.arm[side][i] = self.arm[side][i].max(v); } }
    }
    pub fn lay_leg(&mut self, f: impl Fn(f32) -> Option<f32>) {
        for i in 0..48 { let y = lerp(self.sole, self.split, i as f32 / 47.0); if let Some(v) = f(y) { self.leg[i] = self.leg[i].max(v); } }
    }
}

/// What everything on the trunk is laid out by: how cloth lies on it that is so loose.
pub fn fit(loose: f32) -> Fit {
    Fit { over: lerp(0.62, 0.95, loose), hang: lerp(0.10, 0.85, loose) }
}

/// A net that a skirt hangs in: which knots carry a place on it, told how far round that is (clockwise from straight before, 0..1) and how high; and how far out it lies there by itself.
pub struct Net<'a> { pub hold: &'a dyn Fn(f32, f32) -> Hold, pub at: &'a dyn Fn(f32, f32) -> Vec3 }

/// Dress somebody: what of them is bare, and everything on them. Back comes how far off the skin all of that lies.
#[allow(clippy::too_many_arguments)]
pub fn dress(m: &mut Mesh, s: &mut Sheet, b: &Body, f: Fine, flesh: &Flesh, nail: Hue, o: &Outfit, net: Option<&Net>, lines: &Lines, seat: &Seat, swings: &mut Vec<Swing>) -> Lift {
    let k = b.b.k;
    let mut lift = Lift::new(b);
    let (w, _) = b.reach();
    // ---- what of them is to be seen
    let (top, coat) = (o.top.as_ref(), o.coat.as_ref().filter(|c| c.how.coat != Some(Coat::Cloak) && c.how.coat != Some(Coat::Plate)));
    let over = top.or(coat);
    let arm = |p: Option<&Piece>| p.map_or(0.0, |p| p.arm);
    let sleeve = arm(top).max(arm(coat));
    let mesh = top.is_some_and(|t| t.how.mesh);
    let neck_low = match over { None => 0.0, Some(p) => top::lowest(b, p) - 7.0 * k };
    // (nobody sees one skirt under another that is as long as it or longer)
    let gown = top.is_some_and(|t| t.skirt.is_some_and(|q| o.bottom.as_ref().and_then(|b| b.skirt).is_none_or(|b| q.0 < b.0 + 1.0 * k)));
    let low = o.bottom.as_ref().filter(|b| !(gown && b.skirt.is_some()));
    let covered = over.is_some_and(|p| p.hem < b.b.waist_y - 2.0 * k) || gown;
    let trunk_lo = if over.is_none() || mesh || !covered { 0.0 } else { neck_low };
    let skirt = [top, low, coat].into_iter().flatten().filter_map(|p| p.skirt.map(|q| q.0)).fold(f32::MAX, f32::min);
    let trousers = low.and_then(|p| p.leg);
    let boot = o.shoes.as_ref().and_then(|p| shoe::shaft(b, p));
    let sock = o.socks.map_or(0.0, |q| q.1);
    // (bare from under whatever covers it above, down to whatever covers it below)
    let leg_hi = match trousers { Some(y) => y + 5.0 * k, None if skirt < f32::MAX => skirt + 16.0 * k, None => b.split };
    let leg_lo = boot.unwrap_or(0.0).max(sock) - 4.0 * k;
    let arms = if sleeve <= 0.0 { 0.0 } else if mesh { 0.0 } else if top.is_some_and(|t| t.how.neck == Nk::Off) { 0.0 } else { (sleeve - 6.0 * k).max(0.0) };
    let glove = o.gloves.as_ref().map_or(f32::MAX, |g| g.0.arm);
    let legs = if leg_hi > leg_lo { Some((leg_hi, leg_lo)) } else { None };
    skin(m, s, b, flesh, f, &Bare { trunk: Some((f32::MAX, trunk_lo)), arms: [(arms < glove).then_some(arms); 2], legs: [legs; 2] });
    under_layer(m, s, b, f, o.under, &Under { top: trunk_lo < b.bust_y - 2.0 * k, low: trousers.is_none() && !(gown && skirt < b.j.knee.y) && !(skirt < b.j.knee.y) });
    lift.lay_trunk(|_| Some(0.35 * k));
    if o.gloves.as_ref().is_none_or(|g| g.1 == GloveKind::Wraps) {
        let h = hand_skin(s, flesh, nail);
        for side in 0..2 { hand(m, b, side, f, &Glove { off: 0.0, skin: &h, stuff: Stuff::Skin, short: false }); }
    }
    let mut kit = Kit { m, s, b, f, swings, next: [0; 3], memo: vec![] };
    kit.next[0] = kit.swings.iter().map(|w| w.links.len() as u8).sum();
    // ---- and then one layer over the other
    shoe::feet(&mut kit, o, &mut lift, flesh, nail);
    if let Some(p) = &o.inner { top::inner(&mut kit, p, &mut lift, over); }
    let tucked = top.is_some_and(|t| top::tucked(b, t, o.bottom.as_ref()));
    if tucked { if let Some(t) = top { top::top(&mut kit, t, o, &mut lift, net); } }
    if let Some(p) = low { legs::bottom(&mut kit, p, o, &mut lift, net); }
    if !tucked { if let Some(t) = top { top::top(&mut kit, t, o, &mut lift, net); } }
    shoe::shoes(&mut kit, o, &mut lift);
    if let Some(p) = &o.belt { legs::belt(&mut kit, lerp(b.hip_y, b.b.waist_y, 0.55), 3.8 * k, p.cloth.base, p.cloth.second, &lift, true); if o.tools { trim::tools(&mut kit, p, &lift); } }
    if let Some(p) = &o.coat { coat::coat(&mut kit, p, &mut lift, net); }
    if let Some((p, g)) = &o.gloves { coat::gloves(&mut kit, p, *g, &mut lift, flesh); }
    if let Some((p, n)) = &o.neck { coat::neck(&mut kit, p, *n, &lift); }
    if let Some((p, q)) = &o.back { coat::back(&mut kit, p, *q, &lift); }
    for q in &o.tokens { token::put(&mut kit, *q, &lift); }
    let _ = (w, lines, seat);
    lift
}
