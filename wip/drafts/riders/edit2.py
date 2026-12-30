import sys
R=sys.argv[1]+'/rust/crates/'
def ed(f,*prs):
    p=R+f; t=open(p).read()
    for a,b in prs:
        n=t.count(a)
        if n!=1: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed('bloom_core/src/life/drive/mod.rs',
 ("""    /// somebody has the reins, and something is pulling on them
    pub reins: bool,
}""","""    /// somebody has the reins, and something is pulling on them
    pub reins: bool,
    /// how far ahead its lantern lights the road, and how fast it goes flat out: metres, and metres a second
    pub lamp: f32,
    pub top: f32,
}"""),
)
ed('bloom_core/src/life/drive/fleet.rs',
 ("""reins: self.crew[0] != 0 && !self.team.is_empty(),
        }""","""reins: self.crew[0] != 0 && !self.team.is_empty(), lamp: self.built().lamp, top: self.flat_out(),
        }"""),
)
ed('bloom_godot/src/drive.rs',
 (""""top" => spec.top[0],""",""""top" => s.top,"""),
)
ed('bloom_godot/src/sim.rs',
 ("""    pub wheels: FxHashMap<Vid, Vehicle>,""","""    pub wheels: FxHashMap<Vid, Vehicle>,
    /// those among them that are somebody: which, who is in it (0 for nobody), and what they look like
    pub hers: Vec<(Vid, Id, Arc<bloom_core::droid::wrought::Drawn>)>,"""),
 ("""        let ride = st.ridden();
        let heads =""","""        let hers = yard.iter().filter_map(|id| crate::goods::on_wheels(&st.soc, st.soc.fleet.get(*id)?)).collect();
        let ride = st.ridden();
        let heads ="""),
 ("""        (o.yard, o.ride) = (yard, ride);""","""        (o.yard, o.ride, o.hers) = (yard, ride, hers);"""),
)
ed('bloom_godot/src/world.rs',
 ("""                let (all, ride) = (std::mem::take(&mut o.yard), o.ride);
                drop(o);
                self.yard.hear(w, Some(all));""","""                let (all, ride) = (std::mem::take(&mut o.yard), o.ride);
                self.yard.hers = std::mem::take(&mut o.hers);
                drop(o);
                self.yard.hear(w, Some(all));"""),
 ("""        cast.set = self.heads.places();
""","""        cast.set = self.heads.places();
        // (and whoever is part of something with wheels has her neck where that is in this very picture)
        cast.set.extend(self.yard.necks());
"""),
)
ed('bloom_godot/src/goods.rs',
 ("""/// How far it is from the hand that the light of a lamp comes from""","""/// Somebody who is two wheels: which vehicle, who is in it, and what there is to be drawn of it. (How much there is on the rack is told as `set`.)
pub fn on_wheels(soc: &Society, v: &bloom_core::life::drive::Vehicle) -> Option<(u32, Id, Arc<Drawn>)> {
    if !v.is_somebody() {
        return None;
    }
    let page = soc.page(v.wrought);
    let d = match page {
        Some(p) => p.drawn(bloom_core::droid::wrought::WHOLE),
        None => wrought::on_the_print("roadster", v.seed)?,
    };
    let d = Drawn { set: (v.dress().load * 4.0).round() as u8, shape: bloom_core::droid::wrought::roadster::FRAME, ..d };
    let who = page.map_or(0, |p| p.who);
    Some((v.id, if who != 0 && soc.p(who).alive() { who } else { 0 }, seen(note(&d))?))
}
/// How far it is from the hand that the light of a lamp comes from"""),
)
ed('bloom_core/src/life/wrought/mod.rs',
 ("""    let (class, model, seed) = of_print(print_on(s)).unwrap_or((crate::droid::Class::Basic, 3, s.id as u32));
    let worn = s.wear.as_ref().map_or(s.q, |g| g.quality).clamp(1, 5);""","""    let worn = s.wear.as_ref().map_or(s.q, |g| g.quality).clamp(1, 5);
    let print = if of_print(print_on(s)).is_some() { print_on(s) } else { print_of(&Limb::new(crate::droid::Class::Basic, 3, Seat::ArmR, s.id as u32)) };
    made_up(w, print, worn).map(|d| Drawn { shape, ..d })
}
/// What there is to know of one of them that nobody has a page about, to draw it: of that row, out of a limb with that print on it.
pub fn on_the_print(kind: &str, print: u32) -> Option<Drawn> {
    made_up(ware(kind)?, print, 3)
}
fn made_up(w: &'static Ware, print: u32, worn: u8) -> Option<Drawn> {
    let (class, model, seed) = of_print(print).unwrap_or((crate::droid::Class::Basic, 3, 7));"""),
 ("""    Some(Drawn { kind: w.id, shape, parts, head: Some(head), pose: pose_of(w.id),""","""    let parts = if w.id == "roadster" { two_arms(parts) } else { parts };
    Some(Drawn { kind: w.id, shape: 0, parts, head: Some(head), pose: pose_of(w.id),"""),
 ("""/// The pieces of one of them as somebody has it on""","""/// Whoever never had any arms of their own is given two by the house, out of what lies there; and they do not match.
pub fn two_arms(parts: Vec<Limb>) -> Vec<Limb> {
    use crate::droid::Class;
    parts.into_iter().map(|l| {
        if !l.seat.arm() || l.model().arms { return l }
        let (c, m) = if l.seat == Seat::ArmL { (Class::Basic, 3) } else { (Class::Fembot, 1) };
        Limb { grade: l.grade, ..Limb::new(c, m, l.seat, l.seed) }
    }).collect()
}

/// The pieces of one of them as somebody has it on"""),
)
ed('bloom_godot/src/carts.rs',
 ("""use bloom_core::world::props::{Quad, Q_BLEND};
""","""use bloom_core::world::props::{Quad, Q_BLEND};
use bloom_core::droid::wrought::{roadster as hers, Drawn};
use bloom_core::life::person::Id;
use crate::parts::{self, Bit};
use glam::Affine3A;
"""),
 ("""    /// and where each wheel last left a mark
    ran: [Vec3; 4],
}""","""    /// and where each wheel last left a mark
    ran: [Vec3; 4],
    /// of one that is somebody, the pieces of her that are moved by themselves (`droid::wrought::roadster`), and which one that is; and whether all of them have been drawn by now
    hers: Option<Box<Hers>>,
}
struct Hers {
    who: Id,
    d: Arc<Drawn>,
    bits: Vec<Bit>,
    whole: bool,
}
/// Which pieces there are, by which joint each of them is moved, and where that is.
const PIECES: [(u8, Joint, [f32; 3]); 7] = [
    (hers::FRAME, Joint::Body, [0.0; 3]),
    (hers::FORK, Joint::Fork, hers::STEM.0),
    (hers::FRONT_WHEEL, Joint::Wheel(0), [0.0, hers::WHEEL, hers::AXLES[0]]),
    (hers::HIND_WHEEL, Joint::Wheel(2), [0.0, hers::WHEEL, hers::AXLES[1]]),
    (hers::CRANK, Joint::Crank, hers::HUB),
    (hers::PEDAL, Joint::Pedal(0), [-hers::TREAD, hers::HUB[1] - hers::STEP, 0.0]),
    (hers::PEDAL, Joint::Pedal(1), [hers::TREAD, hers::HUB[1] + hers::STEP, 0.0]),
];"""),
 ("""    pub air: Air,
    /// what wheels have rolled over""","""    pub air: Air,
    /// those that are somebody: which, who is in it, and what she looks like
    pub hers: Vec<(Vid, Id, Arc<Drawn>)>,
    /// what wheels have rolled over"""),
 ("""pos: s.pos, turn: Quat::IDENTITY, ran: [Vec3::ZERO; 4] };""","""pos: s.pos, turn: Quat::IDENTITY, ran: [Vec3::ZERO; 4], hers: None };"""),
 ("""    /// Turn every joint to where it belongs.
    fn pose(&mut self, s: &Shape, k: f32) {""","""    /// What there is of somebody in it, moved to where it belongs: a piece as soon as it has been drawn, and the plain iron of it stands there until they all are.
    fn show_her(&mut self, k: f32, light: &Lit) {
        let Some(mut h) = self.hers.take() else { return };
        let (a, b) = (&self.was, &self.now);
        let mix = |x: f32, y: f32| x + (y - x) * k;
        let spec = self.dress.make.spec();
        let (steer, turns) = (mix(a.steer, b.steer), mix(a.turns, b.turns));
        let rolled = [mix(a.rolled[0], b.rolled[0]), mix(a.rolled[1], b.rolled[1])];
        let mut on = self.node.clone();
        // (whoever is dead in there has a head that nobody holds up any more: it is one more piece of it)
        let empty = (h.who == 0).then_some((hers::HEAD, Joint::Fork, hers::NECK));
        h.bits.resize_with(PIECES.len() + 1, Bit::default);
        let mut whole = true;
        for (i, (shape, joint, at)) in PIECES.into_iter().chain(empty).enumerate() {
            let d = Drawn { shape, ..(*h.d).clone() };
            let Some((q, hold)) = parts::good(&d) else { whole = false; continue };
            let (p, turn) = swung(joint, Vec3::from(at) / 32.0, spec, steer, rolled, turns, shape == hers::HEAD);
            h.bits[i].bear(&mut on, d.key(), &q, &(Affine3A::from_rotation_translation(turn, p) * hold.grip.inverse()), 1);
            h.bits[i].lit(light);
        }
        if empty.is_none() { h.bits[PIECES.len()].clear() }
        if whole != h.whole {
            h.whole = whole;
            self.meshes().for_each(|m| m.set_visible(!whole));
        }
        self.hers = Some(h);
    }
    /// Turn every joint to where it belongs.
    fn pose(&mut self, s: &Shape, k: f32) {"""),
 ("""/// Where in its round an oar is:""","""/// Where a piece of somebody's is and how it is turned, for a joint that sits there: as `pose` has it for whatever else goes on two wheels.
fn swung(joint: Joint, at: Vec3, spec: &bloom_core::life::drive::Spec, steer: f32, rolled: [f32; 2], turns: f32, upright: bool) -> (Vec3, Quat) {
    let (stem, lean) = (Vec3::from(STEM.0) / 32.0, Quat::from_rotation_x(STEM.1));
    let fork = lean * Quat::from_rotation_y(steer);
    let round = fork * lean.inverse();
    let crank = Quat::from_rotation_x(-turns * TAU);
    match joint {
        Joint::Fork if upright => (stem + round * (at - stem), round),
        Joint::Fork => (at, fork),
        Joint::Wheel(i) => {
            let r = spec.axle[3 + (i as usize / 2)].max(1.0) / 32.0;
            let spin = Quat::from_rotation_x(-(rolled[i as usize / 2] / r) % TAU);
            if i == 0 { (stem + round * (at - stem), round * spin) } else { (at, spin) }
        }
        Joint::Crank => (at, crank),
        Joint::Pedal(_) => { let hub = Vec3::from(hers::HUB) / 32.0; (hub + crank * (at - hub), Quat::IDENTITY) }
        _ => (at, Quat::IDENTITY),
    }
}

/// Where in its round an oar is:"""),
 ("""    /// Where nobody lives and nothing happens, what the builders left standing can be looked at all""","""    /// Where the necks are of those who are part of something with wheels, as it stands in this very picture: whose, and what `Cast::set` wants to know besides.
    pub fn necks(&self) -> Vec<(Id, (Affine3A, bloom_mill::body::Mask, bool))> {
        self.dolls.values().filter_map(|d| {
            let who = d.hers.as_ref()?.who;
            let k = self.along(d);
            let steer = d.was.steer + (d.now.steer - d.was.steer) * k;
            let (p, q) = swung(Joint::Fork, Vec3::from(hers::NECK) / 32.0, d.dress.make.spec(), steer, [0.0; 2], 0.0, true);
            (who != 0).then(|| (who, (Affine3A::from_rotation_translation(d.turn, d.pos) * Affine3A::from_rotation_translation(q, p), Default::default(), false)))
        }).collect()
    }

    /// Where nobody lives and nothing happens, what the builders left standing can be looked at all"""),
 ("""            (d.pos, d.turn) = (pos, q);
            d.node.set_transform(transform(pos, q));""","""            (d.pos, d.turn) = (pos, q);
            d.node.set_transform(transform(pos, q));
            if d.dress.make == Make::Roadster {
                match self.hers.iter().find(|h| h.0 == *id) {
                    Some((_, who, look)) => {
                        let h = d.hers.get_or_insert_with(|| Box::new(Hers { who: *who, d: look.clone(), bits: vec![], whole: false }));
                        (h.who, h.d) = (*who, look.clone());
                    }
                    None => d.hers = None,
                }
                let light = d.lit.clone();
                d.show_her(k, &light);
            }"""),
 ("""                d.dress = now.dress;
                d.build(!apart);
            }""","""                d.dress = now.dress;
                d.build(!apart);
                if let Some(h) = &mut d.hers { h.whole = false }
            }"""),
 ("""                l.set_param(light_3d::Param::RANGE, 13.0);""","""                l.set_param(light_3d::Param::RANGE, now.lamp);"""),
 ("""                l.set_visible(lit);
                if lit {""","""                l.set_visible(lit);
                if lit {
                    // (whose eyes are the lamp looks where the wheel does)
                    if now.dress.make == Make::Roadster { l.set_rotation(Vector3::new(-0.10, now.steer * 0.8, 0.0)) }"""),
 ("""                let q = Quat::from_rotation_x(-turns * TAU);
                feet = Some([-1.0f32, 1.0].map(|e| here(bb + q * Vec3::new(e * 4.8, e * 6.4, 0.0) + Vec3::new(0.0, 0.7, 1.6))));""","""                let q = Quat::from_rotation_x(-turns * TAU);
                // (there are two arms between them on some)
                let wide = if make == Make::Roadster { hers::TREAD } else { 4.8 };
                feet = Some([-1.0f32, 1.0].map(|e| here(bb + q * Vec3::new(e * wide, e * 6.4, 0.0) + Vec3::new(0.0, 0.7, 1.6))));"""),
 ("""                    Power::Legs => if s.go < 0.05 {""","""                    // (what she ticks is her own, and comes from elsewhere: `Stage::one_of_her_notes`)
                    Power::Legs => if s.go < 0.05 && s.dress.make != Make::Roadster {"""),
)
