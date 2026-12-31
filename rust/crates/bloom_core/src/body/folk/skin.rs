//! The body under the clothes: the figure, its skin, and the plain layer that never comes off it.
//!
//! The figure is built in blocks: a trunk that goes in and out as a trunk does, limbs that taper from joint to joint and bend there, hands that are an arm's plain end until they close on
//! something, and feet with toes to push off from. Its skin is patches of a few close tones, warm where blood is near, with a shade that goes to rose and not to grey; and where bone and
//! muscle lie near the surface, a line of light or two.
//!
//! Next to the skin there is something on everybody, always ([`under_layer`]): it is painted into them and is no garment, so nothing takes it off, neither they nor anybody else, nor a
//! wound. Whatever of their own they have on there is painted over it.

use super::dye::*;
use super::maker::*;
use super::rings::*;
use super::sheet::*;
use crate::body::wardrobe::{Fabric, Garment, Neckline, Pattern};
use glam::Vec3;

/// The figure itself.
pub fn figure(k: &mut Maker) {
    let (rings, plots, m) = (k.r.clone(), k.s.plots, k.m().clone());
    k.loft(&Loft { top: true, bottom: true, face: true, ..Loft::new(J::Head, &rings.head.0, Skin::Plot(plots.head, false)) });
    // the neck: a strip of its own, from the collar up
    if let Some(r) = k.s.rect(12.0, 2.0) {
        let (skin, rose, seed) = (k.skin, k.rose, k.seed);
        k.s.fill(r, |t| Some(mix(ramp(skin, 0.01 - if t.fy < 2 { 0.1 } else { 0.0 } + patch(t.fx, t.fy, seed + 12, 2, 2) * 0.03), rose, if t.fy < 2 { 0.22 } else { 0.08 })));
        let f: Faces = [Some([r[0], r[1], 2.0, r[3]]), Some([r[0] + 2.0, r[1], 4.0, r[3]]), Some([r[0] + 6.0, r[1], 2.0, r[3]]), Some([r[0] + 8.0, r[1], 4.0, r[3]]), None, None];
        let (w, d) = (m.neck_w, m.neck_w * 0.86);
        let v = [Ring::new(0.0, m.neck_h + 0.3, w, -d * 0.5, d * 0.5, of_two(J::Head, 0.6, J::Neck, 0.4)).dark(0.7), Ring::new(1.0, -0.7, w * 1.06, -d * 0.52, d * 0.52, of_two(J::Neck, 0.4, J::Chest, 0.6)).dark(0.92)];
        k.loft(&Loft::new(J::Neck, &v, Skin::Faces(f)));
        k.s.laid.push(Laid { slot: crate::body::wardrobe::Slot::Neck, on: On::Head, sides: [f[0], f[1], f[2], f[3]], rows: [8.0, 9.0] });
    }
    k.loft(&Loft { top: true, bottom: true, ..Loft::new(J::Hips, &rings.trunk.0, Skin::Plot(plots.body, false)) });
    for s in 0..2 {
        let inner = if s == 0 { Side::Right } else { Side::Left };
        k.loft(&Loft { top: true, bottom: true, ao: Some(&|f, _| if f == inner { 0.9 } else { 1.0 }), ..Loft::new(J::Shoulder(s), &rings.arms[s].0, Skin::Plot(plots.arms[s], false)) });
        k.loft(&Loft { ao: Some(&|f, q| if f == inner && q.r < 8.0 { 0.84 } else { 1.0 }), ..Loft::new(J::Hip(s), &rings.legs[s].0, Skin::Plot(plots.legs[s], false)) });
        feet(k, s, 0.0, 0.0, None);
        // (the thumb lies inside the hand while that hangs, and comes out round whatever it closes on)
        let (h, p) = (m.hand(), plots.arms[s]);
        let (u, y) = (p.base[0], p.base[1] + p.d);
        let r = Some([u + p.d, y + 10.4, 1.0, 1.2]);
        k.piece(J::Thumb(s), Vec3::new(0.0, -h.palm * 0.4, 0.42), Vec3::new(h.wide * 0.42, h.palm + h.first * 0.9, 0.9), &[r, r, r, r, None, Some([u + p.d, y + 11.0, 1.0, 1.0])], Set { taper: [0.86; 2], ..Set::default() });
    }
}

