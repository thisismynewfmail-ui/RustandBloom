p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_core/src/droid/lining.rs'; s=open(p).read()
a=s.index("    for v in inside.iter().cloned()"); b=s.index("    build::lining(b, cx, cut, t);\n")
s=s[:a]+'''    for part in inside {
        for v in &mut b.v[part.clone()] {
            let r = (top - v.p.y) / row;
            if r > SEAM && r < cut.len - HEM && within(&cut.ring(cx.s, r, t), v.p) { v.c = BLACK; }
        }
    }
'''+s[b:]
a=s.index("#[cfg(test)]")
s=s[:a]+'''#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::build::{build, PersonLook};
    use crate::body::shape::{Condition, PX};
    use crate::body::wardrobe::{Garment, Outfit, Pattern};
    use crate::droid::form::{Cast, Figure};
    use crate::droid::{Class, Droid};
    use crate::rng::Rng;

    /// Whoever looks up at somebody in a skirt sees nothing: every corner of them that is well inside of it, from a hand above the hem, is black. And whoever stands before them sees them as they always were:
    /// nothing that is outside of it is.
    #[test]
    fn under_a_skirt_it_is_dark() {
        let mut seen = 0;
        for (class, model) in [(Class::Nandroid, 0u8), (Class::Nandroid, 1), (Class::Fembot, 0), (Class::Fembot, 1), (Class::Fembot, 2)] {
            for id in ["nanuniform", "sundress", "longskirt", "gown", "pleated"] {
                let d = Droid::new(class, model, &mut Rng::new(7 + model as u64));
                let mut outfit = Outfit::default();
                outfit.put(Garment::named(id, 0x4A66C4, 0xF2F0EC, Pattern::Solid, 1));
                let p = PersonLook { pheno: d.model().build.person(0.0), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit, seed: 5, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(std::sync::Arc::new(Figure::of(&d, Cast::plain(), 1.0))) };
                let m = build(&p);
                let Some(net) = m.shape.drape.filter(|q| q.len >= LONG) else { continue };
                seen += 1;
                let (top, row) = (m.shape.torso(net.from).y, drape::row(&m.shape));
                let sized = |g: &Ring, k: f32| Ring { wide: g.wide * k, fore: g.fore * k, back: g.back * k, ..*g };
                let mut dark = 0;
                for (at, c) in m.body.pos.iter().zip(&m.body.col) {
                    let at = Vec3::from(*at) * PX;
                    let r = (top - at.y) / row;
                    let g = net.ring(&m.shape, r.clamp(0.0, net.len), 0.0);
                    if r > SEAM + 0.5 && r < net.len - HEM - 0.5 && within(&sized(&g, 0.8), at) {
                        assert_eq!(c[..3], [0, 0, 0], "{class:?} {model} in a {id}: one sees something, {r:.1} rows down, at {at}");
                        dark += 1;
                    }
                    assert!(c[..3] != [0, 0, 0] || r > 0.0 && r < net.len && within(&sized(&g, 1.3), at), "{class:?} {model} in a {id}: it is black where anybody sees it, {r:.1} rows down, at {at}");
                }
                assert!(dark > 40, "{class:?} {model} in a {id}: there is nobody in there ({dark})");
            }
        }
        assert!(seen >= 15, "hardly any of them can wear one ({seen})");
    }
}
'''
open(p,'w').write(s)
