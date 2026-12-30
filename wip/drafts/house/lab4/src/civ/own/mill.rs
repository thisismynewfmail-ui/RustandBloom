pub struct Skin { pub edge: crate::world::block::Id }
#[path = "/tmp/claude-0/s/988394540130/scratchpad/house/wt/rust/crates/bloom_core/src/civ/own/mill/numbers.rs"] pub mod numbers;
#[path = "/tmp/claude-0/s/988394540130/scratchpad/house/wt/rust/crates/bloom_core/src/civ/own/mill/cut.rs"] pub mod cut;
pub use course::layout;
pub fn house(n: u8) -> &'static numbers::House { numbers::house(n) }
pub mod course { use super::numbers::*; use bloom_mill::flow::*; use bloom_mill::station::{self, dock, Spec}; use bloom_mill::track::Track; use bloom_mill::{lay, plan}; use glam::*; use rustc_hash::FxHashSet; use std::sync::OnceLock;
/// A machine where it stands.
pub struct Machine {
    /// what the plan calls it, for ever
    pub id: &'static str,
    /// which machine that is (`station::by_id`); empty: only furniture
    pub make: &'static str,
    pub floor: i8,
    pub bay: u8,
    /// from its own room into the house's
    pub at: Affine3A,
    /// which way it looks
    pub dir: usize,
    pub spec: Spec,
    /// its sockets in the house's room: name, place, which way things go there
    pub places: Vec<(String, Vec3, Vec3)>,
    /// its desk, from the desk's own room (it looks to -z) into the house's
    pub desk: Affine3A,
}
impl Machine {
    pub fn place(&self, name: &str) -> Option<(Vec3, Vec3)> {
        self.places.iter().find(|p| p.0 == name).map(|p| (p.1, p.2))
    }
    /// Somewhere in its own room.
    pub fn spot(&self, p: [f32; 3]) -> Vec3 {
        self.at.transform_point3(p.into())
    }
    /// Where its desk stands, the middle of its foot.
    pub fn desk(&self) -> Vec3 {
        self.desk.translation.into()
    }
    /// Where whoever works it stands, before the desk, with the machine in sight.
    pub fn hand(&self) -> Vec3 {
        self.desk.transform_point3(Vec3::new(0.0, 0.0, -0.8))
    }
    /// Where somebody stands who only wants to look: at the rail, or as far off as one gets.
    pub fn watch(&self) -> Vec3 {
        // (the wall of heads is deeper than anything else, and there the rail is nearer; and right before the first two of the row behind the Intake is the edge of the shaft)
        self.spot([0.4, 0.0, match self.make { "vault" => -3.4, "porter" | "magpie" => -2.95, _ => -4.4 }])
    }
    /// Where whoever of the staff pulls its lever stands, beside its front.
    pub fn beside(&self) -> Vec3 {
        self.spot([-3.0, 0.0, -1.7])
    }
}

/// A way as it has been laid.
pub struct Course {
    pub id: String,
    pub kind: Kind,
    pub floor: i8,
    pub track: Track,
    /// is there anything to be seen of it? (Metal is poured, a magnet carries what it has through the air, and one belt that goes both ways is drawn once.)
    pub drawn: bool,
}

/// Everything there is in one house.
pub struct Layout {
    pub house: u8,
    pub machines: Vec<Machine>,
    pub ways: Vec<Course>,
    /// the racks for heads, from their own rooms into the house's: the first of them are the librarian's, in the order in which she counts them
    pub racks: Vec<Affine3A>,
    /// where a limb hangs that is kept on the pegs, and where a cube lies in the yard
    pub pegs: Vec<Affine3A>,
    pub cubes: Vec<Vec3>,
}
impl Layout {
    pub fn machine(&self, id: &str) -> Option<&Machine> {
        self.machines.iter().find(|m| m.id == id)
    }
    pub fn way(&self, id: &str) -> Option<&Course> {
        self.ways.iter().find(|w| w.id == id)
    }
    /// Where the n-th thing is that is kept at a station: the end of a neck, the middle of a cube, the root of a limb. None: nothing is kept there.
    pub fn kept(&self, id: &str, n: u16) -> Option<Affine3A> {
        let m = self.machine(id)?;
        let round = |v: usize| if v == 0 { None } else { Some(n as usize % v) };
        match id {
            
            "pegs" => round(self.pegs.len()).map(|i| self.pegs[i]),
            "yard" => round(self.cubes.len()).map(|i| Affine3A::from_translation(self.cubes[i])),
            _ => station::place(m.make, &m.spec, n).map(|p| m.at * p),
        }
    }
    /// Where one goes to see everything, from the street down: the station, where one stands, what one looks at.
    pub fn tour(&self) -> Vec<(&'static str, Vec3, Vec3)> {
        self.machines.iter().filter(|m| !m.make.is_empty()).map(|m| (m.id, m.watch(), m.spot([0.0, 1.5, 0.0]))).collect()
    }
    /// How many metres long a way is: for `plan::graph`. And of one that goes past a station that puts something down on it (`way@station`), how far along it that is.
    pub fn long(&self, id: &str) -> Option<f32> {
        let Some((way, at)) = id.split_once('@') else { return self.way(id).map(|w| w.track.long()) };
        // (in a great house: where on it one comes to the edge, and falls)
        if at == "fall" { return self.way(way).and_then(|w| crate::civ::own::great::rails::falls(&w.track)).map(|f| f[0]); }
        let mouth = self.machine(at)?.place("out.1")?.0;
        self.way(way).map(|w| w.track.near(mouth).0)
    }
}
/// The house, 0 the municipal one, 1 the black one; 2 and 3 are the two great ones, and those are laid out elsewhere (`civ/own/great/course.rs`).
pub fn layout(n: u8) -> &'static Layout {
    static ALL: [OnceLock<Layout>; plan::HOUSES as usize] = [const { OnceLock::new() }; plan::HOUSES as usize];
    let n = n.min(plan::HOUSES - 1);
    ALL[n as usize].get_or_init(|| if plan::is_great(n) { crate::civ::own::great::course::lay(n) } else { unreachable!() })
}
/// Every cell of a house in which something goes by, or stands: whoever hangs a pipe there will be sorry.
pub fn busy(n: u8) -> &'static FxHashSet<IVec3> {
    static ALL: [OnceLock<FxHashSet<IVec3>>; plan::HOUSES as usize] = [const { OnceLock::new() }; plan::HOUSES as usize];
    let n = n.min(plan::HOUSES - 1);
    ALL[n as usize].get_or_init(|| {
        let l = layout(n);
        let mut v = FxHashSet::default();
        super::cut::through(l, |c, _, _, _| { v.insert(c); });
        // (the well of the cage, and before its door on every floor)
        if let Some(((x0, z0, x1, z1), out, stops)) = house(n).cage() {
            let (dx, dz) = crate::world::block::DIR[out];
            for y in stops[stops.len() - 1] + 1..=stops[0] + 7 { for z in z0..=z1 { for x in x0..=x1 { v.insert(IVec3::new(x, y, z)); if stops.iter().any(|f| (1..=3).contains(&(y - f))) { v.insert(IVec3::new(x + dx, y, z + dz)); } } } }
        }
        for m in &l.machines {
            let Some(k) = station::by_id(m.make) else { continue };
            let r = k.bones(&m.spec);
            let f = r.solve(&r.still(), &[]);
            let mut put = |a: Vec3, b: Vec3| { let (a, b) = ((a + 0.02).floor().as_ivec3(), (b - 0.02).floor().as_ivec3()); for y in a.y..=b.y { for z in a.z..=b.z { for x in a.x..=b.x { v.insert(IVec3::new(x, y, z)); } } } };
            for q in &r.lumps {
                let t = m.at * f.bones[q.bone as usize];
                let c = t.transform_point3((q.lo + q.hi) * 0.5);
                let h = (q.hi - q.lo) * 0.5;
                let e = (t.transform_vector3(Vec3::X * h.x).abs() + t.transform_vector3(Vec3::Y * h.y).abs() + t.transform_vector3(Vec3::Z * h.z).abs()).max(Vec3::splat(0.03));
                put(c - e, c + e);
            }
            // (and somebody works there)
            for p in [m.desk(), m.hand(), m.beside(), m.watch()] { put(p - Vec3::new(0.5, 0.0, 0.5), p + Vec3::new(0.5, 2.0, 0.5)); }
        }
        v
    })
}
/// What is solid of all the machines of a house, in its own room, and of the belts, chutes and lifts between them where they go by no higher than somebody's chest: nobody walks through that.
pub fn solid(n: u8) -> &'static [[f32; 6]] {
    static ALL: [OnceLock<Vec<[f32; 6]>>; plan::HOUSES as usize] = [const { OnceLock::new() }; plan::HOUSES as usize];
    let n = n.min(plan::HOUSES - 1);
    ALL[n as usize].get_or_init(|| {
        let (h, l) = (house(n), layout(n));
        let mut v: Vec<[f32; 6]> = l.machines.iter().filter_map(|m| station::by_id(m.make).map(|k| (m, k.bones(&m.spec)))).flat_map(|(m, r)| r.solid.iter().map(|b| boxed(&m.at, b)).collect::<Vec<_>>()).collect();
        let floors: Vec<f32> = h.decks.iter().chain(h.hung).chain([&h.hall]).map(|f| *f as f32 + 1.0).collect();
        for w in l.ways.iter().filter(|w| w.drawn && matches!(w.kind, Kind::Belt | Kind::Chute | Kind::Lift)) {
            let long = w.track.long();
            let m = (long / 0.5).ceil().max(1.0) as i32;
            let side = lay::girth(w.kind).side * 0.8;
            for i in 0..m {
                let (a, b) = (w.track.at(long * i as f32 / m as f32).0, w.track.at(long * (i + 1) as f32 / m as f32).0);
                let (lo, hi) = (a.min(b) - Vec3::new(side, 0.25, side), a.max(b) + Vec3::new(side, 0.15, side));
                if floors.iter().any(|f| hi.y > f + 0.3 && lo.y < f + 1.5) { v.push([lo.x, lo.y, lo.z, hi.x, hi.y, hi.z]); }
            }
        }
        v
    })
}
/// A box, carried from one room into another that is a quarter turn from it, or half a one.
pub fn boxed(t: &Affine3A, b: &[f32; 6]) -> [f32; 6] {
    let (p, q) = (t.transform_point3(Vec3::new(b[0], b[1], b[2])), t.transform_point3(Vec3::new(b[3], b[4], b[5])));
    let (a, c) = (p.min(q), p.max(q));
    [a.x, a.y, a.z, c.x, c.y, c.z]
}
 }
