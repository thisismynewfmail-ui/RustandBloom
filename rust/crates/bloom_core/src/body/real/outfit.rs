//! What somebody has on, told to the sculptor: how each garment is made (`folk::cut`), how far it goes (`wardrobe::Cut`), whose tailors made it and what they put on it, in centimetres on the
//! body that wears it.
//!
//! A cut is written down in rows, down a trunk, an arm and a leg of the size everybody once had, and it stays that: here those rows are found again on a smooth body, at the same share of the
//! same limb. So whatever keeps an arm warm in the one mode, or stops a knife there, is over that arm in the other.

use super::frame::{Frame, CM};
use super::visage::hue;
use crate::body::build::PersonLook;
use crate::body::drape::Drape;
use crate::body::folk::cut::{self as c, Custom};
use crate::body::folk::measure::lerp;
use crate::body::folk::rings::{arm_row, leg_row, trunk_row, WRIST};
use crate::body::shape::Shape;
use crate::body::wardrobe::*;
use crate::color::Rgb;
use bloom_sculpt::paint::{blend, lum, Hue};
use bloom_sculpt::wear as w;
use bloom_sculpt::wear::hat::{Hat, OnFace, OnHat};
use bloom_sculpt::wear::stuff::{Cloth, Print, Weave};

pub fn hex(v: u32) -> Hue {
    hue(Rgb::hex(v))
}
const BRASS: u32 = 0xD0A44C;
const STEEL: u32 = 0xA8AEB8;
const HIDE: u32 = 0x54382A;
const FUR: u32 = 0xD8CCB6;

/// Where a row of a garment is on this body.
struct Rows<'a> { f: &'a Frame }
impl Rows<'_> {
    /// Down the trunk, in the twelve rows of its picture: how high.
    fn trunk(&self, r: f32) -> f32 {
        let (b, r) = (&self.f.body, r.clamp(0.0, 12.0));
        let t = if r <= 6.0 { r / 6.0 * 0.53 } else if r <= 8.0 { 0.53 + (r - 6.0) / 2.0 * 0.18 } else { 0.71 + (r - 8.0) / 4.0 * 0.29 };
        lerp(b.b.top, b.split, t)
    }
    /// Down an arm: how far from the joint.
    fn arm(&self, r: f32) -> f32 {
        let (w, e) = self.f.body.reach();
        if r <= 6.0 { e * r / 6.0 } else { e + (w - e) * ((r - 6.0) / (WRIST - 6.0)).min(1.0) }
    }
    /// And down a leg: how high.
    fn leg(&self, r: f32) -> f32 {
        let (b, k) = (&self.f.body, self.f.body.j.knee.y);
        if r <= 6.0 { lerp(b.split, k, r / 6.0) } else { lerp(k, b.j.ankle.y * 0.45, ((r - 6.0) / 5.6).min(1.0)) }
    }
}

