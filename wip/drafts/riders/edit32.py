# what is to be seen of whoever has been made into a weapon is reckoned in droid/wrought/weapon.rs; in motion's file only the places that ask for it are left
import sys,subprocess
ROOT=sys.argv[1]
SRC=ROOT+'/rust/crates/bloom_core/src/'
def ed(p,*prs):
    t=open(p).read()
    for a,b,*n0 in prs:
        want=n0[0] if n0 else 1
        n=t.count(a)
        if n!=want: print(f'!! {p[-40:]}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed(SRC+'anim/wield.rs',
 ("""    /// of whoever has been made into it: she has shut her eye; and how much afraid she is, 0 .. 1
    pub shut: bool,
    pub fear: f32,
""","""    /// what is to be seen of whoever has been made into it
    pub hers: Hers,
"""),
 ("left: false, manner: 0, shut: false, fear: 0.0 }","left: false, manner: 0, hers: Hers::default() }"),
 ("""    /// how much afraid whoever is in it is, 0 .. 1
    pub fear: f32,
""","""    pub hers: Hers,
"""),
 ("""    /// how far the lid is up, before the eye of whoever has been made into it
    lid: f32,
""",""),
 ("hung: Default::default(), lid: 0.0, last: None","hung: Default::default(), last: None"),
 ("""            if palm.x > 0.0 {
                self.closes_round(pose, fr, side(main), k);
            }
""","""            if palm.x > 0.0 {
                closes_round(pose, side(main), k).into_iter().for_each(|b| fr.one(&self.rest, pose, b.i()));
            }
"""),
 ("""        // of whoever has been made into it: the lid is up as long as it is meant for somebody, unless she has shut it; and it winks when it goes off
        if g.piece.wrought != 0 && c.flies() {
            let up = matches!(g.what, Do::Ready | Do::Aim | Do::Fire | Do::Warn) && !g.shut;
            st.lid += (up as i32 as f32 - st.lid) * (1.0 - (-dt / 0.05).exp());
            let wink = if g.what == Do::Fire { (1.0 - g.t / 0.02).clamp(0.0, 1.0) + ((g.t - 0.09) / 0.10).clamp(0.0, 1.0) } else { 1.0 };
            m.shares.both(if c == Class::Long { Bone::Cover } else { Bone::Hammer }, st.lid * wink.min(1.0));
        }
""","""        // the lid of whoever has been made into it
        if let Some((b, k)) = g.hers.lid_of(g) {
            m.shares.both(b, k);
        }
"""),
 ("st.shown = Some(Shown { fear: g.fear, lash,","st.shown = Some(Shown { hers: g.hers, lash,"),
 ("""    /// Fingers round something that is as thick as a hand is, and the thumb over it.
    fn closes_round(&self, pose: &mut Pose, fr: &mut Frames, side: f32, w: f32) {
        let [.., fi, tb] = B::arm(side);
        pose.rot[fi.i()] = pose.rot[fi.i()].slerp(rz(-side * 66.0), w);
        pose.rot[tb.i()] = pose.rot[tb.i()].slerp(rz(-side * 24.0), w);
        for b in [fi, tb] {
            fr.one(&self.rest, pose, b.i());
        }
    }

""",""),
 ("""use super::*;
use bloom_arms::kit::{Bone, Palm};
""","""use super::*;
use crate::droid::wrought::weapon::{closes_round, Hers};
use bloom_arms::kit::{Bone, Palm};
"""),
)
ed(SRC+'life/wield.rs',
 ("""    /// whoever has been made into it will not, just now (`wrought::trigger`); she has shut her eye; and how much afraid she is
    pub wont: bool,
    pub shut: bool,
    pub fear: f32,
""","""    /// whoever has been made into it will not, just now (`wrought::trigger`); she has shut her eye; and what is to be seen of her
    pub wont: bool,
    pub shut: bool,
    pub hers: Hers,
"""),
 ("manner: self.manner, shut: self.shut, fear: self.fear })","manner: self.manner, hers: self.hers })"),
)
ed(SRC+'life/wrought/trigger.rs',
 ("        self.fear = b.map_or(0.0, |b| b.fear);\n","        self.hers.fear = b.map_or(0.0, |b| b.fear);\n"),
)
ed(ROOT+'/rust/crates/bloom_godot/src/arms.rs',("s.fear * 4.0","s.hers.fear * 4.0"))
p=SRC+'droid/wrought/weapon.rs'
t=open(p).read()
if 'pub struct Hers' not in t:
    i=t.index('#[cfg(test)]')
    t=t[:i]+'''// ------------------------------------------------------------------ in somebody's hand

/// What is to be seen of whoever has been made into it, as long as somebody has it in hand: how far her lid is up, and how much afraid she is, 0 .. 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hers {
    pub lid: f32,
    pub fear: f32,
}
impl Hers {
    /// So much time goes by. The lid is up as long as it is meant for somebody, unless she has shut it.
    pub fn looks(&mut self, what: Do, shut: bool, dt: f32) {
        let up = matches!(what, Do::Ready | Do::Aim | Do::Fire | Do::Warn) && !shut;
        self.lid += (up as u8 as f32 - self.lid) * (1.0 - (-dt / 0.05).exp());
    }
    /// Which part of it is that lid, and how far it is up; it winks when it goes off. Nothing, for one that has none.
    pub fn lid_of(&self, g: &Grasp) -> Option<(Bone, f32)> {
        let c = g.piece.class;
        if g.piece.wrought == 0 || !c.flies() { return None }
        let wink = if g.what == Do::Fire { (1.0 - g.t / 0.02).clamp(0.0, 1.0) + ((g.t - 0.09) / 0.10).clamp(0.0, 1.0) } else { 1.0 };
        Some((if c == bloom_arms::Class::Long { Bone::Cover } else { Bone::Hammer }, self.lid * wink.min(1.0)))
    }
}
/// Fingers round something that is itself as thick as a hand is, and the thumb over it: on that side, and so far. Which two joints that were.
pub fn closes_round(pose: &mut Pose, side: f32, k: f32) -> [B; 2] {
    let [.., fi, tb] = B::arm(side);
    for (b, deg) in [(fi, 66.0f32), (tb, 24.0)] { pose.rot[b.i()] = pose.rot[b.i()].slerp(glam::Quat::from_rotation_z((-side * deg).to_radians()), k) }
    [fi, tb]
}

'''+t[i:]
    t=t.replace("use super::*;\nuse crate::droid::Class;\n","use super::*;\nuse crate::anim::wield::{Do, Grasp};\nuse crate::anim::Pose;\nuse crate::body::skeleton::B;\nuse crate::droid::Class;\n",1)
    open(p,'w').write(t)