pub mod lamps { use crate::world::block::*; use bloom_mill::lights::Fixture; use glam::{Affine3A, IVec3, Vec3};
/// What sort of light it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Make {
    /// over whoever is worked on in a machine: which lamp that is says the machine ([`over`])
    Over,
    /// at the door of a stair, and in the wall over its landings: behind bars
    Stair,
    Landing,
    /// under the ceiling over the head of the staff's stair, in the yard
    Watch,
    /// the number of the floor, in the wall beside the stair
    Number,
    /// embers in a basket on a foot of iron
    Brazier,
    /// the fire under the shaft
    Bed,
    /// what shows through the joints of the stack
    Crack,
    /// strips under the ceiling of the rooms people are let into; tubes on chains over a counter, that go out when the shop does; a bulb over a bench
    Strip,
    Tube,
    Bulb,
    /// over a door; a lip of light round an opening; letters
    Door,
    Lip,
    Letters,
    /// on a pole in the yard
    Pole,
    /// what burns down there, and shows in the front: an eye in the gable, or a slit from the ground to the roof; and in the tall windows of the hall
    Eye,
    Panes,
    /// out of the top of the stack; out of a flare
    Crown,
    Flare,
}
/// What the picture makes of one: its colour, how strong it is (one is a good bulb), how many metres it reaches, half the width of its cone a metre away from it (nought: it shines all round), and how much
/// it wavers (nought: electric, one: a fire in a draught).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shine {
    pub hue: [f32; 3],
    pub strong: f32,
    pub far: f32,
    pub wide: f32,
    pub wavers: f32,
}
const AMBER: [f32; 3] = [1.0, 0.46, 0.13];
const FIRES: [f32; 3] = [1.0, 0.36, 0.08];
const CARBIDE: [f32; 3] = [0.86, 0.95, 1.0];