fn weave(f: Fabric) -> Weave {
    match f {
        Fabric::Cotton | Fabric::Synthetic => Weave::Plain, Fabric::Stretch => Weave::Stretch, Fabric::Rubber => Weave::Rubber, Fabric::Linen => Weave::Linen, Fabric::Wool => Weave::Wool, Fabric::Knit => Weave::Knit, Fabric::Denim => Weave::Denim, Fabric::Leather => Weave::Leather,
        Fabric::Silk => Weave::Silk, Fabric::Fur => Weave::Fur, Fabric::Canvas => Weave::Canvas, Fabric::Mail => Weave::Mail, Fabric::Plate => Weave::Plate, Fabric::Straw => Weave::Straw, Fabric::Carapace => Weave::Shell,
    }
}
fn print(p: Pattern) -> Print {
    match p {
        Pattern::Solid | Pattern::Panel | Pattern::Yoke | Pattern::Hazard | Pattern::Quilt => Print::None, Pattern::StripeH => Print::Stripes, Pattern::StripeV => Print::Pinstripe, Pattern::Plaid => Print::Plaid, Pattern::Check => Print::Check, Pattern::Dots => Print::Dots,
        Pattern::Floral => Print::Floral, Pattern::Camo => Print::Camo, Pattern::Chevron => Print::Chevron, Pattern::Circuit => Print::Circuit, Pattern::Brocade => Print::Brocade, Pattern::Ribs => Print::Ribs,
    }
}
/// The cloth of it. How many years it has been worn is in that as well.
pub fn cloth(g: &Garment) -> Cloth {
    let (d, s) = (g.def(), c::sewn(g.def()));
    let weave = if s.coat == Some(c::Coat::Puffer) { Weave::Puffer } else if s.quilted { Weave::Quilt } else if s.kind == c::Kind::Sweater { Weave::Knit } else if s.neck == c::Nk::Flaps && d.fabric == Fabric::Cotton { Weave::Canvas } else if s.plate && d.fabric == Fabric::Plate { Weave::Plate } else { weave(d.fabric) };
    Cloth { base: hue(g.a), second: hue(g.b), weave, print: print(g.pat), worn: [0.05, 0.05, 0.24, 0.46, 0.72, 1.0][(g.quality as usize).min(5)], seed: (g.seed % 9973) as i32 }
}
/// Whose make it is: its own, if that has been written down, and otherwise that of whoever wears it.
fn custom(g: &Garment, own: Custom) -> Custom {
    if g.by > 0 { Custom::of(g.by) } else { own }
}

/// How it is made, in the sculptor's words. They are the same words.
fn sewn(s: &c::Sewn) -> w::Sewn {
    use {c::{Coat as C, Fall as F, Kind as K, Nk as N, Shoe as S, Sl as L, Tied as T}, w::{Coat, Fall, Kind, Nk, Shoe, Sl, Tied}};
    w::Sewn {
        kind: match s.kind { K::Shirt => Kind::Shirt, K::Tee => Kind::Tee, K::Tank => Kind::Tank, K::Sweater => Kind::Sweater, K::Tunic => Kind::Tunic, K::Robe => Kind::Robe, K::Dress => Kind::Dress, K::Corset => Kind::Corset, K::Mail => Kind::Mail, K::Wrap => Kind::Wrap },
        neck: match s.neck { N::Crew => Nk::Crew, N::V => Nk::V, N::Scoop => Nk::Scoop, N::Laced => Nk::Laced, N::Flaps => Nk::Flaps, N::Collar => Nk::Collar, N::Stand => Nk::Stand, N::High => Nk::High, N::Turtle => Nk::Turtle, N::Hood => Nk::Hood, N::Ruffle => Nk::Ruffle, N::Cross => Nk::Cross, N::Off => Nk::Off, N::Torn => Nk::Torn, N::Strap => Nk::Strap, N::Square => Nk::Square, N::Lace => Nk::Lace },
        sleeve: match s.sleeve { L::Plain => Sl::Plain, L::Puff => Sl::Puff, L::Wide => Sl::Wide, L::Rolled => Sl::Rolled },
        fall: match s.fall { F::Straight => Fall::Straight, F::Tight => Fall::Tight, F::Wrap => Fall::Wrap, F::Regular => Fall::Regular, F::Loose => Fall::Loose, F::Flared => Fall::Flared, F::Full => Fall::Full, F::Pleated => Fall::Pleated },
        tied: match s.tied { T::None => Tied::None, T::Belt => Tied::Belt, T::Sash => Tied::Sash, T::Knot => Tied::Knot, T::Obi => Tied::Obi },
        coat: s.coat.map(|q| match q { C::Denim => Coat::Denim, C::Biker => Coat::Biker, C::Suit => Coat::Suit, C::Long => Coat::Long, C::Lab => Coat::Lab, C::Tech => Coat::Tech, C::Haori => Coat::Haori, C::Puffer => Coat::Puffer, C::Gown => Coat::Gown, C::Mourning => Coat::Mourning, C::Plate => Coat::Plate }),
        shoe: s.shoe.map(|q| match q { S::Boot => Shoe::Boot, S::Sneaker => Shoe::Sneaker, S::Loafer => Shoe::Loafer, S::Oxford => Shoe::Oxford, S::Flat => Shoe::Flat, S::Heel => Shoe::Heel, S::Sandal => Shoe::Sandal, S::Geta => Shoe::Geta, S::Clog => Shoe::Clog, S::Wraps => Shoe::Wraps }),
        yoke: s.yoke, cuffs: s.cuffs, buttons: s.buttons, tie: s.tie, bow: s.bow, waistcoat: s.waistcoat, apron: s.apron, pocket: s.pocket, laced: s.laced, stole: s.stole, plate: s.plate, quilted: s.quilted, badge: s.badge, tag: s.tag, zip: s.zip, tabard: s.tabard, scarf: s.scarf, mesh: s.mesh, seams: s.seams, crease: s.crease,
        cargo: s.cargo, stripe: s.stripe, gathered: s.gathered, patches: s.patches, torn: s.torn, fur: s.fur, bib: s.bib, hakama: s.hakama, tight: s.tight, loose: s.loose,
    }
}
fn trim(t: c::Trim) -> w::Trim {
    macro_rules! same { ($($n:ident)*) => { match t { $(c::Trim::$n => w::Trim::$n),* } } }
    same!(Stitch Nails Shawl Plates Rivets Gauge Hose Gaiters Greatcape Coins Disc Gauze Folds FurTrim Toggles Runes Leaves Vines Feathers Petals Brocade Epaulettes Clockheart Strings Stripes Bag Choker Reflect Scrap Ribs Chains Rags Gems Toolbelt Knot Scales Circuit Litspine Carapace Biolume Bonespine)
}
fn edge(h: c::Hem) -> w::Hem {
    macro_rules! same { ($($n:ident)*) => { match h { $(c::Hem::$n => w::Hem::$n),* } } }
    same!(Stitch Patchwork Plated Coins Fur Rune Leaf Key Tiers Sport Rags Knot Circuit Glow)
}

