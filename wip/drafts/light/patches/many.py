P=[
("""struct Waits { look: Look, of: Place, high: f32, since: u32, said: u32 }""","""struct Waits { look: Look, of: Place, at: Vec3, since: u32, said: u32 }"""),
("""    beat: u32,
    asked: u32,
    turn: usize,""","""    beat: u32,
    asked: u32,
    /// how many may be asked in one picture what they look like
    asks: u32,
    turn: usize,"""),
("""    /// From here on it is the next picture.
    pub fn begins(&mut self) {
        self.beat = self.beat.wrapping_add(1);
        self.asked = 0;
    }""","""    /// From here on it is the next picture. `asks`: so many of them may be asked in it what they look like. (Whoever has a face has to be copied.)
    pub fn begins(&mut self, asks: u32) {
        self.beat = self.beat.wrapping_add(1);
        (self.asked, self.asks) = (0, asks);
    }"""),
("""            // (one in a picture is asked: whoever has a face has to be copied)
            None if self.asked < 1 => if let Some(look) = look() { self.asked += 1; self.wait.insert(who, Waits { look, of, high: at.translation.y, since: beat, said: beat }); },""","""            None if self.asked < self.asks => if let Some(look) = look() { self.asked += 1; self.wait.insert(who, Waits { look, of, at: at.translation.into(), since: beat, said: beat }); },"""),
("""    /// that place be seen from there; `light`: how light it is somewhere.""","""    /// that place be seen from there; `light`: how light it is somewhere; `hall`: or there is one light for all of it ([`Floor::hall`])."""),
("""dt: f32, shows: &dyn Fn(Vec3) -> bool, light: &mut dyn FnMut(Vec3) -> [f32; 4], floor: &mut Floor, on: &mut Gd<Node3D>) {""","""dt: f32, shows: &dyn Fn(Vec3) -> bool, light: &mut dyn FnMut(Vec3) -> [f32; 4], hall: Option<u64>, floor: &mut Floor, on: &mut Gd<Node3D>) {"""),
("""            c.up = floor.put_in(c.key, c.kind, *room, Some((c.of.lo, c.of.hi)), on, false);""","""            c.up = floor.put_under(c.key, c.kind, *room, Some((c.of.lo, c.of.hi)), hall, on, false);"""),
("""        if let Some(c) = dim.map(|i| &mut self.all[i]) {""","""        if let Some(k) = hall {
            let bright = floor.hall_bright(k);
            for c in self.all.iter_mut().filter(|c| c.up) { c.bright |= bright; }
        } else if let Some(c) = dim.map(|i| &mut self.all[i]) {"""),
("""        // (those who are near one another: they will be seen together, and not be seen together)
        let mut who: Vec<(i32, u64)> = self.wait.iter().filter(|w| w.1.of.no == of).map(|w| ((w.1.high * 2.0) as i32, *w.0)).collect();""","""        // (those who are near one another: they will be seen together, and not be seen together. In a town that is a floor; in a great hall whoever has waited longest is put together with those who hang nearest to them,
        // for neighbours on a rail stay neighbours, and a dozen from all over the hall would always be in the picture)
        let first = self.wait.iter().filter(|w| w.1.of.no == of).min_by_key(|w| (std::cmp::Reverse(beat.wrapping_sub(w.1.since)), *w.0)).map_or(Vec3::ZERO, |w| w.1.at);
        let mut who: Vec<(i32, u64)> = self.wait.iter().filter(|w| w.1.of.no == of).map(|w| (if hall.is_some() { (w.1.at.distance(first) * 100.0) as i32 } else { (w.1.at.y * 2.0) as i32 }, *w.0)).collect();"""),
]