impl Make {
    pub fn shine(self, kuro: bool) -> Shine {
        let s = |hue, strong, far, wide, wavers| Shine { hue, strong, far, wide, wavers };
        match self {
            Make::Over => s(if kuro { CARBIDE } else { AMBER }, 1.0, 9.0, 0.7, 0.0),
            Make::Stair | Make::Landing => s(if kuro { [1.0, 0.10, 0.045] } else { AMBER }, 0.45, 5.0, 0.0, 0.0),
            Make::Watch => s(CARBIDE, 0.6, 5.0, 0.5, 0.0),
            Make::Number => s(if kuro { CARBIDE } else { AMBER }, 0.35, 4.0, 0.0, 0.0),
            Make::Brazier => s(FIRES, 0.9, 7.0, 0.0, 0.8),
            Make::Bed => s(FIRES, 2.4, 42.0, 0.0, 1.0),
            Make::Crack => s(FIRES, 0.3, 3.5, 0.0, 0.6),
            Make::Strip => s(CARBIDE, 0.7, 6.0, 0.9, 0.0),
            Make::Tube => s(CARBIDE, 0.7, 6.0, 0.7, 0.0),
            Make::Bulb => s(AMBER, 0.9, 6.0, 0.6, 0.0),
            Make::Door => s(CARBIDE, 0.6, 5.0, 0.6, 0.0),
            Make::Lip => s(AMBER, 0.5, 4.0, 0.0, 0.0),
            Make::Letters => s([1.0, 0.16, 0.06], 0.8, 9.0, 0.0, 0.1),
            Make::Pole => s(AMBER, 1.0, 9.0, 0.0, 0.2),
            Make::Eye => s(FIRES, 1.6, 24.0, 0.0, 0.7),
            Make::Panes => s(FIRES, 0.5, 9.0, 0.0, 0.5),
            Make::Crown => s(FIRES, 2.6, 40.0, 0.0, 1.0),
            Make::Flare => s(FIRES, 1.8, 30.0, 0.0, 1.0),
        }
    }
    /// What it is made of. (What it throws into the room in the game's own light stands with the block: `world/block.rs`.)
    pub fn block(self, kuro: bool) -> State {
        match self {
            Make::Over | Make::Stair | Make::Landing | Make::Brazier => LAMPLIGHT,
            Make::Watch | Make::Strip => st(LED_WHITE, shape::CEIL),
            Make::Door => LED_WHITE,
            Make::Number => if kuro { NEON_BAR_WHITE } else { NEON_BAR_AMBER },
            Make::Lip => NEON_BAR_AMBER,
            Make::Bed | Make::Pole | Make::Eye | Make::Crown | Make::Flare => EMBER,
            Make::Crack => MAGMA,
            Make::Tube => st(LAMP_TUBE, shape::SLAB_TOP),
            Make::Bulb => st(LAMP_WARM, shape::SLAB_TOP),
            Make::Letters => TUBE_I,
            Make::Panes => PANES_LIT,
        }
    }
}

