
// ------------------------------------------------------------------ in a press (`pressed.rs`, `droid::pressed`)

impl NpcRig {
    /// They are to go into a press, and will be so and so when it has done with them. Somebody else works that out while they are still on the way: some tenths
    /// of a second. (Whoever is a block already is not pressed again.)
    pub fn press_soon(&mut self, due: Due) {
        if self.pressing.as_ref().is_some_and(|p| p.due == due) || self.figure().is_none_or(|f| f.pressed.is_some()) {
            return;
        }
        self.press_off();
        self.pressing = self.person.as_ref().map(|p| Box::new(Pressing::soon(p, due)));
    }
    /// Is that ready? `wait`: stand still until it is (for the studio).
    pub fn press_ready(&mut self, wait: bool) -> bool {
        self.pressing.as_mut().is_some_and(|p| p.ready(wait))
    }
    /// The walls, the jaws, the rolls or the flames as they stand just now (`Held::crush`; nothing, if there are none), and how far they have been folded up
    /// (`Held::fold`). `own`: from the metres of the machine to their own. After they have been posed, and before `show`. False as long as it is not ready.
    pub fn press(&mut self, c: Option<&Crush>, fold: f32, own: &glam::Affine3A) -> bool {
        let (Some(p), Some(inst), Some(skel)) = (&mut self.pressing, &mut self.inst, self.skel) else { return false };
        match c {
            Some(c) => p.walls(inst, skel, c, fold, own),
            None => { p.off(inst, skel); false }
        }
    }
    /// Nobody is going to press them after all.
    pub fn press_off(&mut self) {
        if let (Some(mut p), Some(inst), Some(skel)) = (self.pressing.take(), &mut self.inst, self.skel) {
            p.off(inst, skel);
        }
    }
}

#[godot_api(secondary)]
impl NpcRig {
    /// For the studio: in a press, so far along (`k`, 0 .. 1), by what is done there: `how` one of cube, plate, slag, strips; `side`, `much`, `press_seed`, `lot`. Says where
    /// the middle of the chamber is, in the space they stand in, and half the way between its walls.
    #[func]
    fn press_show(&mut self, o: VarDictionary) -> VarDictionary {
        let n = |k: &str, d: f32| o.get(k).and_then(|v| v.to_string().parse::<f32>().ok()).unwrap_or(d);
        let how = o.get("how").and_then(|v| Pressure::by_name(&v.to_string())).unwrap_or(Pressure::Cube);
        let (k, much, seed) = (n("k", 1.0), n("much", 0.5), n("press_seed", 1.0) as u32);
        let Some(size) = self.figure().map(|f| bloom_core::droid::pressed::size_of(f, how, glam::Vec3::splat(n("side", 0.0)), much, seed)) else { return VarDictionary::new() };
        self.press_soon(Due { how, size, much, seed, lot: Some(n("lot", 0.0) as u32).filter(|l| *l > 0) });
        self.press_ready(true);
        let Some((h, s)) = self.pressing.as_ref().and_then(|p| p.done()).map(|r| (r.far.half, r.far.shut)) else { return VarDictionary::new() };
        let over = |a: f32, b: f32| ((k - a) / (b - a)).clamp(0.0, 1.0);
        let to = |a: f32, b: f32, i: usize| h[i] * 1.25 + (s[i] - h[i] * 1.25) * over(a, b);
        let mut c = Crush { room: glam::Affine3A::from_translation(glam::Vec3::Y * (h.y + 0.05)), from: h, now: glam::Vec3::splat(9.0), fill: 0.0, nip: None, heat: 0.0, line: -9.0, through: false, torn: 0.0 };
        match how {
            Pressure::Cube => (c.now, c.fill) = (glam::Vec3::new(to(0.30, 0.55, 0), to(0.55, 0.86, 1), to(0.42, 0.68, 2)), over(0.80, 1.0)),
            Pressure::Slag => (c.now, c.heat, c.line) = (h + glam::Vec3::new(0.5, 0.0, 0.5), over(0.0, 0.2), h.y * (2.0 * much * over(0.1, 1.0) - 1.0)),
            // (they come through feet first)
            _ => (c.now.z, c.fill, c.nip, c.through, c.torn) = (size.z * 0.5, 1.0, Some((h.y * 1.08 * (2.0 * over(0.1, 0.95) - 1.0), 0.9)), true, if how == Pressure::Strips { 0.042 } else { 0.0 }),
        }
        self.press(Some(&c), over(0.0, 0.30), &glam::Affine3A::IDENTITY);
        self.apply();
        vdict! { "mid" => conv::v3(c.room.translation.into()), "now" => conv::v3(c.now), "half" => conv::v3(h), "nip" => c.nip.map_or(-9.0, |n| n.0) }
    }
}