/// A foot in two blocks, heel to ball and the toes, as a shoe takes them too: so much larger, and so much higher. `faces`: what is on them, heel and toes; a bare one has its own skin.
pub fn feet(k: &mut Maker, s: usize, grow: f32, high: f32, faces: Option<[Faces; 2]>) {
    let (q, p) = (k.m().foot(), k.s.plots.legs[s]);
    let (l1, l2) = (q.heel - q.ball + grow, q.ball - q.toe + grow);
    let [heel, toe] = faces.unwrap_or_else(|| {
        let ([u, v], w, d) = (p.base, p.w, p.d);
        let y = v + d;
        // (its sides are the lowest rows of the leg's own, and its sole is the end of it)
        let f = |a: f32, b: f32| -> Faces { [Some([u + a, y + 10.8, b - a, 1.2]), Some([u + d, y + 11.0, w, 1.0]), Some([u + d + w + (d - b), y + 10.8, b - a, 1.2]), Some([u + 2.0 * d + w, y + 10.8, w, 1.2]), Some([u + d, y + 10.2, w, 0.9]), Some([u + d + w, v, w, d])] };
        [f(0.0, 2.8), f(2.8, 4.0)]
    });
    k.piece(J::Ankle(s), Vec3::new(0.0, (q.high + high) * 0.5, q.ball + l1 * 0.5), Vec3::new(q.wide + grow * 2.0, q.high + high, l1), &heel, Set { skip: &[Side::Front], ..Set::default() });
    k.piece(J::Toe(s), Vec3::new(0.0, (q.low + high) * 0.5, -l2 * 0.5), Vec3::new(q.wide + grow * 2.0, q.low + high, l2 + 0.04), &toe, Set { skip: &[Side::Back], ..Set::default() });
}