/// Everything about a garment but how far it goes.
fn piece(g: &Garment, own: Custom, small: bool) -> w::Piece {
    let (d, by) = (g.def(), custom(g, own));
    let sh = c::shop(by);
    let cl = cloth(g);
    // (iron on what is grey, brass on everything else; unless their own smiths have another opinion)
    let metal = sh.metal.unwrap_or(if d.slot == Slot::FeetOuter && lum(cl.base) < 0.30 && cl.base.x - cl.base.z < 0.03 { STEEL } else { BRASS });
    let second = match g.pat { Pattern::Panel => w::Panel::Sides, Pattern::Yoke => w::Panel::Yoke, Pattern::Hazard => w::Panel::Hazard, _ => w::Panel::None };
    w::Piece {
        how: sewn(&c::sewn(d)), panel: second, metal: hex(metal), leather: hex(sh.belt.unwrap_or(HIDE)), fur: sh.fur.map(hex).filter(|_| c::sewn(d).fur || d.slot == Slot::Jacket && by == Custom::Yuki).or(c::sewn(d).fur.then(|| hex(FUR))),
        trims: if small { vec![] } else { c::trims(by, d, g.seed).into_iter().map(trim).collect() }, edge: if small { None } else { c::hem(by, d, g.seed).map(edge) }, seed: g.seed % 9973, ..w::Piece::plain(cl)
    }
}

