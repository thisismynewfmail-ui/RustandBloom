R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_core/src/'
open(R+'droid/lining.rs','w').write('''//! What is under a skirt: the dark, and nothing else that anybody could see. Androids are hung up over galleries, laid on belts and carried past overhead, and people stand underneath and look up. So whatever
//! hangs from their hips is lined with black, and whatever is inside of it is as black as that, from a hand above the hem to the waist: there is no light in there. Of what one sees who stands before them nothing
//! is different, and nobody who was born has anything to do with it.

use crate::body::build::{self, Ctx};
use crate::body::drape::{self, Drape, Ring};
use crate::body::mesh::Builder;
use crate::body::shape::Shape;
use crate::body::wardrobe::Garment;
use glam::Vec3;
use std::ops::Range;

pub const BLACK: [u8; 4] = [0, 0, 0, 255];
/// So far above its hem it begins to be dark, and so far below its seam it is still on the body and hides everything, in rows of a leg.
const HEM: f32 = 1.6;
const SEAM: f32 = 3.0;
/// A garment has a skirt if that goes at least so far down: a tunic has none, it ends where trousers begin.
const LONG: f32 = 7.0;

/// Something that was cast round somebody's hips, all the way round: how high it begins to stand off them and how high its hem is, and how far out it is there (to the sides, in front, behind).
#[derive(Clone, Copy, Debug)]
pub struct Hung {
    pub y: [f32; 2],
    pub out: [[f32; 3]; 2],
}

/// Is that inside of a garment that is cut like this there, and not a part of it?
fn within(q: &Ring, p: Vec3) -> bool {
    let to = |v: f32, m: f32| (v.abs() / m.max(0.01)).powf(2.0 / q.round);
    to(p.x, q.wide) + to(p.z, if p.z < 0.0 { q.fore } else { q.back }) < 0.90
}
/// Has it a skirt that hangs all round, whoever wears it? (The skirts of a coat stand open in front.)
pub(super) fn has_one(g: &Garment) -> bool {
    g.def().cut.skirt >= LONG
}
/// It is lined; and whatever of all this (`inside`: which corners) is inside of it is dark.
pub(super) fn lines(b: &mut Builder, cx: &Ctx, g: &Garment, inside: &[Range<usize>]) {
    let q = g.def().cut;
    let cut = Drape { from: q.hem.min(14.0), len: q.skirt, flare: q.flare, bell: q.extra.uniform(), ..Drape::default() };
    let t = build::thickness(g.def(), cx.s.s);
    let (top, row) = (cx.s.torso(cut.from).y, drape::row(cx.s));
    for v in inside.iter().cloned().flatten().filter_map(|i| b.v.get_mut(i).map(|v| v as *mut _)) {
        // SAFETY: never two at a time, and nothing is put into the list meanwhile
        let v: &mut crate::body::mesh::V = unsafe { &mut *v };
        let r = (top - v.p.y) / row;
        if r > SEAM && r < cut.len - HEM && within(&cut.ring(cx.s, r, t), v.p) { v.c = BLACK; }
    }
    build::lining(b, cx, cut, t);
}
/// The same with one that is cast in one piece, or in two that overlap (`fem_brush::skirt`): those have a lining of their own.
pub(super) fn darkens(b: &mut Builder, s: &Shape, inside: Range<usize>) {
    let row = drape::row(s);
    for q in b.hung.clone() {
        for v in &mut b.v[inside.clone()] {
            let t = (q.y[0] - v.p.y) / (q.y[0] - q.y[1]).max(0.01);
            if t < 0.0 || v.p.y < q.y[1] + HEM * row { continue; }
            let [w, f, h] = std::array::from_fn(|i| q.out[0][i] + (q.out[1][i] - q.out[0][i]) * t);
            if within(&Ring { y: v.p.y, wide: w, fore: f, back: h, round: 0.7 }, v.p) { v.c = BLACK; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::build::build;
    use crate::body::shape::PX;
    use crate::droid::{Class, Droid};

    /// Whoever looks up at somebody in a skirt sees nothing: every corner of them that is inside of it, from a hand above the hem, is black. And whoever stands before them sees them as they always were: outside
    /// of it nothing is.
    #[test]
    fn under_a_skirt_it_is_dark() {
        let mut seen = 0;
        for (class, seed) in [(Class::Nandroid, 1u64), (Class::Nandroid, 5), (Class::Fembot, 2), (Class::Fembot, 9), (Class::Basic, 3)] {
            for id in ["maiddress", "sundress", "longskirt", "gown", "pleated"] {
                let p = crate::droid::form::dressed(&Droid::made(class, seed), id, seed);
                let m = build(&p);
                let Some(cut) = m.shape.drape else { continue };
                seen += 1;
                let (top, row) = (m.shape.torso(cut.from).y, drape::row(&m.shape));
                let mut dark = 0;
                for (p, c) in m.body.pos.iter().zip(&m.body.col) {
                    let p = Vec3::from(*p) * PX;
                    let r = (top - p.y) / row;
                    let g = cut.ring(&m.shape, r.clamp(0.0, cut.len), 0.0);
                    if r > SEAM + 0.5 && r < cut.len - HEM - 0.5 && within(&Ring { wide: g.wide * 0.8, fore: g.fore * 0.8, back: g.back * 0.8, ..g }, p) {
                        assert_eq!(c[..3], [0, 0, 0], "{class:?} in a {id}: {r:.1} rows down, {p}");
                        dark += 1;
                    }
                    if c[..3] == [0, 0, 0] { assert!(within(&Ring { wide: g.wide * 1.2, fore: g.fore * 1.2, back: g.back * 1.2, ..g }, p) || r < 0.0, "{class:?} in a {id}: black, and outside: {r:.1} rows down, {p}"); }
                }
                assert!(dark > 40, "{class:?} in a {id}: there is nothing in there ({dark})");
            }
        }
        assert!(seen >= 10, "hardly any of them can wear one ({seen})");
    }
}
''')
p=R+'droid/mod.rs'; s=open(p).read()
s=s.replace("pub mod labor;\n","pub mod labor;\npub mod lining;\n",1); open(p,'w').write(s)
p=R+'body/mesh.rs'; s=open(p).read()
s=s.replace('''    /// which of it is hair: from which corner to which. Nothing that is drawn goes by it
    pub hair: Vec<(u32, u32, Hair)>,
}
''','''    /// which of it is hair: from which corner to which. Nothing that is drawn goes by it
    pub hair: Vec<(u32, u32, Hair)>,
    /// what was cast round the hips of somebody who was made (`droid::lining`)
    pub hung: Vec<crate::droid::lining::Hung>,
}
''',1); open(p,'w').write(s)
p=R+'body/build.rs'; s=open(p).read()
s=s.replace("fn thickness(d: &Def, s: f32) -> f32 {","pub(crate) fn thickness(d: &Def, s: f32) -> f32 {",1)
a='''/// A piece lying on what hangs from the hips, and carried by it: an apron'''
assert a in s
s=s.replace(a,'''/// The inner side of such a shell, a hair inside of it, and black (`droid::lining`).
pub(crate) fn lining(b: &mut Builder, cx: &Ctx, cut: Drape, t: f32) {
    let s = cx.s;
    let net = s.drape.unwrap_or(cut);
    const N: usize = 24;
    let round = |i: usize| (N - i) as f32 / N as f32;
    let ring = |r: f32| -> Vec<V> {
        let q = cut.ring(s, r, t - 0.22 * s.s);
        (0..N).map(|i| {
            let p = Drape::at(&q, round(i));
            let (seam, mut v) = net.carry(s, round(i), p.y);
            if seam > 0.0 { (v[0], v[1].1) = ((B::Pelvis, seam), 0.0); }
            V { p, uv: Sw::Main.uv(Layer::Skin) + Vec2::splat(3.0), w: W::four(v), c: crate::droid::lining::BLACK }
        }).collect()
    };
    let rings: Vec<Vec<V>> = rows(2.0, cut.len - 0.3, 1.5).into_iter().map(ring).collect();
    for w in rings.windows(2) {
        for i in 0..N { let j = (i + 1) % N; b.quad(w[0][j], w[1][j], w[1][i], w[0][i]); }
    }
}

'''+a,1); open(p,'w').write(s)
p=R+'droid/fem_brush.rs'; s=open(p).read()
a='''                let m = |i: usize, j: usize| { let (p, w) = at(k, i, j, t); V { p, uv: uv + Vec2::new((j % 4) as f32 * 1.6 + 0.4, (i as f32 * 0.72) % 6.0), w, c: WHITE } };
'''
assert a in s
s=s.replace(a,'''                let c = if s < 0.0 { super::lining::BLACK } else { WHITE };
                let m = |i: usize, j: usize| { let (p, w) = at(k, i, j, t); V { p, uv: uv + Vec2::new((j % 4) as f32 * 1.6 + 0.4, (i as f32 * 0.72) % 6.0), w, c } };
''',1)
a='''    let (uf, ul) = (k.dab(face), k.dab(lining));
    let mut v: Vec<([V; 4], Vec3)> = vec![];
'''
assert a in s
s=s.replace(a,'''    // (half of one, and there is another half: whoever looks up sees neither what is under the one nor under the other)
    if c1 - c0 > 5.0 {
        let q = k.s.torso(HIP);
        let side = |g: f32| [q.hw, q.hf, q.hb].map(|a| a + (out + flare * drop * g) * u);
        k.b.hung.push(super::lining::Hung { y: [q.y, q.y - drop * u], out: [side(0.0), side(1.0)] });
    }
'''+a,1); open(p,'w').write(s)
p=R+'droid/form.rs'; s=open(p).read()
a='''    // straps, buckles and spectacles are coloured from the ordinary dabs of the skin layer
'''
assert a in s
s=s.replace(a,'''    let bare_to = b.v.len();
    super::lining::darkens(&mut b, &s, 0..bare_to);
'''+a,1)
a='''    for (slot, layer) in [(Slot::OuterBottom, Layer::Bottom), (Slot::OuterTop, Layer::Top), (Slot::FeetOuter, Layer::Over), (Slot::Hands, Layer::Over), (Slot::Jacket, Layer::Over)] {
        if let Some(g) = shown(slot) {
            build::wear(&mut b, &cx, g, layer, &gone, o);
            paint::garment(&mut cloth, layer, g);
        }
    }
'''
assert a in s
s=s.replace(a,'''    let mut worn = vec![(None, 0..bare_to)];
    for (slot, layer) in [(Slot::OuterBottom, Layer::Bottom), (Slot::OuterTop, Layer::Top), (Slot::FeetOuter, Layer::Over), (Slot::Hands, Layer::Over), (Slot::Jacket, Layer::Over)] {
        if let Some(g) = shown(slot) {
            let from = b.v.len();
            build::wear(&mut b, &cx, g, layer, &gone, o);
            paint::garment(&mut cloth, layer, g);
            worn.push((Some(slot), from..b.v.len()));
        }
    }
    // (and whoever looks up sees nothing)
    for slot in [Slot::OuterBottom, Slot::OuterTop] {
        let Some(g) = shown(slot).filter(|g| s.drape.is_some() && super::lining::has_one(g)) else { continue };
        let inside: Vec<_> = worn.iter().filter(|w| w.0.is_none() || w.0 == Some(Slot::FeetOuter) || slot == Slot::OuterTop && w.0 == Some(Slot::OuterBottom)).map(|w| w.1.clone()).collect();
        super::lining::lines(&mut b, &cx, g, &inside);
    }
''',1); open(p,'w').write(s)