/// Paint all of it.
pub fn bare(k: &mut Maker) {
    let (skin, warm, rose, seed, m) = (k.skin, k.warm, k.rose, k.seed, k.m().clone());
    let lean = (0.5 - m.fat * 5.0).clamp(0.0, 1.0);
    let mus = (m.build * 0.6 + (0.02 - m.fat) * 4.0 + 0.2).clamp(0.0, 1.0) * m.grow;
    let kid = 1.0 - m.grow;
    let p = k.s.plots;
    for (limb, plot) in [(false, p.head), (false, p.body), (true, p.arms[0]), (true, p.arms[1]), (true, p.legs[0]), (true, p.legs[1])] {
        k.s.paint(&plot.faces(false), |t| {
            let side = !t.side.end();
            let v = if side { t.fy as f32 / t.fh as f32 } else { 0.5 };
            let c = ((t.fx as f32 + 0.5) / t.fw as f32 - 0.5).abs() * 2.0;
            let tone = [-0.03, 0.02, -0.03, -0.02, 0.05, -0.24][t.side.i()] + patch(t.x, t.y, seed + 5, 2, 2) * 0.045 + if side { if c < 0.3 { 0.05 } else if c > 0.8 { -0.09 } else if c > 0.55 { -0.03 } else { 0.0 } } else { 0.0 };
            let col = ramp(skin, tone);
            // (rose where a limb begins, paler down it: the forearm, the shin)
            Some(if side { mix(col, rose, if limb { 0.16 * (1.0 - v) } else { 0.07 * v } + if patch(t.x + 40, t.y, seed + 6, 2, 2) > 0.6 { 0.07 } else { 0.0 }) } else { col })
        });
    }
    let lit = |s: &mut Sheet, p: &Plot, side: Side, f: &dyn Fn(f32, i32, i32) -> f32| Sheet::side(p, false, side, None, |t| s.lit(t.x, t.y, f(t.fx as f32, t.fy, t.fw)));
    let blush = |s: &mut Sheet, p: &Plot, side: Side, f: &dyn Fn(i32, i32, i32) -> f32| Sheet::side(p, false, side, None, |t| s.tint(t.x, t.y, warm, f(t.fx, t.fy, t.fw)));
    let s = &mut k.s;
    // the trunk before: collarbones, the hollow between them, ribs on the thin, the stomach's lines on the strong
    lit(s, &p.body, Side::Front, &|x, y, _| {
        let m2 = (x - 7.5).abs();
        let mut k = 0.0;
        if y == 2 && m2 > 1.4 && m2 < 6.0 { k -= 0.1 * (1.0 - kid * 0.6); }
        if y == 1 && m2 > 1.4 && m2 < 6.0 { k += 0.08; }
        if m2 < 1.0 && (y == 1 || y == 2) { k -= 0.08; }
        if m.masc > 0.4 && y == 8 && m2 > 0.6 && m2 < 6.4 { k -= 0.06 + mus * 0.08; }
        if m.masc > 0.4 && y > 3 && y < 7 && m2 > 1.5 && m2 < 5.0 { k += 0.03 + mus * 0.03; }
        if (y == 10 || y == 12) && m2 > 4.0 && m2 < 7.0 { k -= 0.08 * lean; }
        if mus > 0.35 && m2 < 3.4 && y > 9 && y < 18 { k += if m2 < 0.6 || y == 12 || y == 15 { -0.08 * mus } else if m2 > 1.0 { 0.035 * mus } else { 0.0 }; }
        if y == 17 && m2 < 1.0 { k -= if x == 7.0 { 0.24 } else { 0.1 }; }
        if m.soft > 0.1 && y == 18 && m2 < 5.5 { k -= 0.1; }
        k
    });
    // ... and behind: the spine, the shoulder blades
    lit(s, &p.body, Side::Back, &|x, y, _| {
        let m2 = (x - 7.5).abs();
        let mut k = 0.0;
        if m2 < 1.0 && y > 1 && y < 18 { k -= 0.06; }
        if m2 > 1.0 && m2 < 2.4 && y > 8 && y < 17 { k += 0.025; }
        let r = ((m2 - 3.8) * 1.05).hypot((y - 6) as f32 * 0.8);
        if r > 1.8 && r < 2.7 && (y > 5 || m2 < 3.2) { k -= 0.07 * (0.6 + lean * 0.6); } else if r < 1.2 { k += 0.04; }
        if m.soft > 0.14 && (y == 11 || y == 15) && m2 > 3.0 { k -= 0.07; }
        k
    });
    for f in [Side::Right, Side::Left] { lit(s, &p.body, f, &|x, y, w| if (y == 9 || y == 11) && x > 0.0 && x < (w - 1) as f32 { -0.07 * lean } else { 0.0 }); }
    // the limbs: the arm's muscle, warm elbows, knuckles and nails; the kneecap, the shin, the calf, the ankle bones, toes
    for (i, a) in p.arms.iter().enumerate() {
        let (out, inn) = if i == 1 { (Side::Right, Side::Left) } else { (Side::Left, Side::Right) };
        lit(s, a, Side::Front, &|x, y, w| if y > 3 && y < 9 && x > 0.0 && x < (w - 1) as f32 { 0.03 * mus } else { 0.0 } + if y == 9 { -0.06 * mus } else { 0.0 });
        lit(s, a, out, &|_, y, _| if y == 5 { -0.07 * mus } else { 0.0 });
        blush(s, a, Side::Back, &|x, y, w| if (11..=13).contains(&y) && x > 0 && x < w - 1 { 0.42 } else { 0.0 });
        blush(s, a, out, &|_, y, _| if y == 21 { 0.4 } else { 0.0 });
        lit(s, a, out, &|_, y, _| if y == 23 { 0.24 } else { 0.0 });
        blush(s, a, inn, &|_, y, _| if y >= 20 { 0.3 } else { 0.0 });
        blush(s, a, Side::Front, &|_, y, _| if y >= 22 { 0.3 } else { 0.0 });
    }
    for l in &p.legs {
        lit(s, l, Side::Front, &|x, y, w| {
            let m = (x - (w - 1) as f32 * 0.5).abs();
            (if (y == 11 || y == 12) && m < 1.6 { 0.07 } else { 0.0 }) + (if y == 13 && m < 2.6 { -0.09 } else { 0.0 }) + (if y > 13 && y < 21 && m < 1.0 { 0.05 } else { 0.0 }) + if y > 2 && y < 9 && (m - 1.5).abs() < 0.6 { -0.05 * mus } else { 0.0 }
        });
        blush(s, l, Side::Front, &|x, y, w| if (11..=13).contains(&y) && x > 1 && x < w - 2 { 0.36 } else if y == 23 { 0.34 } else { 0.0 });
        lit(s, l, Side::Back, &|x, y, w| (if y == 12 { -0.08 } else { 0.0 }) + if y > 17 && y < 22 && (x - (w - 1) as f32 * 0.5).abs() < 1.0 { 0.05 } else { 0.0 });
        for f in [Side::Right, Side::Left] { lit(s, l, f, &|x, y, w| if y == 20 && x > w as f32 * 0.35 && x < w as f32 * 0.65 { 0.12 } else { 0.0 }); }
        lit(s, l, Side::Front, &|x, y, _| if y == 23 && x as i32 % 2 == 1 { -0.2 } else { 0.0 });
        blush(s, l, Side::Bottom, &|_, _, _| 0.6);
    }
    // freckles go with the face's: over the shoulders and the arms
    let freckle = k.look.pheno.freckle;
    if freckle > 0.3 {
        let dot = mix(skin, tint(158.0, 92.0, 58.0), 0.5);
        for (plot, r1) in [(&p.body, 2.5), (&p.arms[0], 5.0), (&p.arms[1], 5.0)] { Sheet::band(plot, false, 0.0, r1, |t| if noise(t.sx, t.sy, seed + 77) < 0.09 * freckle { s.tint(t.x, t.y, dot, 0.42) }); }
    }
    if m.age > 60.0 { for a in &p.arms { Sheet::band(a, false, 6.0, 12.0, |t| if noise(t.sx, t.sy, seed + 78) < 0.05 { s.tint(t.x, t.y, tint(154.0, 106.0, 76.0), 0.35) }); } }
    if m.masc > 0.5 && k.look.pheno.beard > 0.42 && m.age > 19.0 {
        let hair = of(crate::body::tone::hair(&k.look.pheno, m.age));
        for a in &p.arms { Sheet::band(a, false, 6.5, 9.5, |t| if noise(t.sx, t.sy >> 1, seed + 8) < 0.26 { s.tint(t.x, t.y, hair, 0.2) }); }
        for l in &p.legs { Sheet::band(l, false, 4.0, 10.0, |t| if noise(t.sx, t.sy >> 1, seed + 9) < 0.24 { s.tint(t.x, t.y, hair, 0.18) }); }
    }
}

