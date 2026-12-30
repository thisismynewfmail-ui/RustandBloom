# the four at home, second part: their own arms, how long everything takes, and what is asked of them
import sys,shutil
ROOT=sys.argv[1]+'/'; R='rust/crates/bloom_core/src/'; B='rust/crates/bloom_godot/src/'
S='/tmp/claude-0/s/988394540130/scratchpad/riders/home/'
def ed(f,*prs):
    p=ROOT+f; t=open(p).read()
    for a,b,*n0 in prs:
        want=n0[0] if n0 else 1
        n=t.count(a)
        if n!=want: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
shutil.copy(S+'godot/lent.rs',ROOT+B+'lent.rs')
# ---- an arm that something else bends
ed(R+'droid/wrought.rs',
 ("""/// How thick it is there, between so far below nought""","""
/// The five joints of an arm that something else bends (upper arm, forearm, hand, fingers, thumb): where each of them is as long as it is straight, seen from where the limb begins, metres; and what they are called in the
/// mesh.
#[derive(Clone, Copy, Debug)]
pub struct Joints {
    at: [Affine3A; 5],
    ids: [u8; 5],
    side: f32,
}
impl Joints {
    /// Where they are when it is bent: the elbow, the wrist towards the palm, the fingers, the thumb, in degrees.
    pub fn bent(&self, deg: [f32; 4]) -> [Affine3A; 5] {
        let [e, w, f, t] = deg.map(f32::to_radians);
        let (s, a) = (self.side, &self.at);
        let on = |up: &Affine3A, i: usize, q: Quat| { let (m, was) = (a[i], a[if i == THUMB { HAND } else { i - 1 }]); *up * was.inverse() * m * Affine3A::from_quat(q) };
        let fore = on(&a[0], FARM, Quat::from_rotation_x(e));
        let hand = on(&fore, HAND, Quat::from_rotation_z(-s * w));
        [a[0], fore, hand, on(&hand, FING, Quat::from_rotation_z(-s * f)), on(&hand, THUMB, Quat::from_rotation_z(-s * t) * Quat::from_rotation_y(s * t * 0.75))]
    }
    /// What becomes of every corner that goes by each of them: by the name that it has in the mesh.
    pub fn moved(&self, deg: [f32; 4]) -> [(u8, Affine3A); 5] {
        let now = self.bent(deg);
        std::array::from_fn(|i| (self.ids[i], now[i] * self.at[i].inverse()))
    }
}
/// Such an arm, straight, or as much of it as there is: it begins at nought, and goes along -y from there. (In a machine that goes on using it: `bloom_mill::station::fixture`.)
pub fn straight(l: &Limb, share: Share) -> (Surf, Canvas, Joints) {
    let q = bit(l, [0; 4], share);
    let back = q.end.inverse();
    let mut s = q.s;
    put_there(&mut s, &back);
    (s, q.atlas, Joints { at: q.at.map(|m| back * m), ids: q.ids, side: q.side })
}
/// How thick it is there, between so far below nought"""),
)
ed(R+'droid/wrought.rs',
 ("""pub mod borne;
""","""pub mod borne;
pub mod fitted;
"""),
 ("""        _ => lantern(&mut w),
    }
    let Work {""","""        "doorward" | "nightwatch" | "journeyman" | "wireless" => fitted::at_home(&mut w),
        _ => lantern(&mut w),
    }
    let Work {"""),
)
ed(R+'droid/wrought/roadster.rs',("fn head(w: &mut Work, neck: Affine3A) {","pub(super) fn head(w: &mut Work, neck: Affine3A) {"))
# ---- whose arms those are
p=ROOT+R+'life/wrought/home.rs'; t=open(p).read()
for a,b in [
 ("use crate::life::hands::{Then, Verb, CUFFS};\nuse crate::life::item::{self, Skill, RECIPES};","use crate::life::hands::{Then, Verb};\nuse crate::life::item::{self, Skill, CUFFS, RECIPES};"),
 ("use super::*;\nuse crate::life::beast::is_beast;\n","use super::*;\n"),
 ("""                "wireless" => self.it_is_on(d),
""","""                "wireless" => self.it_is_on(d),
                // (what has been left to her she works at, whether anybody looks on or not)
                "journeyman" if self.soc.page(d.no).is_some_and(|w| !w.bench.is_empty()) && self.is_about(d.prop).is_none() && self.unsaid.told(d.prop ^ 0x7E15_0000, self.time, 31.0) => self.it_does(d, "keeps", 0, 0, 0.0, None),
"""),
 ("""    /// It does one of the things it can, there and then, and that is said with it.
""","""    /// Whose arms there are to be seen on those of them that are near, the right one first: for whoever draws them (`lent.rs`).
    pub fn whose_arms(&self) -> Vec<(u32, Vec<Limb>)> {
        if self.soc.wrought.is_empty() { return vec![] }
        let most = |kind: &str| if kind == "journeyman" { 2 } else { 1 };
        self.soc.wrought.values().filter(|w| w.who != 0 && w.ware().way == Way::Fixture).filter_map(|w| {
            let Berth::Set(prop, _) = self.soc.p(w.who).droid.as_deref()?.berth else { return None };
            if (Vec3::from(self.soc.p(w.who).at) - self.you.pos).length() > 60.0 { return None }
            let mut v: Vec<Limb> = w.parts.iter().filter(|l| l.seat.arm()).copied().collect();
            v.sort_by_key(|l| l.seat == Seat::ArmL);
            v.truncate(most(w.ware().id));
            Some((prop, v))
        }).collect()
    }
    /// It does one of the things it can, there and then, and that is said with it.
"""),
 ("assert!(!is_beast(PLAYER) && AT_HOME","assert!(!crate::life::beast::is_beast(PLAYER) && AT_HOME"),
]:
    if t.count(a)!=1: print('!! home.rs',t.count(a),a[:80]); continue
    t=t.replace(a,b)