/// Everything they have on. `shape`: their outline, for what hangs about their legs goes as far down as it does there.
pub fn of(p: &PersonLook, f: &Frame, shape: &Shape) -> w::Outfit {
    let own = Custom::of(p.outfit.custom);
    let (b, k, small) = (&f.body, f.body.b.k, f.m.grow < 0.6);
    let at = Rows { f };
    let hem_of = |d: &Def| { let from = d.cut.hem.min(14.0); let len = Drape::long(shape, from, d.cut.skirt); (shape.torso(from).y - len * crate::body::drape::row(shape)) / CM };
    let hangs = |d: &Def| (d.cut.skirt > 0.0).then(|| (hem_of(d), d.cut.flare));
    // the layer that everybody has on next to their skin, and that nothing takes off: quiet, and a little different on each
    const PLAIN: [u32; 8] = [0x3E434E, 0x5A5148, 0x46524E, 0x544A58, 0x7E786C, 0x2F333B, 0x62594C, 0x39455A];
    let mut o = w::Outfit { under: hex(PLAIN[(p.seed % 8) as usize]), ..w::Outfit::default() };
    let worn = |s: Slot| p.shown(s).map(|g| (g, g.def(), piece(g, own, small)));
    if let Some(g) = &p.guise { guise(&mut o, g, &at, f); }
    // ---- next to the skin
    if let Some((g, d, q)) = worn(Slot::InnerTop).filter(|q| q.1.cut.hem > 9.0) {
        let how = w::Sewn { kind: w::Kind::Tank, tight: true, ..q.how };
        let _ = g;
        o.inner = Some(w::Piece { how, hem: at.trunk(trunk_row(d.cut.hem)), arm: if d.cut.sleeve > 0.0 { at.arm(arm_row(d.cut.sleeve)) } else { 0.0 }, ..q });
    }
    if let Some((_, d, q)) = worn(Slot::FeetInner) { o.socks = Some((q.cloth, at.leg(leg_row(d.cut.legs)))); }
    // ---- on the legs
    let long = p.shown(Slot::OuterTop).is_some_and(|g| g.def().cut.skirt > 13.0);
    if let Some((_, d, q)) = worn(Slot::OuterBottom).filter(|q| !(long && q.1.cut.skirt > 0.0)) {
        let s = q.how;
        let high = if s.hakama { 6.4 } else if s.tight && !s.plate { trunk_row(d.cut.top).clamp(6.3, 7.7) } else if d.cut.skirt > 0.0 { trunk_row(d.cut.top).clamp(6.6, 7.7) } else { 7.55 };
        o.bottom = Some(w::Piece { top: at.trunk(high), leg: (d.cut.legs > 0.0).then(|| at.leg(leg_row(d.cut.legs).min(11.6))), skirt: hangs(d), ..q });
    }
    // ---- over the trunk
    if let Some((g, d, mut q)) = worn(Slot::OuterTop) {
        let sh = c::shop(custom(g, own));
        // (what the people of the woods and fields do to every shirt they lay hands on)
        if sh.flaps && !small && matches!(d.id, "tunic" | "henley" | "shirt" | "plaid") && g.seed % 5 < 3 { (q.how.neck, q.how.yoke, q.how.cuffs) = (w::Nk::Flaps, g.seed % 5 < 2, true); }
        if sh.cuffs && !small && matches!(q.how.kind, w::Kind::Shirt | w::Kind::Tunic) { q.how.cuffs = true; }
        if small { (q.how.tie, q.how.waistcoat) = (false, q.how.waistcoat); }
        let row = trunk_row(d.cut.hem.max(1.0)).clamp(4.4, 12.0);
        // (what is worn loose, and over whatever is under it, goes on past the belt: there is more of a trunk under that here than there is in blocks)
        let free = d.cut.skirt <= 0.0 && row > 7.2 && q.how.tied != w::Tied::Knot && (q.how.loose || matches!(q.how.kind, w::Kind::Tee | w::Kind::Sweater | w::Kind::Tunic) || matches!(q.how.neck, w::Nk::High | w::Nk::Stand));
        let hem = at.trunk(row) - if free { if q.how.loose || q.how.kind == w::Kind::Sweater { 8.5 } else { 7.0 } } else { 0.0 } * k;
        let sleeve = d.cut.sleeve;
        let arm = if sleeve <= 0.0 { 0.0 } else { at.arm(match q.how.sleeve { w::Sl::Puff => arm_row(sleeve).max(3.4), w::Sl::Wide => arm_row(sleeve).max(8.2), _ => arm_row(sleeve).max(1.2) }) };
        // (and a skirt that is sewn to it begins at the waist, and not somewhere on the hips)
        let hem = if d.cut.skirt > 0.0 { hem.max(b.b.waist_y - if q.how.kind == w::Kind::Tunic { 6.0 } else { 2.5 } * k) } else { hem };
        o.top = Some(w::Piece { hem: hem.max(b.split + 1.0), arm, skirt: hangs(d), ..q });
    } else if let Some(q) = o.inner.take() {
        // (whoever has nothing over it is seen in that)
        o.top = Some(w::Piece { how: w::Sewn { tight: true, kind: w::Kind::Tank, ..q.how }, hem: q.hem - 4.0 * k, ..q });
    }
    // ---- over all that
    if let Some((_, d, mut q)) = worn(Slot::Jacket) {
        if d.id == "cloak" { q.how.coat = Some(w::Coat::Cloak); }
        let wide = q.how.sleeve == w::Sl::Wide;
        let arm = if d.cut.sleeve <= 0.0 { 0.0 } else { at.arm(if wide { 9.0 } else { (arm_row(d.cut.sleeve) + 0.9).min(WRIST) }) };
        let hem = at.trunk(if d.cut.skirt > 0.0 { 7.2 } else { trunk_row(d.cut.hem).clamp(7.2, 11.0) }) - if d.cut.skirt > 0.0 { 0.0 } else { 3.0 } * k;
        o.coat = Some(w::Piece { hem, arm, skirt: hangs(d), ..q });
    }
    if let Some((_, d, mut q)) = worn(Slot::FeetOuter) {
        if d.id == "shinplates" { q.how.plate = true; }
        if d.form == Form::Court { q.how.shoe = Some(w::Shoe::Heel); }
        o.shoes = Some(w::Piece { leg: matches!(q.how.shoe, Some(w::Shoe::Boot)).then(|| at.leg(leg_row(d.cut.legs))), ..q });
    }
    if let Some((_, d, q)) = worn(Slot::Hands) {
        let kind = match (d.form, d.id) { (Form::Gauntlet, _) => w::GloveKind::Iron, (Form::Wraps, _) => w::GloveKind::Wraps, (_, "silkgloves") => w::GloveKind::Long, _ => w::GloveKind::Work };
        o.gloves = Some((w::Piece { arm: at.arm(arm_row(d.cut.sleeve).min(9.4)), ..q }, kind));
    }
    if let Some((g, d, q)) = worn(Slot::Waist) { o.tools = d.id == "toolbelt"; let _ = g; o.belt = Some(q); }
    if let Some((_, d, q)) = worn(Slot::Neck) { o.neck = Some((q, match d.cut.extra { Extra::Scarf => w::NeckWear::Scarf, Extra::Tie => w::NeckWear::Tie, _ => w::NeckWear::Pendant })); }
    if let Some((_, d, q)) = worn(Slot::Back) { o.back = Some((q, if d.cut.extra == Extra::Quiver { w::BackWear::Quiver } else { w::BackWear::Pack })); }
    o
}