/// A cloth of theirs.
pub fn cloth(g: &Garment, way: Way) -> Cloth {
    Cloth::new(of(g.a), of(g.b), print(g.pat), g.quality, g.seed, way)
}
pub fn print(p: Pattern) -> Print {
    match p {
        Pattern::Solid | Pattern::Panel | Pattern::Yoke | Pattern::Hazard | Pattern::Quilt => Print::None,
        Pattern::StripeH => Print::Stripes, Pattern::StripeV => Print::Pinstripe, Pattern::Plaid => Print::Plaid, Pattern::Check => Print::Check, Pattern::Dots => Print::Dots, Pattern::Floral => Print::Floral,
        Pattern::Camo => Print::Camo, Pattern::Chevron => Print::Chevron, Pattern::Circuit => Print::Circuit, Pattern::Brocade => Print::Diamond, Pattern::Ribs => Print::Ribs,
    }
}
pub fn weave(f: Fabric) -> Weave {
    match f {
        Fabric::Cotton | Fabric::Synthetic | Fabric::Stretch | Fabric::Rubber => Weave::Plain,
        Fabric::Linen => Weave::Linen, Fabric::Wool => Weave::Wool, Fabric::Knit => Weave::Knit, Fabric::Denim => Weave::Denim, Fabric::Leather => Weave::Leather, Fabric::Silk => Weave::Silk, Fabric::Fur => Weave::Fur, Fabric::Canvas => Weave::Canvas,
        Fabric::Mail => Weave::Mail, Fabric::Plate => Weave::Plate, Fabric::Straw => Weave::Straw, Fabric::Carapace => Weave::Scale,
    }
}

/// The plain layer that everybody has on next to their skin. It is painted into them: nothing can take it off, and there is nobody without it. A child has a vest and shorts, a woman a band
/// and briefs, a man shorts.
pub fn under_layer(k: &mut Maker) {
    const PLAIN: [u32; 8] = [0x6F7785, 0x8C8274, 0x5E6B66, 0x7A6E7E, 0xC8C0AE, 0x3C4048, 0xA9A090, 0x4E5A6C];
    let col = hex(PLAIN[(k.look.seed % 8) as usize]);
    let young = k.look.cond.age < 18.0;
    let c = Cloth::new(col, col, Print::None, 1, 3, Way { whole: true, span: [48.0, 24.0], low: 4.0, ..Way::default() });
    if young { shorts(k, &c, 3.4, false); vest(k, &c, Vest { hem: 9.6, sleeve: 0.0, neck: Neckline::Strap, lace: false }); } else if k.look.pheno.male { shorts(k, &c, 3.4, false) } else { briefs(k, &c, false); band_round(k, &c, false); }
}