open(p,'w').write(t)
# ---- how long it all takes, and what is on the buttons
ed(R+'life/doing.rs',
 ("""    ("heap", &[("in", 2.6, 2.0), ("out", 4.2, 3.2), ("thrown", 2.6, 2.0), ("look", 4.4, 2.0), ("settle", 1.6, 0.5)]),
];""","""    ("heap", &[("in", 2.6, 2.0), ("out", 4.2, 3.2), ("thrown", 2.6, 2.0), ("look", 4.4, 2.0), ("settle", 1.6, 0.5)]),
    ("doorward", &[("in", 4.6, 4.0), ("out", 5.4, 4.6), ("answer", 3.6, 1.0), ("nobody", 4.4, 2.8), ("refuse", 3.2, 1.2), ("lie", 4.2, 2.4), ("friend", 2.8, 0.8), ("night", 3.4, 1.4), ("empty", 3.0, 1.5), ("bolt", 2.4, 1.2), ("holds", 9.0, 0.2)]),
    ("nightwatch", &[("in", 4.6, 4.0), ("out", 5.4, 4.6), ("sees", 3.0, 1.2), ("rings", 6.0, 1.4), ("still", 4.2, 1.0), ("dawn", 5.2, 1.0)]),
    ("journeyman", &[("in", 4.6, 4.0), ("out", 5.4, 4.6), ("takes", 4.0, 1.2), ("turns", 3.0, 1.4), ("refuses", 3.0, 1.35), ("keeps", 12.0, 8.0)]),
    ("wireless", &[("in", 4.6, 4.0), ("out", 5.4, 4.6), ("news", 14.0, 0.6), ("hums", 9.0, 1.0), ("knob", 2.0, 1.2), ("day", 12.0, 1.8), ("names", 40.0, 4.4)]),
];"""),
 ("""const BUTTONS: [(&str, &[&str]); 11] = [""","""const BUTTONS: [(&str, &[&str]); 15] = ["""),
 ("""    ("heap", &["look"]),
];""","""    ("heap", &["look"]),
    ("doorward", &["answer"]),
    ("nightwatch", &["still"]),
    ("journeyman", &["turns"]),
    ("wireless", &["news", "hums"]),
];"""),
 ("""        assert_eq!(all().len(), 11);""","""        assert_eq!(all().len(), 15);"""),
)
# ---- and the picture
ed(B+'lib.rs',("mod laps;\n","mod laps;\nmod lent;\n"))
ed(B+'sim.rs',
 ("""    pub states: Vec<(u32, f32)>,
""","""    pub states: Vec<(u32, f32)>,
    /// and whose arms there are on those that go on using them (`lent.rs`)
    pub arms: Vec<(u32, Vec<bloom_core::droid::Limb>)>,
"""),
 ("""        let heads = (st.doings(), st.seated_heads(), st.how_they_stand());""","""        let (heads, arms) = ((st.doings(), st.seated_heads(), st.how_they_stand()), st.whose_arms());"""),
 ("""        (o.doing, o.seated, o.states) = heads;""","""        ((o.doing, o.seated, o.states), o.arms) = (heads, arms);"""),
)
ed(B+'world.rs',
 ("""std::mem::take(&mut o.seated), std::mem::take(&mut o.states));
""","""std::mem::take(&mut o.seated), std::mem::take(&mut o.states));
                self.heads.arms = std::mem::take(&mut o.arms).into_iter().collect();
"""),
)
ed(B+'heads.rs',
 ("""use crate::conv;
use crate::mill::{Floor, Kind};""","""use crate::conv;
use crate::lent::Lent;
use crate::mill::{Floor, Kind};"""),
 ("""use bloom_core::droid::{book, Class, Limb, Lump, Seat};
""","""use bloom_core::droid::{book, wrought, Class, Limb, Lump, Seat};
"""),
 ("""use bloom_mill::score::{Score, What};
use bloom_mill::station::throat;
""","""use bloom_mill::score::{Score, Share, What};
use bloom_mill::station::{fixture, throat};
"""),
 ("""struct One {
    prop: u32,""","""/// An arm that is somebody's, where such a thing has it: the part of the rig at which it begins, and the one that says how it is bent.
struct Arm {
    limb: Limb,
    hand: u16,
    bent: u16,
    deg: [f32; 4],
    was: [f32; 4],
    lent: Lent,
    seen: bool,
}
struct One {
    prop: u32,"""),
 ("""    shells: Vec<Bit>,
    real: bool,
""","""    shells: Vec<Bit>,
    real: bool,
    /// whose arms it has, the right one first
    arms: Vec<Arm>,
"""),
 ("""    states: FxHashMap<u32, f32>,
    look: f32,""","""    states: FxHashMap<u32, f32>,
    pub arms: FxHashMap<u32, Vec<Limb>>,
    look: f32,"""),
 ("""            o.takes_in(dt, &self.seated, &self.doing, cast);
""","""            o.takes_in(dt, &self.seated, &self.doing, cast);
            o.has_the_arms_of(self.arms.get(&o.prop));
"""),
 ("""            if !o.dealt.is_empty() { o.lays_them_out(dist, parent, store) }
""","""            if !o.dealt.is_empty() { o.lays_them_out(dist, parent, store) }
            if !o.arms.is_empty() { o.lends_a_hand(parent, store, if sits { 1 | 8 } else { 1 }) }
"""),
 ("""lies: vec![], shells: vec![], real: false,""","""lies: vec![], shells: vec![], real: false, arms: vec![],"""),
 ("""    fn turns_to_something_else(&mut self) {
        (self.was, self.since) = (self.bones.clone(), 0.0);
    }""","""    fn turns_to_something_else(&mut self) {
        (self.was, self.since) = (self.bones.clone(), 0.0);
        self.arms.iter_mut().for_each(|a| a.was = a.deg);
    }"""),
 ("""        // ---- and where that has everybody's heads
""","""        for a in &mut self.arms {
            let to = fixture::bent(&pose, a.bent);
            a.deg = std::array::from_fn(|i| { let to = to[i].unwrap_or(0.0); a.was[i] + (to - a.was[i]) * k });
        }
        // ---- and where that has everybody's heads
"""),
 ("""/// One hand on a face, and another over it:""","""impl One {
    /// Whose arms those are, as it says on the page of the thing.
    fn has_the_arms_of(&mut self, v: Option<&Vec<Limb>>) {
        let Some(rig) = &self.rig else { return };
        let v = v.map_or(&[][..], |v| &v[..]);
        if self.arms.len() == v.len() && self.arms.iter().zip(v).all(|(a, l)| a.limb == *l) { return }
        self.arms = v.iter().enumerate().filter_map(|(i, l)| Some(Arm { limb: *l, hand: rig.has(&format!("hand.{i}"))?, bent: rig.has(&format!("bent.{i}"))?, deg: [0.0; 4], was: [0.0; 4], lent: Lent::default(), seen: false })).collect();
    }
    /// They hang where the machine has them, and are bent as it says.
    fn lends_a_hand(&mut self, parent: &mut Gd<Node3D>, store: &Store, layer: u32) {
        let share = fixture::share(self.make.id);
        for (i, a) in self.arms.iter_mut().enumerate() {
            let Some(b) = self.bones.get(a.hand as usize) else { continue };
            let at = self.at * *b * Affine3A::from_quat(fixture::turned(a.limb.seat != Seat::ArmL, share));
            let share = if share == Share::All { wrought::Share::All } else { wrought::Share::Lower };
            let there = a.lent.show(parent, &a.limb, share, &at, a.deg, layer);
            if there && (!std::mem::replace(&mut a.seen, true) || (self.beat as usize + i * 7) % 24 == 0) {
                // (from the middle of it, and not from the wall it comes out of)
                let c = at.transform_point3(Vec3::NEG_Y * 0.16).floor().as_ivec3();
                let l = store.light(c.x, c.y, c.z);
                let level = |s: u32| (l >> s & 15) as f32 / 15.0;
                a.lent.cell(Vector4::new(level(8), level(4), level(0), level(12)));
            }
        }
    }
}

/// One hand on a face, and another over it:"""),
)
