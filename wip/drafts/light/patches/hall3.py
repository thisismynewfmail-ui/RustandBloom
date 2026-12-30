P=[
("""doors: vec![("furnace.a", 1), ("furnace.b", 2), ("ladle.a", 4)], shade: shade(house), plan });""","""doors: vec![("furnace.a", 1), ("furnace.b", 2), ("ladle.a", 4)], cases: cases(), shade: shade(house), plan });"""),
("""// ------------------------------------------------------------------------------------------ the hall as it runs
""","""/// On a shelf in the cabin, at the window that looks at the fires: she herself, the two towers and one of the wheels' drops, at a twentieth of their size.
fn cases() -> Vec<(&'static str, Affine3A, f32)> {
    [("press.w", 43.0), ("old", 46.0), ("press.e", 49.0)].map(|(id, a)| (id, Affine3A::from_translation(at(a, 58.2, -26.0)), 0.05)).to_vec()
}

// ------------------------------------------------------------------------------------------ the hall as it runs
"""),
("""/// that have not been built; `falls`, `home`, `in`: other beats for the fall itself.""","""/// that have not been built; `falls`, `home`, `in`: other beats for the fall itself; `out` with which beat the current goes from all of the house, for forty-eight of them."""),
("""    every: u32,
    from: f64,""","""    every: u32,
    from: f64,
    /// and with which one the current goes, if it does
    out: f64,"""),
("""every, from: num("beat", 108.0) as f64,""","""every, from: num("beat", 108.0) as f64, out: num("out", -1.0) as f64,"""),
("""        // ---- and everybody who is somebody in it, for whoever draws people""","""        let dark = self.out >= 0.0 && beat >= self.out && beat < self.out + 48.0;
        let stations = stations.into_iter().map(|s| Station { dark: s.dark || dark, ..s }).collect();
        // ---- and everybody who is somebody in it, for whoever draws people"""),
("""power: 0xFF, still""","""power: if dark { 0 } else { 0xFF }, still"""),
]
