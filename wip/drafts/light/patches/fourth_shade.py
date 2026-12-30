P=[
("""        l.set_param(Param::ENERGY, p.power * much * m.air.dusk.shade);
        true""","""        l.set_param(Param::ENERGY, p.power * much * m.air.dusk.shade);
        // (and one sees it: the smoke stands in its light, and whoever goes by before it is black)
        m.air.cones.push(Cone { at: from, way: -z, hue: p.hue, power: 1.6 * much * p.power, reach: 30.0, wide: (WIDE + 2.0).to_radians().cos() });
        true"""),
("""use crate::great::{self, Great};""","""use crate::great::{self, Great};
use crate::mill_air::Cone;"""),
]
