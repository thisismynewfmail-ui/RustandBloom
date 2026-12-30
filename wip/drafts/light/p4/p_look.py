# bloom_core/src/life/mill/look.rs
P=[
("""/// Everything there is to be seen of one works.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {""","""/// One of the walls of a great house, a row that falls or a road on which tables rise: all who are in it go on in the same moment (`bloom_mill::gears`), and whoever draws that has to know which moment it was.
#[derive(Clone, Debug, PartialEq)]
pub struct Wall {
    /// the ways that go with it
    pub ways: Vec<Tr>,
    /// with which beat of the house its last stroke has begun, and with which it is due again
    pub since: f64,
    pub next: f64,
}
/// Everything there is to be seen of one works.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {"""),
("""    pub yours: Vec<Tok>,
""","""    pub yours: Vec<Tok>,
    /// in a great house: its walls that move
    pub walls: Vec<Wall>,
"""),
("""        let ways = g.ways.iter().zip(&f.lanes).enumerate().map(|(t, (w, q))| Way {
            tr: t as Tr, id: w.id.as_str().into(), long: w.um as f32 / 1e6, speed: if f.moves(g, t) { f.mm_s(w) as f32 / 1000.0 } else { 0.0 },""","""        // ---- the walls of a great house: when each of them has set out last; and whatever goes with one is as fast as that is just now
        let walls = g.gears.iter().flat_map(|q| q.gangs.iter().zip(&f.gangs)).map(|(a, m)| Wall { ways: a.ways.clone(), since: if m.moving || m.gone > 0 { m.since as f64 } else { -1e9 }, next: m.next as f64 }).collect();
        let falls = |t: usize| {
            let q = g.gears.as_ref()?;
            let k = q.goes_with(t as Tr)?;
            let (m, u) = (&f.gangs[k], f.pulse.at(f.now) - f.gangs[k].since as f64);
            let at = |u: f64| gears::along(&g.ways[t], u, q.gangs[k].road) as f32 / 1e6;
            Some(if m.moving { (at(u + 0.02) - at(u - 0.02)) / (0.04 * pulse::LONG as f32 / 1000.0) } else { 0.0 })
        };
        let ways = g.ways.iter().zip(&f.lanes).enumerate().map(|(t, (w, q))| Way {
            tr: t as Tr, id: w.id.as_str().into(), long: w.um as f32 / 1e6, speed: falls(t).unwrap_or_else(|| if f.moves(g, t) { f.mm_s(w) as f32 / 1000.0 } else { 0.0 }),"""),
(""" kept, with, yours, power:""",""" kept, with, yours, walls, power:"""),
("""use bloom_mill::station::{self, Job, Mind};""","""use bloom_mill::station::{self, Job, Mind};
use bloom_mill::{gears, pulse};"""),
]
