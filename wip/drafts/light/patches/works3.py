P=[
("""pub const WAY: u64 = 1 << 42;
""","""pub const WAY: u64 = 1 << 42;
/// What light there is all through a great hall, once for everything in it that goes all through it ([`light_of`]).
const HALL: u64 = 1 << 44;
pub fn light_of(h: &Here) -> Option<u64> {
    great::is(h.house).then_some(HALL | h.no << 32)
}
"""),
("""        for no in gone { floor.keep(|k| k & (STATION | WAY | LAMP) == 0 || k >> 32 & 0xFF != no); }""","""        for no in gone { floor.keep(|k| k & (STATION | WAY | LAMP | HALL) == 0 || k >> 32 & 0xFF != no); }"""),
("""            let here = h.here();
            for o in &mut all {
                let s = here.look.stations.iter().find(|s| s.st == o.st);
                o.goes_on(&here, s, &mut m);
                o.stands(&here, s, &mut m);
            }""","""            let here = h.here();
            for o in &mut all { o.goes_on(&here, here.look.stations.iter().find(|s| s.st == o.st), &mut m); }
            if let Some(g) = great::known(h.house) {
                // (there is a great deal in it, and all of it is known from the beginning)
                m.floor.reserves(PAGES);
                if let Some(k) = light_of(&here) {
                    let (lo, hi) = g.inside();
                    m.floor.hall(k, h.room, lo, hi, 4.0);
                    let mut r = Reader::new(m.store);
                    m.floor.hall_lit(k, &mut |p| round_it(&mut r, p));
                }
                takes_turns(&mut all, &m);
            }
            for o in &mut all { o.stands(&here, here.look.stations.iter().find(|s| s.st == o.st), &mut m); }"""),
("""        let turned = self.turned && self.dist < m.sight.machines;
        if !turned && (every == 0 || self.beat % every != 0) {
            self.says(m);
            return;
        }
""","""        let turned = self.turned && self.dist < m.sight.machines;
        if !turned && self.may.map_or(every == 0 || self.beat % every != 0, |m| !m) {
            self.says(m);
            return;
        }
        self.last = self.beat;
"""),
("""/// How much of a house runs, 0 .. 1.
fn runs(all: &[One]) -> f32 {""","""/// So many pages of the sheet a great house takes up.
const PAGES: usize = 192;
/// In a great hall a hundred machines are in the picture at once, and all of them move. The ten that count most are worked out in every picture, the next fourteen in every other, the rest in every sixth; and never more
/// than fourteen in one picture, whoever has waited longest first. (What stays a picture longer as it was is far off: there a hand's breadth is a dot.)
fn takes_turns(all: &mut [One], m: &Moment) {
    const MOST: usize = 14;
    let mut v: Vec<(f32, usize, u32)> = all.iter().enumerate().filter_map(|(i, o)| { let e = o.every(m); (e > 0).then(|| (o.dist * if o.run.is_some() { 0.6 } else { 1.0 }, i, e)) }).collect();
    v.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut due: Vec<(f32, usize)> = v.iter().enumerate().filter_map(|(n, (_, i, e))| {
        let late = all[*i].beat.wrapping_add(1).wrapping_sub(all[*i].last) as f32 / (*e).max(if n < 10 { 1 } else if n < 24 { 2 } else { 6 }) as f32;
        (late >= 1.0).then_some((late, *i))
    }).collect();
    due.sort_by(|a, b| b.0.total_cmp(&a.0));
    for o in all.iter_mut() { o.may = Some(false); }
    for (_, i) in due.into_iter().take(MOST) { all[i].may = Some(true); }
}
/// How much of a house runs, 0 .. 1.
fn runs(all: &[One]) -> f32 {"""),
("""    /// it is about something else than when it was worked out last
    turned: bool,
""","""    /// it is about something else than when it was worked out last
    turned: bool,
    /// in a great hall: is it among those that are worked out in this picture? And in which it was last
    may: Option<bool>,
    last: u32,
"""),
("""owed: 0.0, fresh: false, turned: true,""","""owed: 0.0, fresh: false, turned: true, may: None, last: 0,"""),
]
