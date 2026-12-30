pub mod numbers { use crate::world::block::*; use glam::*; pub fn stands((x, z): (f32, f32), y: f32, dir: usize) -> Affine3A {
    use std::f32::consts::FRAC_PI_2;
    let turn = match dir { N => 0.0, E => -FRAC_PI_2, S => 2.0 * FRAC_PI_2, _ => FRAC_PI_2 };
    Affine3A::from_rotation_translation(Quat::from_rotation_y(turn), Vec3::new(x, y, z))
}
 }
pub mod course { use bloom_mill::flow::*; use bloom_mill::station::{self, dock, Spec}; use bloom_mill::track::Track; use glam::*;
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
 }
