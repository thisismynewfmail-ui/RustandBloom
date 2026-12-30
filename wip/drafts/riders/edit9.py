# weapons that are somebody's arm: how a hand takes hers, and what her lid does
import sys
R=sys.argv[1]+'/rust/crates/'
def ed(f,*prs):
    p=R+f; t=open(p).read()
    for a,b in prs:
        n=t.count(a)
        if n!=1: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed('bloom_core/src/anim/wield.rs',
 ("""    /// how this one carries things: any number
    pub manner: u8,
}
impl Grasp {""","""    /// how this one carries things: any number
    pub manner: u8,
    /// of whoever has been made into it: she has shut her eye; and how much afraid she is, 0 .. 1
    pub shut: bool,
    pub fear: f32,
}
impl Grasp {"""),
 ("""shots: 0, blood: 0.0, left: false, manner: 0 }
""","""shots: 0, blood: 0.0, left: false, manner: 0, shut: false, fear: 0.0 }
"""),
 ("""    /// where a lash is while it is out: one point more than it has lengths, in the body's space
    pub lash: Option<Vec<Vec3>>,
}
""","""    /// where a lash is while it is out: one point more than it has lengths, in the body's space
    pub lash: Option<Vec<Vec3>>,
    /// how much afraid whoever is in it is, 0 .. 1
    pub fear: f32,
}
"""),
 ("""    hung: (Vec3, Vec3, f32, f32),
""","""    hung: (Vec3, Vec3, f32, f32),
    /// how far the lid is up, before the eye of whoever has been made into it
    lid: f32,
"""),
 ("""hung: Default::default(), last: None, shown: None,""","""hung: Default::default(), lid: 0.0, last: None, shown: None,"""),
 ("""        let fist = |p: Vec3, q: Quat| (p, q * rx(if stood { 90.0 } else { 90.0 - f.at.rake }));
""","""        // (what is itself as thick as a hand is taken from outside: `Points::palm`)
        let palm = f.at.palm * TEXEL;
        let fist = |p: Vec3, q: Quat| (p + q * v3(if main == 1 { palm.x } else { -palm.x }, palm.y, palm.z), q * rx(if stood { 90.0 } else { 90.0 - f.at.rake }));
"""),
 ("""            st.slip[main] = slip;
""","""            st.slip[main] = slip;
            if palm.x > 0.0 {
                self.closes_round(pose, fr, side(main), k);
            }
"""),
 ("""            let at = p + turn * v3(side * 0.95, -0.5, -0.55) * self.shape.s;
""","""            // (and where there is another hand between the two, on the far side of that)
            let at = p + turn * v3(side * (0.95 * self.shape.s).max(f.at.palm.x * TEXEL), -0.5 * self.shape.s, -0.55 * self.shape.s);
"""),
 ("""    /// After everything has been solved once more: one's own arms are put where they were, and the thumb of a hand that
""","""    /// Fingers round something that is as thick as a hand is, and the thumb over it.
    fn closes_round(&self, pose: &mut Pose, fr: &mut Frames, side: f32, w: f32) {
        let [.., fi, tb] = B::arm(side);
        pose.rot[fi.i()] = pose.rot[fi.i()].slerp(rz(-side * 66.0), w);
        pose.rot[tb.i()] = pose.rot[tb.i()].slerp(rz(-side * 24.0), w);
        for b in [fi, tb] {
            fr.one(&self.rest, pose, b.i());
        }
    }

    /// After everything has been solved once more: one's own arms are put where they were, and the thumb of a hand that
"""),
 ("""            for b in [ua, fa, ha, fi, tb] {
                self.frames.0[b.i()].translation += slip;
            }
""","""            for b in [ua, fa, ha, fi, tb] {
                self.frames.0[b.i()].translation += slip;
            }
            // (round another hand a thumb is a thumb)
            if self.arms.shown.as_ref().is_some_and(|s| s.piece.wrought != 0 && s.piece.frame().at.palm.x > 0.0) {
                continue;
            }
"""),
 ("""        // and a lash, while it is out
""","""        // of whoever has been made into it: the lid is up as long as it is meant for somebody, unless she has shut it; and it winks when it goes off
        if g.piece.wrought != 0 && c.flies() {
            let up = matches!(g.what, Do::Ready | Do::Aim | Do::Fire | Do::Warn) && !g.shut;
            st.lid += (up as i32 as f32 - st.lid) * (1.0 - (-dt / 0.05).exp());
            let wink = if g.what == Do::Fire { (1.0 - g.t / 0.02).clamp(0.0, 1.0) + ((g.t - 0.09) / 0.10).clamp(0.0, 1.0) } else { 1.0 };
            m.shares.both(if c == Class::Long { Bone::Cover } else { Bone::Hammer }, st.lid * wink.min(1.0));
        }
        // and a lash, while it is out
"""),
 ("""        st.shown = Some(Shown { lash, piece: g.piece,""","""        st.shown = Some(Shown { fear: g.fear, lash, piece: g.piece,"""),
)
ed('bloom_core/src/life/wield.rs',
 ("""    /// whoever has been made into it will not, just now (`wrought::trigger`)
    pub wont: bool,
}
""","""    /// whoever has been made into it will not, just now (`wrought::trigger`); she has shut her eye; and how much afraid she is
    pub wont: bool,
    pub shut: bool,
    pub fear: f32,
}
"""),
 ("""left: self.left, manner: self.manner })""","""left: self.left, manner: self.manner, shut: self.shut, fear: self.fear })"""),
)
ed('bloom_core/src/life/fight.rs',
 ("""        a.wield.wont = her.is_some_and(|h| h.would != Would::Yes);
        let mut r = a.rng.fork("trigger");
""","""        a.wield.is_told(her.as_ref());
        let mut r = a.rng.fork("trigger");
"""),
 ("""use super::wield::{Pull, Wield};
use super::wrought::trigger::Would;
""","""use super::wield::{Pull, Wield};
"""),
)
ed('bloom_godot/src/trigger.rs',
 ("""        self.wield.wont = self.her.is_some_and(|h| h.would != Would::Yes);
""","""        self.wield.is_told(self.her.as_ref());
"""),
)
ed('bloom_godot/src/arms.rs',
 ("""s.heat, 1.0, 1.2 + s.charge * 7.0).to_variant());""","""s.heat, 1.0, 1.2 + s.charge * 7.0 + s.fear * 4.0).to_variant());"""),
)
