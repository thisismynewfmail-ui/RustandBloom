# bloom_godot/src/mill_air.rs
P=[
("""        let Some(w) = self.works.take() else { return };
        for (n, v) in w.vents.iter().enumerate() {
""","""        let Some(w) = self.works.take() else { return };
        // ---- a ladle that goes over a great hall burns over its lip, as high as somebody, and leaves sparks behind it: one sees it from everywhere, and by it everything else
        let mut burns: Vec<(usize, Vent)> = vec![];
        for (i, (at, much)) in self.carried.iter().filter(|(_, c)| w.great() && c.1 > 0.15) {
            let up = |x: f32, y: f32, z: f32, what: Fx, much: f32| Vent { at: *at + Vec3::new(x, y, z), way: Vec3::Y, what, much };
            let v = [up(-0.42, 0.30, 0.20, Fx::Fire, 4.2 + 1.6 * much), up(0.44, 0.30, -0.16, Fx::Fire, 4.2 + 1.6 * much), up(0.02, 0.34, -0.40, Fx::Fire, 4.2 + 1.0 * much), up(0.0, 0.6, 0.0, Fx::Embers, 3.0 * much), up(0.0, 1.6, 0.0, Fx::Smoke, 1.6 * much)];
            burns.extend(v.into_iter().enumerate().map(|(k, v)| (0x200 + i * 8 + k, v)));
        }
        for (n, v) in w.vents.iter().enumerate().chain(burns.iter().map(|(n, v)| (*n, v))) {
"""),
]
