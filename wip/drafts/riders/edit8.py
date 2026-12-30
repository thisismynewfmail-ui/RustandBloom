# weapons that are somebody's arm: the gunsmith's side of it
import sys
R=sys.argv[1]+'/rust/crates/'
def ed(f,*prs):
    p=R+f; t=open(p).read()
    for a,b in prs:
        n=t.count(a)
        if n!=1: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed('bloom_arms/src/of.rs',
 ("""use crate::look::{self, Look};
use crate::paint::{blend, tidy, tone, Mat};
use std::collections::BTreeMap;
use std::sync::RwLock;
""","""use crate::look::{self, Look};
use crate::maker::Maker;
use crate::model::Model;
use crate::paint::{blend, tidy, tone, Mat};
use crate::piece::Piece;
use std::collections::BTreeMap;
use std::sync::{OnceLock, RwLock};
"""),
 ("""    /// out of the black house: steel for brass
    pub steel: bool,
}
""","""    /// out of the black house: steel for brass
    pub steel: bool,
    /// how many times nearer things are through that eye, in tenths; 0 is as through most of them
    pub glass: u8,
}
"""),
 ("""/// Another world has other numbers.
""","""/// Whoever can draw such a weapon as it is, out of her own arm: nobody in here has ever seen one. (`bloom_core::life::wrought::trigger`.)
pub type Draws = fn(&Piece) -> Option<Model>;
static DRAWS: OnceLock<Draws> = OnceLock::new();
pub fn is_drawn_by(f: Draws) {
    let _ = DRAWS.set(f);
}
pub fn drawn(p: &Piece) -> Option<Model> {
    if p.maker != Maker::Works { return None }
    DRAWS.get().and_then(|f| f(p))
}
/// Another world has other numbers.
"""),
 ("""(self.grade as u64) << 24 | (self.steel as u64) << 32""","""(self.grade as u64) << 24 | (self.steel as u64) << 32 | (self.glass as u64) << 40"""),
)
ed('bloom_arms/src/piece.rs',
 ("""    /// What the great works make of somebody: a weapon of that kind, this good (0 to 4). `print` says which limb it was, `no` is its number, and `heavy` if they were built to lift.
    pub fn great(class: Class, heavy: bool, grade: u8, print: u32, no: u32) -> Piece {
        let mut d = Dice::new(print as u64 ^ (no as u64) << 32 ^ 0x6EA7);
        let grade = grade.min(4);
""","""    /// What the great works make of somebody: a weapon of that kind, this good (0 to 4). `print` says which limb it was, `no` is its number, and `heavy` if they were built to lift.
    pub fn great(class: Class, heavy: bool, grade: u8, print: u32, no: u32) -> Piece {
        Piece::great_of(class, heavy, false, grade, print, no)
    }
    /// The same; `china`: out of somebody of that, whose first shot goes just where it is meant, and says little.
    pub fn great_of(class: Class, heavy: bool, china: bool, grade: u8, print: u32, no: u32) -> Piece {
        let grade = grade.min(4);
"""),
 ("""        } else {
            // (a barrel is a barrel: what there is round it is what the service puts there, and that in their own colours)
            part = Piece::forge(Maker::Union, class, grade, &mut d).part;
        }
""","""        } else {
            // (what one sees of it is her arm, and that is drawn by whoever has seen it: `of::drawn`)
            let v: &[&str] = match class {
                Class::Long => &["whole arm, palm up", "eye in a tube of brass"],
                Class::Revolver => &["forearm that breaks at the elbow", "eye under a hood"],
                Class::Shotgun => &["forearm of somebody built to lift", "eye under a hood"],
                _ if china => &["forearm", "eye under a hood", "cup of china", "cartridges in her hand"],
                _ => &["forearm", "eye under a hood", "cartridges in her hand"],
            };
            for id in v { if let Some(n) = part_no(id) { part[PARTS[n as usize - 1].slot as usize] = n; } }
        }
"""),
 ("""        part(self.part[Slot::Sight as usize]).and_then(|p| GLASS""","""        // (some see further than others)
        if self.maker == Maker::Works && self.class == Class::Long {
            return crate::of::known(self.wrought).filter(|o| o.glass > 0).map_or(3.4, |o| o.glass as f32 / 10.0);
        }
        part(self.part[Slot::Sight as usize]).and_then(|p| GLASS"""),
 ("""    pub fn has(&self, t: Trick) -> bool {
        self.maker.trick() == t ||""","""    pub fn has(&self, t: Trick) -> bool {
        t == Trick::True && self.maker == Maker::Works && part(self.part[Slot::Muzzle as usize]).is_some_and(|p| p.id == "cup of china") || self.maker.trick() == t ||"""),
 ("""    pub fn model(&self) -> Model {
        let mut b = self.build();
""","""    pub fn model(&self) -> Model {
        if let Some(m) = crate::of::drawn(self) {
            return m;
        }
        let mut b = self.build();
"""),
)
ed('bloom_arms/src/frame.rs',
 ("""            let weapon = self.facts();
""","""            let weapon = self.facts();
            if let Some(m) = crate::of::drawn(self) {
                let (lo, hi) = m.bounds();
                return Frame { works: Works::of(&weapon), weapon, at: m.at, joints: m.joints, lo, hi };
            }
"""),
)
ed('bloom_arms/src/kit.rs',
 ("""    /// how far the grip leans, degrees: its foot toward the shooter
    pub rake: f32,
""","""    /// how far the grip leans, degrees: its foot toward the shooter
    pub rake: f32,
    /// a grip that is itself as large as a hand is taken hold of from outside: so far to the side of its middle (x, on whichever side that hand is), up and back; nought, and it goes through the fist
    pub palm: Vec3,
"""),
)
ed('bloom_arms/src/parts/mod.rs',
 ("""    "fourteen great bones" Barrel great::great_backbone, [Whip], [Works 1.0], 0, (damage 1.375, pace 1.263, reach 1.158, weight 2.4);
""","""    "fourteen great bones" Barrel great::great_backbone, [Whip], [Works 1.0], 0, (damage 1.375, pace 1.263, reach 1.158, weight 2.4);
    "forearm" Frame great::forearm, [Pistol], [Works 1.0], 0, (weight 1.4);
    "forearm that breaks at the elbow" Frame great::forearm, [Revolver], [Works 1.0], 0, (weight 1.3), works TopBreak;
    "forearm of somebody built to lift" Frame great::forearm, [Shotgun], [Works 1.0], 0, (weight 1.5);
    "whole arm, palm up" Frame great::whole_arm, [Long], [Works 1.0], 0, (weight 1.1);
    "eye under a hood" Sight great::nothing_more, [Pistol Revolver Shotgun], [Works 1.0], 0, ();
    "eye in a tube of brass" Sight great::nothing_more, [Long], [Works 1.0], 0, ();
    "cup of china" Muzzle great::nothing_more, [Pistol], [Works 1.0], 0, (noise 0.5);
    "cartridges in her hand" Mag great::nothing_more, [Pistol], [Works 1.0], 0, ();
"""),
)
ed('bloom_arms/src/parts/great.rs',
 ("""//! So far a backbone. It is a whip:""","""//! A backbone is a whip:"""),
 ("""hair, and the last piece of brass. The colours are laid over it by its number (`of.rs`).
""","""hair, and the last piece of brass. The colours are laid over it by its number (`of.rs`).
//!
//! What shoots is her own arm, and that is drawn by whoever has seen it (`of::drawn`). Of those there is only as much here as anybody needs who has not: a pipe, something to hold it by, and what it does to the numbers.
"""),
 ("""/// Hung up in a loop, as it is carried.
""","""/// The least that a weapon can be, for whoever asks in here alone: a forearm of iron, bent down at the wrist.
fn a_pipe(b: &mut Bench, s: &mut Seat, y: f32, back: f32, front: f32) {
    let l = b.look;
    b.oct([0.0, y], 2.0, back, front * 0.5, l.accent);
    b.oct([0.0, y], 0.7, front * 0.5, front, l.dark);
    b.cube([0.0, y * 0.4 - 1.0, 0.0], [2.2, y + 3.0, 2.6], l.metal);
    *s = Seat { nose: front, face: front * 0.5, tail: [back, y, 3.0], crown: [back, front * 0.5, y + 2.0], port: [2.0, y, front * 0.5], bore: 1.4, ..*s };
    b.at.grip = [0.0; 3].into();
}
pub fn forearm(b: &mut Bench, s: &mut Seat, k: &Spec) {
    a_pipe(b, s, 4.0, 2.0, -12.0 - k.long * 0.4);
}
pub fn whole_arm(b: &mut Bench, s: &mut Seat, k: &Spec) {
    a_pipe(b, s, 4.0, 12.0, -10.0 - k.long * 0.7);
}
/// (it is on that already)
pub fn nothing_more(_: &mut Bench, _: &mut Seat, _: &Spec) {}

/// Hung up in a loop, as it is carried.
"""),
)
ed('bloom_core/src/droid/of.rs',
 ("""glow: packed(t.glow), hair, iris, steel }""","""glow: packed(t.glow), hair, iris, steel, glass: 0 }"""),
)
ed('bloom_core/src/droid/wrought.rs',
 ("""pub mod roadster;
""","""pub mod roadster;
pub mod weapon;
"""),
 ("""        "sidearm" => sidearm(&mut w),
        "longeye" => longeye(&mut w),
""","""        "sidearm" => weapon::sidearm(&mut w),
        "longeye" => weapon::longeye(&mut w),
"""),
)
# ---- the two drawings go into a file of their own
p=R+'bloom_core/src/droid/wrought.rs'; t=open(p).read()
i=t.index('/// A forearm that houses a barrel; the wrist is bent down'); j=t.index('/// Moved, and turned: a mesh with its picture.')
t=t[:i]+t[j:]; open(p,'w').write(t)
ed('bloom_core/src/life/wrought/mod.rs',
 ("""            if let Some(o) = crate::droid::of::of_drawn(&self.drawn(crate::droid::wrought::WHOLE), self.grade) { bloom_arms::of::tell(self.no, o) }
""","""            trigger::is_to_be_seen(self);
"""),
 ("""        Goes::Arm(v) => vec![Stack::armed(Piece::great(v[(own as usize).min(v.len() - 1)], own == crate::droid::Class::Labor, s.arm, print, no))],
""","""        Goes::Arm(v) => {
            use crate::droid::Class;
            trigger::gunsmiths_know();
            vec![Stack::armed(Piece::great_of(v[(own as usize).min(v.len() - 1)], own == Class::Labor, own == Class::Nandroid && w.id == "sidearm", s.arm, print, no))]
        }
"""),
)
ed('bloom_core/src/save.rs',
 ("""        bloom_arms::of::forget();
""","""        bloom_arms::of::forget();
        crate::life::wrought::trigger::forget();
"""),
)
