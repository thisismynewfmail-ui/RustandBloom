P=[
("""    pub hides: f32,
""","""    pub hides: f32,
    /// how wet its floors are, how many embers go up through all of it (a share of nine hundred), and how brightly the light stands in the air that comes in through its windows
    pub wet: f32,
    pub swarm: f32,
    pub rays: f32,
"""),
("""embers: 11.0, reaches: 0.0, bank: 0.0, hides: 0.034, shade: 0.0,""","""embers: 11.0, reaches: 0.0, bank: 0.0, hides: 0.034, wet: 0.0, swarm: 0.0, rays: 0.0, shade: 0.0,"""),
("""embers: 7.0, reaches: 0.0, bank: 0.0, hides: 0.034, shade: 0.0,""","""embers: 7.0, reaches: 0.0, bank: 0.0, hides: 0.034, wet: 0.0, swarm: 0.0, rays: 0.0, shade: 0.0,"""),
("""    pub const MERIDIAN: Dusk = Dusk { own: 0.35,""","""    pub const MERIDIAN: Dusk = Dusk { wet: 0.85, swarm: 1.0, rays: 1.0, own: 0.35,"""),
("""    pub const KUROGANE: Dusk = Dusk { own: 0.45,""","""    pub const KUROGANE: Dusk = Dusk { wet: 1.0, swarm: 0.7, rays: 1.0, own: 0.45,"""),
(""""bank" => &mut self.bank,""",""""bank" => &mut self.bank, "wet" => &mut self.wet, "swarm" => &mut self.swarm, "rays" => &mut self.rays,"""),
]