/// What of their own they have on there.
pub fn linen(k: &mut Maker, g: &Garment) {
    let (d, young) = (g.def(), k.look.cond.age < 18.0);
    let q = d.cut;
    let c = cloth(g, Way { weave: weave(d.fabric), whole: true, span: [48.0, 24.0], low: 4.0, ..Way::default() });
    let lace = matches!(d.id, "bralette" | "camisole" | "chemise");
    match d.slot {
        crate::body::wardrobe::Slot::InnerBottom => if q.legs > 2.0 { shorts(k, &c, leg_row(q.legs).clamp(1.6, 6.0), d.id == "braies") } else { briefs(k, &c, false) },
        crate::body::wardrobe::Slot::InnerTop if q.hem < 9.0 && !young => if d.id == "chestwrap" { wound(k, &c) } else { band_round(k, &c, lace) },
        crate::body::wardrobe::Slot::InnerTop => vest(k, &c, Vest { hem: trunk_row(q.hem.max(12.0)).min(10.5), sleeve: arm_row(q.sleeve.max(0.0)), neck: q.neck, lace }),
        _ => {}
    }
}

fn edge(c: &Cloth) -> Tint {
    ramp(c.base, if lum(c.base) > 0.4 { -0.18 } else { 0.2 })
}
fn briefs(k: &mut Maker, c: &Cloth, lace: bool) {
    low(k, c, 9.4, 2.0, true, lace);
}
fn shorts(k: &mut Maker, c: &Cloth, legs: f32, loose: bool) {
    low(k, c, if loose { 8.4 } else { 9.0 }, legs, false, false);
}
/// From the waist over the hips and so far down the legs; `cut`: up over the hip at the sides.
fn low(k: &mut Maker, c: &Cloth, top: f32, legs: f32, cut: bool, lace: bool) {
    let p = k.s.plots;
    let s = &mut k.s;
    let mut put = |t: Tx| if let Some(q) = c.at(&t) { s.set(t.x, t.y, if lace && (t.sx + t.sy) % 3 == 0 { ramp(q, 0.25) } else { q }) };
    Sheet::band(&p.body, false, top, 12.0, &mut put);
    Sheet::side(&p.body, false, Side::Bottom, None, &mut put);
    for (i, l) in p.legs.iter().enumerate() {
        Sheet::band(l, false, 0.0, legs, |t| { let outer = (i == 1) == (t.side == Side::Right); if !(cut && t.sy > 1 && outer && !t.side.flat()) { put(t) } });
        Sheet::side(l, false, Side::Top, None, &mut put);
    }
    let e = edge(c);
    Sheet::band(&p.body, false, top, top + 0.5, |t| s.set(t.x, t.y, e));
    if !cut { for l in &p.legs { Sheet::band(l, false, legs - 0.5, legs, |t| s.set(t.x, t.y, e)); } }
}
/// A band right round, high enough before and behind to be a garment, and two straps over the shoulders.
fn band_round(k: &mut Maker, c: &Cloth, lace: bool) {
    let (p, s) = (k.s.plots, &mut k.s);
    let mut put = |t: Tx| if let Some(q) = c.at(&t) { s.set(t.x, t.y, if lace && (t.sx + t.sy) % 3 == 0 { ramp(q, 0.22) } else { q }) };
    let strap = |t: &Tx| matches!(t.fx, 3 | 4 | 11 | 12);
    Sheet::band(&p.body, false, 1.5, 5.2, &mut put);
    Sheet::band(&p.body, false, 0.0, 1.5, |t| if t.side.flat() && strap(&t) { put(t) });
    Sheet::side(&p.body, false, Side::Top, None, |t| if strap(&t) { put(t) });
    let e = edge(c);
    Sheet::band(&p.body, false, 4.7, 5.2, |t| s.set(t.x, t.y, e));
}
/// The same, wound round and round.
fn wound(k: &mut Maker, c: &Cloth) {
    let (p, s) = (k.s.plots, &mut k.s);
    Sheet::band(&p.body, false, 1.5, 5.4, |t| if let Some(q) = c.at(&t) { s.set(t.x, t.y, if (t.sy + (t.sx >> 3)) % 3 == 0 { ramp(q, -0.13) } else { q }) });
}
#[derive(Clone, Copy)]
struct Vest { hem: f32, sleeve: f32, neck: Neckline, lace: bool }
fn vest(k: &mut Maker, c: &Cloth, v: Vest) {
    let (p, s) = (k.s.plots, &mut k.s);
    let mut put = |t: Tx| if let Some(q) = c.at(&t) { s.set(t.x, t.y, if v.lace && (t.sx + t.sy) % 3 == 0 { ramp(q, 0.22) } else { q }) };
    let tank = v.neck == Neckline::Strap;
    let open = |t: &Tx| {
        let m = (t.fx as f32 - 7.5).abs();
        match v.neck {
            Neckline::Strap => t.sy < 4 && t.side.flat() && (m < 3.6 && t.sy < 3 || t.sy < 2 && m > 5.6) || t.sy < 3 && !t.side.flat(),
            Neckline::Scoop if t.side == Side::Front => t.sy < 3 && m < 3.8 - t.sy as f32 * 0.8,
            Neckline::Square if t.side == Side::Front => t.sy < 4 && m < 4.0,
            Neckline::Wrap | Neckline::Vee if t.side == Side::Front => (t.sy as f32) < 5.0 - m * 1.3,
            _ => false,
        }
    };
    Sheet::band(&p.body, false, 0.0, v.hem, |t| if !open(&t) { put(t) });
    Sheet::side(&p.body, false, Side::Top, None, |t| if !tank || (2..5).contains(&t.fx) || (11..14).contains(&t.fx) { put(t) });
    if v.sleeve > 0.4 {
        for a in &p.arms { Sheet::band(a, false, 0.0, v.sleeve, &mut put); Sheet::side(a, false, Side::Top, None, &mut put); }
        let e = edge(c);
        for a in &p.arms { Sheet::band(a, false, v.sleeve - 0.5, v.sleeve, |t| s.set(t.x, t.y, e)); }
    }
    if matches!(v.neck, Neckline::Turtle | Neckline::High) {
        let neck: Vec<Rect> = k.s.laid.iter().filter(|l| l.on == On::Head).flat_map(|l| l.sides).flatten().collect();
        for r in neck { let s = &mut k.s; Sheet::flat(r, Side::Front, &mut |t: Tx| if let Some(q) = c.at(&t) { s.set(t.x, t.y, if t.fy == 0 { ramp(q, -0.12) } else { q }) }); }
    }
}