/// One light. (A word, a number, a pit full of embers is one, of many blocks.)
#[derive(Clone, Debug)]
pub struct Lamp {
    pub make: Make,
    /// the floor it lights; and which machine it belongs to, if it belongs to one
    pub floor: i32,
    pub of: &'static str,
    /// the middle of what glows, in the house's own room, and which way it looks (nought: all round)
    pub at: Vec3,
    pub way: Vec3,
    pub shine: Shine,
    pub blocks: Vec<(IVec3, State)>,
    pub why: &'static str,
    /// a lamp as a thing: which, and where it is screwed on (that is over it; what it is there for is behind it, down there), or where it stands
    pub fixture: Option<(Fixture, Affine3A)>,
}

/// Which lamp hangs over a machine, and why.
pub(in crate::civ::own) fn over(make: &str, kuro: bool) -> (Fixture, &'static str) {
    let plain = if kuro { Fixture::Carbide } else { Fixture::Shade };
    match make {
        // (here something is taken off somebody, or out of them: as light as day, and there without mercy)
        "undoer" | "header" => (Fixture::Eyes, "whoever takes somebody apart has to see what they are doing"),
        "exam" | "wipe" => (Fixture::Eyes, "whoever looks into somebody's head wants light for it"),
        "interview" => (Fixture::Eyes, "whoever is asked has the light in their face"),
        // (these two have light of their own, more than enough: only the lever has a lamp)
        "lamps" | "copyist" => (Fixture::Cage, "the lever"),
        "receive" => (plain, "whoever comes off the plate is to be seen coming"),
        "vault" => (plain, "the faces in the wall"),
        "hopper" => (plain, "whoever goes over the rim"),
        "porter" | "magpie" | "locks" => (plain, "whoever has something taken off them is to be seen, by those who come after them as well"),
        "broker" => (plain, "whoever says what a thing is worth holds it to the light"),
        _ => (plain, "whoever hangs there is to be seen"),
    }
}
 }