/// Somebody who wears a picture that somebody else has drawn (`body::guise`): there are no squares here to lay it on, so they have on what it shows, in its colours.
fn guise(o: &mut w::Outfit, g: &crate::body::guise::Guise, at: &Rows, f: &Frame) {
    let (b, k) = (&f.body, f.body.b.k);
    use crate::body::guise::{LEG_L, LEG_R, OVER_TRUNK, TRUNK};
    let grey = Rgb::hex(0x50545F);
    let top = g.common(&[TRUNK], 0, 9).unwrap_or(grey);
    let (under, legs) = (g.common(&[OVER_TRUNK], 0, 12).unwrap_or(top), g.common(&[LEG_R, LEG_L], 0, 8).unwrap_or(grey));
    let shoes = g.common(&[LEG_R, LEG_L], 10, 12).unwrap_or(Rgb::hex(0x34363F));
    let c = |base: Rgb, second: Rgb, weave: Weave| Cloth { base: hue(base), second: hue(second), weave, print: Print::None, worn: 0.05, seed: (g.id % 9973) as i32 };
    let s = w::Sewn::default();
    o.top = Some(w::Piece { how: w::Sewn { kind: w::Kind::Tee, neck: w::Nk::High, zip: true, ..s }, hem: b.hip_y + 7.0 * k, arm: at.arm(WRIST - 0.3), panel: w::Panel::Sides, ..w::Piece::plain(c(top, under, Weave::Plain)) });
    o.bottom = Some(w::Piece { how: w::Sewn { seams: true, ..s }, top: at.trunk(7.55), leg: Some(at.leg(11.2)), ..w::Piece::plain(c(legs, legs, Weave::Canvas)) });
    o.shoes = Some(w::Piece { how: w::Sewn { shoe: Some(w::Shoe::Boot), ..s }, leg: Some(at.leg(9.0)), metal: hex(STEEL), ..w::Piece::plain(c(shoes, legs, Weave::Leather)) });
}

