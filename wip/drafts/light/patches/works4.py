P=[
("""const HALL: u64 = 1 << 44;
""","""const HALL: u64 = 1 << 44;
/// And the small ones that stand in glass cases there.
const CASE: u64 = 1 << 45;
"""),
("""floor.keep(|k| k & (STATION | WAY | LAMP | HALL) == 0 || k >> 32 & 0xFF != no); }""","""floor.keep(|k| k & (STATION | WAY | LAMP | HALL | CASE) == 0 || k >> 32 & 0xFF != no); }"""),
("""                takes_turns(&mut all, &m);""","""                m.air.beats(great_shade::beat(&here));
                takes_turns(&mut all, &m);"""),
("""                walls.show(&h.here(), &g.stroke, g, &mut m);
                h.walls = walls;""","""                walls.show(&h.here(), &g.stroke, g, &mut m);
                h.walls = walls;
                for (n, (id, at, scale)) in g.cases.iter().enumerate() {
                    if let Some(st) = g.plan.machines.iter().position(|q| q.id == *id) { m.floor.twin(CASE | h.no << 32 | n as u64, STATION | h.no << 32 | st as u64, &(h.room * *at), *scale, m.on); }
                }"""),
("""use crate::great_shade::Shade;""","""use crate::great_shade::{self, Shade};"""),
]
