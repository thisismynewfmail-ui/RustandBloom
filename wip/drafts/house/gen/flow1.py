import re
P='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/flow.rs'
t=open(P).read()
def sub(a,b,n=1):
    global t
    assert t.count(a)>=1,('not there',a[:80])
    assert n==0 or t.count(a)==n,(t.count(a),a[:80])
    t=t.replace(a,b)
sub('''//! * whoever comes in from the side waits for a gap, and the ring does not wait for them.

use serde''','''//! * whoever comes in from the side waits for a gap, and the ring does not wait for them.
//!
//! **In a great house** there is more ([`Gears`]), and all of it goes by the beat ([`crate::pulse`]): rings that are never filled, wheels with hooks that turn as a whole, walls on which everybody goes on by a box
//! in the same moment, gates that shut a track while something rises through it; and at a switch somebody has to say by which way ([`Ask`]). How that moves is in `gears.rs`. In a town works there is none of it, and
//! nothing here is any different for it.

use crate::pulse::Pulse;
use serde''')
sub('''pub type St = u8;
pub type Tr = u8;
/// No station, no way.
pub const NO: u8 = 255;
''','''pub type St = u8;
pub type Tr = u16;
/// The number of a switch.
pub type Nd = u16;
/// No station; and no way.
pub const NO: St = St::MAX;
pub const NOWAY: Tr = Tr::MAX;
''')
sub('pub enum End { At(St), Node(u8) }','pub enum End { At(St), Node(Nd) }')
sub('''    /// round plates in a slot along the floor: whoever stands on one goes with it
    Plate,
}
''','''    /// round plates in a slot along the floor: whoever stands on one goes with it
    Plate,
    /// from box to box along a wall: whoever is on it hangs at its beginning until the wall moves, and then all go on together ([`Gang`])
    Drop,
    /// what is blown through it goes twelve metres in a second
    Pipe,
}

/// What may go on a way, where there are carriers of more than one sort: people hang in frames, whatever is being made stands on a table, heads ride in cups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Car {
    /// whatever comes
    #[default]
    Any,
    Frame,
    Table,
    Both,
    Cup,
}
impl Car {
    /// Does something of that sort go on such a way?
    pub fn takes(self, c: Car) -> bool {
        self == Car::Any || self == c || self == Car::Both && matches!(c, Car::Frame | Car::Table)
    }
}
''')
sub('''    pub mouths: Vec<(St, u8, Um)>,
}

/// Who runs''','''    pub mouths: Vec<(St, u8, Um)>,
    /// what may go on it
    pub car: Car,
    /// whoever has to wait for what goes past at its end waits so far before that
    pub line: Um,
    /// of a way that goes with the walls: so far along it one comes to the edge, and so far on it falls, or rises. Nothing: it goes level
    pub fall: [Um; 2],
}

/// Who runs''')
sub('''    /// for each switch the ring that comes into it, if one does
    ring: Vec<Tr>,
}
impl Graph {''','''    /// for each switch the ring that comes into it, if one does
    ring: Vec<Tr>,
    /// what there is of it only in a great house
    pub gears: Option<Box<Gears>>,
}
impl Graph {''')
sub('vec![vec![NO; posts.len()]; n];','vec![vec![NOWAY; posts.len()]; n];')
sub('let find = |id: &str| ways.iter().position(|t| t.id == id).map_or(NO, |i| i as Tr);','let find = |id: &str| ways.iter().position(|t| t.id == id).map_or(NOWAY, |i| i as Tr);')
sub('on.iter().find(|o| o.0 == n).map_or(NO, |o| find(o.1))','on.iter().find(|o| o.0 == n).map_or(NOWAY, |o| find(o.1))')
sub('t.main && t.to == End::Node(k as u8)).map_or(NO, |i| i as Tr)).collect();\n        Graph { posts, ways, nodes, way, on, ring }','t.main && t.to == End::Node(k as Nd)).map_or(NOWAY, |i| i as Tr)).collect();\n        Graph { posts, ways, nodes, way, on, ring, gears: None }')
sub('pub fn leads(&self, node: u8, to: St) -> Option<Tr> {\n        Some(self.way[node as usize][to as usize]).filter(|t| *t != NO)','pub fn leads(&self, node: Nd, to: St) -> Option<Tr> {\n        Some(self.way[node as usize][to as usize]).filter(|t| *t != NOWAY)')
sub('End::Node(n) => self.way[n as usize][to as usize] != NO }','End::Node(n) => self.way[n as usize][to as usize] != NOWAY }')
sub('''        if self.ways.len() > 250 || self.posts.len() > 250 || self.nodes.len() > 250 { bad.push("too much for one house".into()); }''','''        // (whoever is built into a station has its number in one byte of their berth, and there are others in it as well)
        if self.ways.len() > 60_000 || self.posts.len() > 200 || self.nodes.len() > 60_000 { bad.push("too much for one house".into()); }''')
sub('self.ways.iter().filter(|t| t.from == End::Node(n as u8)).collect();','self.ways.iter().filter(|t| t.from == End::Node(n as Nd)).collect();')
sub('if self.on[n] == NO && out.len() > 1 && self.ring[n] != NO {','if self.on[n] == NOWAY && out.len() > 1 && self.ring[n] != NOWAY {')
sub('if !self.ways.iter().any(|t| t.to == End::Node(n as u8)) {','if !self.ways.iter().any(|t| t.to == End::Node(n as Nd)) {')
# lanes
sub('''    /// whose coming to the door has been told last
    rang: Tok,
}
''','''    /// whose coming to the door has been told last
    rang: Tok,
    /// in a great house: by which way whoever is first goes on, if somebody has said it; the place for them there is kept, and they are on their way over the switch; and whoever waits there has let somebody by already
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<Tr>,
    #[serde(skip_serializing_if = "is_not")]
    pub goes: bool,
    #[serde(skip_serializing_if = "is_not")]
    gave: bool,
}
fn is_not(b: &bool) -> bool {
    !*b
}
''')
sub('Past(Tok, u8),','Past(Tok, Nd),')
sub('''    #[serde(default)]
    pub rush: u16,
    #[serde(skip)]
    out: VecDeque<Hap>,
}
''','''    #[serde(default)]
    pub rush: u16,
    /// the beat of the house
    #[serde(default, skip_serializing_if = "is_usual")]
    pub pulse: Pulse,
    /// how the wheels stand, and the walls, in a great house; and is the brake on that holds all the walls
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wheels: Vec<Turn>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gangs: Vec<March>,
    #[serde(default, skip_serializing_if = "is_not")]
    pub brake: bool,
    #[serde(skip)]
    pub(crate) out: VecDeque<Hap>,
    /// up to which beat everything has been done that is done on a beat
    #[serde(default, skip_serializing_if = "is_nought")]
    pub(crate) beaten: u64,
}
fn is_usual(p: &Pulse) -> bool {
    *p == Pulse::default()
}
fn is_nought(n: &u64) -> bool {
    *n == 0
}
''')
open(P,'w').write(t)