// ------------------------------------------------------------------------------------------------- on the head
pub fn hat_form(f: Form) -> Option<Hat> {
    Some(match f {
        Form::Cap => Hat::Cap, Form::Beanie => Hat::Beanie, Form::WideBrim => Hat::WideBrim, Form::Straw => Hat::Straw, Form::TopHat => Hat::TopHat, Form::Helmet => Hat::Helmet, Form::Hard => Hat::Hard, Form::Kabuto => Hat::Kabuto, Form::Beret => Hat::Beret, Form::Bonnet => Hat::Bonnet, Form::HoodUp => Hat::HoodUp,
        Form::Crown => Hat::Crown, Form::Headset => Hat::Headset, Form::Tricorn => Hat::Tricorn, Form::Coif => Hat::Coif, Form::Fedora => Hat::Fedora, Form::Lobes => Hat::Lobes, Form::Folded => Hat::Folded,
        _ => return None,
    })
}
/// The hat of somebody: its shape, its cloth, its metal, and what is on it (and does that stand in for it?).
pub fn hat(p: &PersonLook, small: bool) -> Option<(Hat, Cloth, Hue, Option<OnHat>, bool)> {
    let g = p.outfit.get(Slot::Hat)?;
    let d = g.def();
    let by = custom(g, Custom::of(p.outfit.custom));
    let on = if small { None } else { c::on_hat(by, d, g.seed) };
    macro_rules! same { ($q:expr; $($n:ident)*) => { match $q { $(c::OnHat::$n => OnHat::$n),* } } }
    Some((hat_form(d.form)?, cloth(g), hex(c::shop(by).metal.unwrap_or(BRASS)), on.map(|(q, _)| same!(q; Wheat Ribbon Gauges SunDisc Antlers Flowers Plume Tiara Phones Horns Candle Cat Halo)), on.is_some_and(|q| q.1)))
}
/// And what they wear before their face.
pub fn face(p: &PersonLook) -> Option<(OnFace, Cloth, Hue)> {
    let g = p.outfit.get(Slot::Face)?;
    let w = match g.def().form { Form::Glasses => OnFace::Glasses, Form::Round => OnFace::Round, Form::Shades => OnFace::Shades, Form::Goggles => OnFace::Goggles, Form::Monocle => OnFace::Monocle, Form::Patch => OnFace::Patch, Form::Mask => OnFace::Mask, Form::Visor => OnFace::Visor, Form::Bandana => OnFace::Bandana, Form::Respirator => OnFace::Respirator, _ => return None };
    Some((w, cloth(g), blend(hex(BRASS), hue(g.a), 0.4)))
}
