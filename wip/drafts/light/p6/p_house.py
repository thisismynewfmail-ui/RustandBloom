# bloom_godot/src/great_house.rs
P=[
("""    for (w, l) in g.ways.iter().zip(&mut net.ways) { if w.fall[1] > 0 { *l = l.clone().falls((w.fall[0] + w.fall[1]) as f32 / 1e6 * l.k); } }
""","""    for (w, l) in g.ways.iter().zip(&mut net.ways) {
        if w.fall[1] == 0 { continue; }
        // (down a pier they hang with their faces to the wall, for that is where one stands and looks on: on the gallery)
        *l = if w.id.starts_with("pier") { l.clone().turned(WALL, WALL) } else { l.clone().falls((w.fall[0] + w.fall[1]) as f32 / 1e6 * l.k) };
    }
"""),
("""doors: vec![("furnace.a", 1), ("furnace.b", 2), ("ladle.a", 4)], cases: cases(),
        every: gear::STROKE, stroke:""","""doors: vec![("furnace.a", 1), ("furnace.b", 2), ("ladle.a", 4), ("ladle.b", 5)], cases: cases(),
        stroke:"""),
("""round: false, bars: 7.0 } }""","""round: false, bars: -1.0 } }"""),
("""/// What the street sees of whoever goes by up there: the dial over the word, within the ring of its twelve lamps; and in Kurogane the slit.
""","""/// What the street sees of whoever goes by up there: the dial over the word, within the ring of its twelve lamps; and in Kurogane there is no pane in the slit, and one sees nothing of them but that they go by before what burns there.
"""),
("""use glam::{Vec2, Vec3};
""","""use glam::{Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;
"""),
("""/// Is all of that known of a house?""","""/// Into the left wall, for whoever hangs before it.
const WALL: f32 = -FRAC_PI_2;

/// Is all of that known of a house?"""),
("""use bloom_mill::pulse::gear;
""",""""""),
]
