#!/usr/bin/env python3
# the few lines that `droid::pieces` needs in files that others wrote; run with the folder of the sources as argument. Does nothing twice.
import sys
R=sys.argv[1]
def sub(f,a,b,n=1):
    p=f'{R}/{f}'; t=open(p).read()
    if b in t: return
    assert t.count(a)>=1, (f,a[:80])
    open(p,'w').write(t.replace(a,b,n))
sub('body/mesh.rs','''/// Unindexed quads while building; welded at the end.
#[derive(Default, Clone)]
pub struct Builder {
    pub v: Vec<V>,
}''','''/// What a stretch of hair is, for whoever has to take a head apart again (`droid::pieces`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hair {
    /// what the locks are sewn to
    Sewn,
    /// one lock of it
    Lock,
    /// a ribbon, a comb: whatever has been tied into it
    Tied,
}

/// Unindexed quads while building; welded at the end.
#[derive(Default, Clone)]
pub struct Builder {
    pub v: Vec<V>,
    /// which of it is hair: from which corner to which. Nothing that is drawn goes by it
    pub hair: Vec<(u32, u32, Hair)>,
}''')
sub('body/mesh.rs','''impl Builder {
    /// Counter-clockwise when seen from outside.''','''impl Builder {
    /// Everything since `from` is that sort of hair.
    pub fn is_hair(&mut self, from: usize, what: Hair) {
        self.hair.push((from as u32, self.v.len() as u32, what));
    }
    /// Counter-clockwise when seen from outside.''')
# ---- wigs
sub('droid/wig.rs','''    if w.cap > 0.0 && keep > 0.45 {
        let t = 0.62 * k * w.cap;''','''    let sewn = m.b.v.len();
    if w.cap > 0.0 && keep > 0.45 {
        let t = 0.62 * k * w.cap;''')
sub('droid/wig.rs','''        m.b.cap(&low, t * 0.6, false, W::one(B::Head), v(HEAD_BOT), Vec2::splat(13.0));
    }
    let full''','''        m.b.cap(&low, t * 0.6, false, W::one(B::Head), v(HEAD_BOT), Vec2::splat(13.0));
        m.b.is_hair(sewn, Hair::Sewn);
    }
    let full''')
sub('droid/wig.rs','''            if hash01(seed, &[i as i64, *q as i64, 0xBA1D]) <= keep {
                m.lock(l, *q, full, c.wig_curl, c.wig_long);
            }''','''            if hash01(seed, &[i as i64, *q as i64, 0xBA1D]) <= keep {
                let at = m.b.v.len();
                m.lock(l, *q, full, c.wig_curl, c.wig_long);
                m.b.is_hair(at, Hair::Lock);
            }''')
sub('droid/wig.rs','''            if hash01(seed, &[i as i64, *q as i64, 0xBA1E]) <= keep {
                m.lock(l, *q, full, c.wig_curl, c.wig_long);
            }''','''            if hash01(seed, &[i as i64, *q as i64, 0xBA1E]) <= keep {
                let at = m.b.v.len();
                m.lock(l, *q, full, c.wig_curl, c.wig_long);
                m.b.is_hair(at, Hair::Lock);
            }''')
# ---- nandroids: what is tied into it
sub('droid/nan.rs','''Dab::Joint, &|_| h);
    pins(k, a);
}''','''Dab::Joint, &|_| h);
    let at = k.b.v.len();
    pins(k, a);
    k.b.is_hair(at, Hair::Tied);
}''')
# ---- fembots: what it is sewn to
sub('droid/fem.rs','''        if sewn {
            scalp(k, a);
        }''','''        if sewn {
            scalp(k, a);
            k.b.is_hair(from, Hair::Sewn);
        }''')
# ---- and what `form` has in hand
sub('droid/form.rs','const FACET: f32 = 2.0;\n\nstruct Made {\n    body: Builder,\n    face: Builder,\n    atlas: Canvas,\n    shape: Shape,\n    rest: Rest,\n}','pub(super) const FACET: f32 = 2.0;\n\npub(super) struct Made {\n    pub body: Builder,\n    pub face: Builder,\n    pub atlas: Canvas,\n    pub shape: Shape,\n    pub rest: Rest,\n}')
sub('droid/form.rs','\nfn make(f: &Figure, look: Option<&PersonLook>, seed: u64) -> Made {','\npub(super) fn make(f: &Figure, look: Option<&PersonLook>, seed: u64) -> Made {')
sub('droid/form.rs','\nfn face_of(f: &Figure, seed: u64) -> FaceLook {','\npub(super) fn face_of(f: &Figure, seed: u64) -> FaceLook {')
sub('droid/form.rs','use serde::{Deserialize, Serialize};\n','use serde::{Deserialize, Serialize};\n\npub use super::pieces::{kit_of, HeadKit, Strokes};\n')
sub('droid/mod.rs','pub mod paws;\n','pub mod paws;\npub mod pieces;\n')
sub('droid/nan.rs','use crate::body::mesh::W;','use crate::body::mesh::{Hair, W};')
sub('droid/fem.rs','use crate::body::mesh::{V, W, WHITE};','use crate::body::mesh::{Hair, V, W, WHITE};')
print('ok')
