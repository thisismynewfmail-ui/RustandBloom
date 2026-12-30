P=[
("""    /// how far one sees things in the house one is in
    sight: Sight,""","""    /// how far one sees things in the house one is in
    sight: Sight,
    /// how many beats a great house has had: its blowers go by that
    beat: Option<f64>,"""),
("""        self.sight = *Sight::of(self.works.as_ref().and_then(|w| w.house).unwrap_or(0));""","""        self.sight = *Sight::of(self.works.as_ref().and_then(|w| w.house).unwrap_or(0));
        self.beat = None;"""),
("""    /// How much of the light there is that stands in the shaft just now:""","""    /// Which beat it is in the great house one is in: said once in every picture.
    pub fn beats(&mut self, beat: f64) {
        self.beat = Some(beat);
    }
    /// How much of its light one of the fires gives just now.
    fn gains(&self, h: &Hearth) -> f32 {
        match self.beat { Some(b) => h.blown(self.clock, b, self.calm), None => h.gain(self.clock, self.calm) }
    }
    /// How much of the light there is that stands in the shaft just now:"""),
("""w.fires.get(1).map_or(1.0, |h| h.gain(self.clock, self.calm)) * (0.86""","""w.fires.get(1).map_or(1.0, |h| self.gains(h)) * (0.86"""),
("""self.felt.first().and_then(|f| w.fires.get(f.i)).map_or(1.0, |h| h.gain(self.clock, self.calm));""","""self.felt.first().and_then(|f| w.fires.get(f.i)).map_or(1.0, |h| self.gains(h));"""),
("""*o = (Hearth { power: h.power * f.k, ..h }, 1.0 + (h.gain(self.clock, self.calm) - 1.0) * f.k);""","""let gain = match self.beat { Some(b) => h.blown(self.clock, b, self.calm), None => h.gain(self.clock, self.calm) };
            *o = (Hearth { power: h.power * f.k, ..h }, 1.0 + (gain - 1.0) * f.k);"""),
]
