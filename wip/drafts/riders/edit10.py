# whoever goes about on another body: what is not on it, how large it is, how their hands lie on the ground, and what of theirs is on it
import sys
R=sys.argv[1]+'/rust/crates/bloom_core/src/'
def ed(f,*prs):
    p=R+f; t=open(p).read()
    for a,b,*n0 in prs:
        want=n0[0] if n0 else 1
        n=t.count(a)
        if n!=want: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed('droid/kit.rs',
 ("""    pub bare: [bool; 5],
""","""    pub bare: [bool; 5],
    /// somebody has been made into this, and it is their own neck: nothing goes round it, and there is nothing to lead them by
    pub free: bool,
"""),
)
ed('droid/pieces.rs', ("bare: [false; 5], cast,","bare: [false; 5], free: false, cast,",2), ("dread: 0.0, pressed: None }","dread: 0.0, pressed: None, free: false }",3))
ed('droid/form.rs',
 ("""    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<Box<super::pressed::Pressed>>,
}
""","""    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<Box<super::pressed::Pressed>>,
    /// somebody has been made into this body (`wrought::borne`): there is no collar on it, no bell and no lead
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub free: bool,
}
"""),
 ("""dread: d.dread, pressed: d.pressed.clone() }""","""dread: d.dread, pressed: d.pressed.clone(), free: d.into.is_some() }"""),
 ("""dread: 0.0, pressed: None };""","""dread: 0.0, pressed: None, free: false };"""),
 ("""fold(self.on as u64 | ((self.charge < 0.16) as u64) << 1,""","""fold(self.on as u64 | ((self.charge < 0.16) as u64) << 1 | (self.free as u64) << 2,"""),
 ("""clad: if l.class.wears() { clad } else { Clad::default() }, bare,""","""clad: if l.class.wears() { clad } else { Clad::default() }, bare, free: f.free,"""),
 ("""        let own = |s: Seat| self.limb(s).map(|l| l.shape());
""","""        // (such a body is made in two sizes, and whoever was built for the docks gets the larger)
        let large = self.free && self.head.is_some_and(|h| h.class == Class::Labor);
        let own = |s: Seat| self.limb(s).map(|l| if large && !s.arm() && s != Seat::Head && l.class == Class::Misc { l.shape_at(LARGE) } else { l.shape() });
"""),
 ("""    /// The measurements of the body it was made for, as this casting of it came out.
    pub fn shape(&self) -> Shape {
""","""    /// The same, so many times as large.
    fn shape_at(&self, k: f32) -> Shape {
        let b = &self.model().build;
        b.shape(self.cast(2) * 2.6 + b.tall * (k - 1.0), self.cast(3) * 2.6)
    }
    /// The measurements of the body it was made for, as this casting of it came out.
    pub fn shape(&self) -> Shape {
"""),
 ("""/// Metres, from the soles to the crown.
pub fn tall(d: &Droid) -> f32 {""","""/// How much larger than the other is the larger of the two sizes in which a body is made that somebody is to go about on.
const LARGE: f32 = 1.42;
/// Metres, from the soles to the crown.
pub fn tall(d: &Droid) -> f32 {"""),
)
ed('droid/paws.rs',
 ("""    // ---- what is left of a tail
    let p = [v(0.0, 17.2, 2.4), v(0.0, 15.4, 3.2), v(0.0, 14.4, 4.7), v(0.0, 14.2, 6.2)];
    k.hose(&p, 0.40 * u, Dab::Rubber, &|_| pe);
    k.hub(p[3], Vec3::Z, 0.56 * u, 0.7 * u, 8, Dab::Joint, Dab::Joint, pe);
""","""    // ---- what is left of a tail
    if !k.free {
        let p = [v(0.0, 17.2, 2.4), v(0.0, 15.4, 3.2), v(0.0, 14.4, 4.7), v(0.0, 14.2, 6.2)];
        k.hose(&p, 0.40 * u, Dab::Rubber, &|_| pe);
        k.hub(p[3], Vec3::Z, 0.56 * u, 0.7 * u, 8, Dab::Joint, Dab::Joint, pe);
    }
"""),
 ("""    let c = v(0.0, 39.3, 0.3);
    hoop(k, c,""","""    let c = v(0.0, 39.3, 0.3);
    if k.free {
        scruff(k, 1.5 * u);
        return;
    }
    hoop(k, c,"""),
 ("""    // a blanket under the load, that somebody wove
    let turn =""","""    if k.free { return pack(k, on) }
    // a blanket under the load, that somebody wove
    let turn ="""),
 ("""    // ---- a basket at either side, with a lid and two straps
    for side in [-1.0f32, 1.0] {
        // (toward the end there is one basket, and what is left of that)
        if !there(k, 10 + side as i64, 0.35) || !whole && side > 0.0 { continue }
        // (stood on its own feet, as it was packed, and leaning a little outward)
        set(k, v(side * 6.9, 27.7, -0.6), rx(90.0) * rz(-side * 3.0), |k| {
            wall(k, BASKET, &cuts(u, [[0.0, 3.6, 1.7, 4.4, 4.4, 0.4], [0.9, 3.2, 1.95, 4.8, 4.8, 0.5], [8.6, -4.0, 1.65, 4.2, 4.2, 0.5], [9.9, -4.4, 1.4, 3.8, 3.8, 0.4]]), [Some(Dab::Own), Some(Dab::Trim)], on);
            k.block(d(0.0, 3.75, 0.0), d(4.3, 0.5, 10.0), no, 0.18 * u, Dab::Trim, on);
            for z in [-2.4f32, 2.4] {
                k.plate(d(side * 2.0, 1.0, z), d(0.16, 6.4, 0.8), rz(side * 2.4), Dab::Trim, on);
                k.plate(d(0.0, 4.06, z), d(4.0, 0.16, 0.8), no, Dab::Trim, on);
                k.block(d(side * 2.14, 1.6, z), d(0.24, 0.9, 1.1), rz(side * 2.4), 0.06 * u, Dab::Glass, on);
            }
        });
    }
""","""    // ---- a basket at either side, with a lid and two straps
    for side in [-1.0f32, 1.0] {
        // (toward the end there is one basket, and what is left of that)
        if !there(k, 10 + side as i64, 0.35) || !whole && side > 0.0 { continue }
        basket(k, side, on);
    }
"""),
 ("""    // ---- a tail of rope
""","""    // ---- a tail of rope
"""),
 ("""    // ---- the neck: canvas in folds, a collar stuffed with straw, a bell; and a mane that is a brush
    let (low, high) = (36.0 * u + y0, k.s.chin);
""","""    burro_neck(k, on);
}
/// Stood on its own feet, as it was packed, and leaning a little outward.
fn basket(k: &mut Kit, side: f32, on: W) {
    let u = k.k;
    let (y0, no) = (k.s.shoulder - 36.6 * u, Quat::IDENTITY);
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    set(k, Vec3::new(side * 6.9 * u, y0 + 27.7 * u, -0.6 * u), rx(90.0) * rz(-side * 3.0), |k| {
        wall(k, BASKET, &cuts(u, [[0.0, 3.6, 1.7, 4.4, 4.4, 0.4], [0.9, 3.2, 1.95, 4.8, 4.8, 0.5], [8.6, -4.0, 1.65, 4.2, 4.2, 0.5], [9.9, -4.4, 1.4, 3.8, 3.8, 0.4]]), [Some(Dab::Own), Some(Dab::Trim)], on);
        k.block(d(0.0, 3.75, 0.0), d(4.3, 0.5, 10.0), no, 0.18 * u, Dab::Trim, on);
        for z in [-2.4f32, 2.4] {
            k.plate(d(side * 2.0, 1.0, z), d(0.16, 6.4, 0.8), rz(side * 2.4), Dab::Trim, on);
            k.plate(d(0.0, 4.06, z), d(4.0, 0.16, 0.8), no, Dab::Trim, on);
            k.block(d(side * 2.14, 1.6, z), d(0.24, 0.9, 1.1), rz(side * 2.4), 0.06 * u, Dab::Glass, on);
        }
    });
}
/// Of somebody who has been made into it: two girths, two irons across the back, and on them the two baskets. What the irons lie on is hung there by whoever draws the rest of them (`wrought::borne`).
fn pack(k: &mut Kit, on: W) {
    let u = k.k;
    let y0 = k.s.shoulder - 36.6 * u;
    for (y, hw, hf, hb) in [(30.6f32, 4.51f32, 4.87f32, 3.75f32), (24.6, 4.48, 4.60, 3.80)] {
        k.band(&crate::body::shape::Sec { y: y0 + y * u, cx: 0.0, cz: 0.0, hw: hw * u, hf: hf * u, hb: hb * u, ch: 1.55 * u, bu: 0.0 }, 0.16 * u, 1.0 * u, Dab::JointDark, on);
        let p = [(-6.2f32, 2.6f32), (-4.7, 4.6), (-2.4, 6.0), (2.4, 6.0), (4.7, 4.6), (6.2, 2.6)].map(|(x, z)| Vec3::new(x * u, y0 + (y + 0.3) * u, z * u));
        for q in p.windows(2) { k.rod(q[0], q[1], 0.42 * u, Dab::JointDark, on); }
        for x in [-2.4f32, 2.4] { k.bolt(Vec3::new(x * u, y0 + (y + 0.3) * u, 6.4 * u), Vec3::Z, 0.40 * u, Dab::Joint, on); }
    }
    for side in [-1.0f32, 1.0] { basket(k, side, on) }
    burro_neck(k, on);
}
/// The neck: canvas in folds, a collar stuffed with straw, a bell; and a mane that is a brush.
fn burro_neck(k: &mut Kit, on: W) {
    let u = k.k;
    let y0 = k.s.shoulder - 36.6 * u;
    let v = |x: f32, y: f32, z: f32| Vec3::new(x * u, y0 + y * u, z * u);
    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
    let no = Quat::IDENTITY;
    let (low, high) = (36.0 * u + y0, k.s.chin);
"""),
 ("""    let n = 7;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let c = base.lerp(top, t) + d(0.0, 0.0, 2.3);""","""    if k.free {
        scruff(k, 1.4 * u);
        return;
    }
    let n = 7;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let c = base.lerp(top, t) + d(0.0, 0.0, 2.3);"""),
)
ed('anim/gait.rs',
 ("""                let goal = to + Vec3::new(0.0, 0.9 * k + (3.0 * k + 0.7 * self.hand_len(i == 1)) * up, -4.5 * k * up);
                self.plant(q, &mut fr, side, goal, Vec3::new(0.0, -0.8 * up, -1.0).normalize(), 1.0, 0.10 + 0.3 * up, A::Floor);
""","""                // (a paw is put down. A hand is laid there, flat, with the wrist bent right back, and the arm stands on it)
                let laid = d.make.and_then(|m| m.parts[2 + i]).is_some_and(|l| l.class != crate::droid::Class::Misc) as u8 as f32 * (1.0 - up);
                let goal = to + Vec3::new(0.0, 0.9 * k + (3.0 * k + 0.7 * self.hand_len(i == 1)) * up, -4.5 * k * up);
                self.plant(q, &mut fr, side, goal, Vec3::new(0.0, LAID * laid - 0.8 * up, -1.0).normalize(), 1.0, 0.10 + 0.3 * up - 0.14 * laid, A::Floor);
"""),
 ("""    /// On hands and feet, as it was built to: corner and corner when it hurries, one after another when it does not. It sits
    /// as a dog does.
    fn trot(""","""    /// On hands and feet, as it was built to: corner and corner when it hurries, one after another when it does not. It sits
    /// as a dog does.
    fn trot("""),
)
ed('droid/wrought.rs',
 ("""pub mod roadster;
""","""pub mod borne;
pub mod roadster;
"""),
 ("""        "roadster" => roadster::roadster(&mut w),
""","""        "roadster" => roadster::roadster(&mut w),
        "borne" => borne::borne(&mut w),
        "clasp" => borne::clasp(&mut w),
        "hound" => borne::standing(&mut w, "mutt"),
        "burden" => borne::standing(&mut w, "burro"),
        "scout" => borne::standing(&mut w, "bead"),
        "orderly" => borne::standing(&mut w, "kidney"),
        "post" => { let v = POSTS[d.shape as usize % POSTS.len()]; borne::standing(&mut w, v) }
"""),
 ("""pub fn shaped(d: &Drawn) -> Shaped {
""","""/// The bodies that a post with hours can have.
pub const POSTS: [&str; 16] = ["gutterbrush", "skimmer", "pathfinder", "topiary", "pane", "tetanus", "drain", "pathlight", "samovar", "parcel", "plug", "dewey", "binny", "sandwich", "nickel", "wick"];
pub fn shaped(d: &Drawn) -> Shaped {
"""),
 ("""    let size = size.max(Vec3::splat(0.02));
    Some(match (d.kind, d.shape) {
""","""    let size = size.max(Vec3::splat(0.02));
    if matches!(d.kind, "borne" | "clasp") { return borne::at(d, size, s, rest) }
    Some(match (d.kind, d.shape) {
"""),
)
p=R+'anim/gait.rs'; t=open(p).read()
a="    fn trot(&mut self, q: &mut Pose, dt: f32, d: &Drive, v: f32) {\n"
if t.count(a)==1:
    t=t.replace(a,a+"        /// how far up from the flat a hand is held that is bent back at the wrist, so that the whole of it lies there: its fingers hang a little of themselves\n        const LAID: f32 = 0.24;\n")
    open(p,'w').write(t)
else: print('!! trot')