/// Socks, stockings, wraps: on the legs, over the skin and under everything else.
pub fn hose(k: &mut Maker, g: &Garment) {
    let d = g.def();
    let (wraps, sheer, tabi) = (d.id == "footwraps", d.id == "stockings" && g.seed % 3 != 0, d.id == "tabi");
    let c = cloth(g, Way { weave: if sheer { Weave::Plain } else if wraps { Weave::Linen } else { Weave::Rib }, span: [32.0, 24.0], ..Way::default() });
    let top = leg_row(d.cut.legs);
    let (skin, p) = (k.skin, k.s.plots);
    let s = &mut k.s;
    let first = (top * U as f32).round() as i32;
    let cuff = g.seed % 2 == 0 && !wraps && !tabi && d.id != "leggings";
    for (i, l) in p.legs.iter().enumerate() {
        Sheet::band(l, false, top, 12.0, |t| {
            let Some(mut q) = c.at(&t) else { return };
            if wraps && (t.sy + (t.sx >> 2)) % 3 == 0 { q = ramp(q, -0.2); }
            if tabi && t.side == Side::Front && t.sy >= 21 && t.fx == if i == 1 { t.fw - 3 } else { 2 } { q = ramp(q, -0.4); }
            if cuff && (first..first + 3).contains(&t.sy) { q = ramp(q, -0.3); }
            if t.sy == first { q = ramp(q, -0.14); }
            s.set(t.x, t.y, if sheer { mix(skin, q, 0.55) } else { q });
        });
        Sheet::side(l, false, Side::Bottom, None, |t| if let Some(q) = c.at(&t) { s.set(t.x, t.y, if sheer { mix(skin, q, 0.6) } else { ramp(q, -0.1) }) });
    }
}
