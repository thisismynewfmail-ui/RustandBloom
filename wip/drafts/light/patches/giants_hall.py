P=[
("""    ("ladle.a", "ladle", -49, 46.0, 72.4, 'E'),
];""","""    ("ladle.a", "ladle", -49, 46.0, 72.4, 'E'), ("old", "old", -49, 46.0, 84.7, 'S'), ("two", "two", -49, 30.0, 88.0, 'S'), ("regulator", "regulator", 14, 46.0, 27.9, 'S'), ("points", "points", 14, 46.0, 54.0, 'S'),
    ("lantern", "lantern", 17, 38.0, 78.1, 'S'),
];"""),
(""""round" => "headline", "usher" => "head_frame", "stand" => "mangle", "tower" => "cuber", _ => "",""",""""round" => "headline", "usher" => "hang", _ => "","""),
("""        let a = if a < 27.0 && way == 'E' { a + i } else if a > 65.0 && way == 'W' { a - i } else { a };
        let dir = match way { 'E' => W, 'W' => E, 'S' => N, _ => S };
        let p = at(a, b, floor as f32 + 1.0);
        let spec = Spec { variant: (a as u32 + b as u32) as u8 % 3, long: if make == "ladle" { 24.0 } else { 1.0 }, house: great::black(house) };""","""        let a = if a < 27.0 && way == 'E' { a + i } else if a > 65.0 && way == 'W' { a - i } else { a };
        // (two hang where they are wanted, and not on a floor)
        let (a, y) = match id { "regulator" => (a, 15.3), "lantern" => { let l = LANTERN[great::black(house) as usize]; (l.x, l.y) }, _ => (a, floor as f32 + 1.0) };
        let dir = match way { 'E' => W, 'W' => E, 'S' => N, _ => S };
        let p = at(a, b, y);
        // (which of the two towers it is, and which of the five rolls)
        let long = match id { "ladle.a" => 24.0, "press.e" | "stand.2" => 2.0, "stand.3" => 3.0, "stand.4" => 4.0, "stand.5" => 5.0, _ => 1.0 };
        let spec = Spec { variant: (a as u32 + b as u32) as u8 % 3, long, house: great::black(house) };"""),
("""    if within(a, 41 + slim, 51 - slim) && within(b, 80 + slim, BACK) {
""","""    if within(a, 41 + slim, 51 - slim) && within(b, 80 + slim, BACK) {
        // (she herself is a machine as high as four storeys, `station/old.rs`: this is only her neck)
        if y < -20 { return None; }
"""),
("""        if within(a, 44, 48) && within(y, -48, -44) { return Some(if b < 83 { if y == -48 { EMBER } else { AIR } } else if y < -46 { EMBER } else { MAGMA }); }
        if within(a, 45, 47) && y == -38 && b < 81 { return Some(AIR); }
        if (y == -31 || y == -24) && (within(a, 43, 45) || within(a, 47, 49)) && b == 80 + slim { return Some(EMBER); }
""",""""""),
("""        return Some(if hash01(3, &[a as i64, y as i64, b as i64]) < if y < -21 { 0.05 } else { 0.012 } { EMBER }""","""        return Some(if hash01(3, &[a as i64, y as i64, b as i64]) < 0.012 { EMBER }"""),
("""    // (the arm on which the great lamp hangs)
    let l = LANTERN[k as usize];
    if y == 20 && b == 79 && within(a, (l.x as i32).min(43), (l.x as i32).max(48)) { return Some(IRON_WEEP); }
    if a == l.x as i32 && b == 79 && within(y, 17, 20) { return Some(if y == 18 { LAMP_WARM } else { IRON_WEEP }); }
    None""","""    None"""),
("""pub const LANTERN: [Vec3; 2] = [Vec3::new(38.0, 18.5, 77.8), Vec3::new(54.0, 18.5, 77.8)];""","""pub const LANTERN: [Vec3; 2] = [Vec3::new(38.0, 18.5, 78.1), Vec3::new(54.0, 18.5, 78.1)];"""),
("""    /// how long what each station does over and over takes, and out of what it is written
    jobs: Vec<Option<(Job, &'static str, f32, bool)>>,""","""    /// what each station does over and over
    jobs: Vec<Option<Does>>,"""),
("""struct Trial {
    house: u8,""","""/// What a station does there over and over: out of what that is written, what it is called, how long it takes by its own score, and when.
#[derive(Clone, Copy)]
struct Does { job: Job, option: &'static str, long: f32, takes: u8, how: How }
#[derive(Clone, Copy, PartialEq)]
enum How {
    /// somebody comes into it with every stroke: it is one of the falling row
    Row,
    /// again as soon as it is through, after a moment
    Over,
    /// what is heavy goes by the beat of the house: once in so many, beginning with that one of them; `same`: whoever is in it stays in it
    Beats { every: u32, on: u32, same: bool },
}
struct Trial {
    house: u8,"""),
("""        let make = station::by_id(m.make)?;
        let row = boxed(self, m.id);
        // (whoever stands empty in the drawing is empty here: only so many hang in the boxes at a time)
        if m.make == "ladle" {
            // (up, across the whole hall and back, over and over: it is the sun of the place)
            let option = make.option("over")?;
            let job = Job { option, seed: 5, has: 0, much: 1.0, at: Vec3::new(0.0, 0.0, -12.0), ..Default::default() };
            let s = (make.score)(&make.bones(&m.spec), &m.spec, &job);
            return Some((job, make.options[option as usize].id, s.long, false));
        }""","""        let make = station::by_id(m.make)?;
        let row = boxed(self, m.id);
        // (the great ones; and the ladle, that goes up, across the whole hall and back, over and over: it is the sun of the place)
        let great = match m.id {
            "ladle.a" => Some(("over", How::Over)),
            "old" => Some(("tap", How::Beats { every: gear::TAP, on: 0, same: false })),
            "regulator" => Some(("beat", How::Beats { every: 64, on: 0, same: true })),
            "press.w" => Some(("brick", How::Beats { every: 64, on: 0, same: false })),
            "press.e" => Some(("bar", How::Beats { every: 64, on: 32, same: false })),
            "points" => Some(("call", How::Beats { every: 16, on: 8, same: false })),
            "two" => Some(("look", How::Beats { every: 32, on: 20, same: false })),
            "stand.1" | "stand.2" | "stand.3" | "stand.4" | "stand.5" => Some(("iron", How::Beats { every: 128, on: 24 * (m.spec.long as u32 - 1), same: false })),
            _ => None,
        };
        if let Some((option, how)) = great {
            let option = make.option(option)?;
            let q = &make.options[option as usize];
            let whole = q.takes & takes::BODY != 0;
            let beat = if let How::Beats { on, .. } = how { on } else { 0 };
            let job = Job { option, seed: 5 + n as u64 * 31, has: if whole { 0x3F } else { 0 }, tall: 1.65, grade: 4, awake: whole, cruel: 0.5, fight: 0.6, much: 1.0, at: Vec3::new(0.0, 0.0, -12.0), beat, ..Default::default() };
            let s = (make.score)(&make.bones(&m.spec), &m.spec, &job);
            return Some(Does { job, option: q.id, long: s.long, takes: q.takes, how });
        }
        // (whoever stands empty in the drawing is empty here: only so many hang in the boxes at a time)"""),
("""        Some((job, make.options[option].id, s.long, row.is_some()))
    }""","""        Some(Does { job, option: make.options[option].id, long: s.long, takes: make.options[option].takes, how: if row.is_some() { How::Row } else { How::Over } })
    }"""),
("""            if let Some((job, option, long, row)) = &self.jobs[i] {
                let option = *option;
                let (t, turn, who, tok) = if *row {
                    let k = boxed(self, m.id).unwrap_or(0);
                    match &inside[k] {
                        Some((d, tok)) => {
                            // (it has the time there is until the next stroke)
                            let have = (every as f32 - home) * self.stroke.beat;
                            (((u - home) * self.stroke.beat * (*long / have).clamp(0.7, 1.4)).min(long - 0.05), (n * 32 + k as i64) as u64, d.clone(), *tok)
                        }
                        None => return self.idle(i, m, mind),
                    }
                } else {
                    let round = *long as f64 + 6.0;
                    let s = self.secs + i as f64 * 7.3;
                    let t = (s % round) as f32;
                    if t > *long { return self.idle(i, m, mind); }
                    (t, (s / round) as u64 * 256 + i as u64, body(7000 + i as u32, if job.has & 1 != 0 { What::Body } else { What::Trunk }, job.has), 0x4000 + i as Tok)
                };
                if m.make == "ladle" {
                    let load = Piece { tok, what: What::Load, is: Seen::Load { of: Bulk::Metal, kg: 6000.0, hot: true }, plate: Plate::default(), to: None };
                    doing = Some(Doing { option, job: *job, t, rate: 1.0, long: *long, done: 0, who: vec![Some(load)], things: vec![], hands: 0, turn });
                    return Station { doing, state: 0.9, ..self.idle(i, m, mind) };
                }
                if who.some { all.push((who.clone(), m.spot([0.0, 1.5, -0.8]))); }
                doing = Some(Doing { option, job: Job { tall: who.cm as f32 / 100.0, seed: job.seed + turn, ..*job }, t, rate: 1.0, long: *long, done: 0, who: vec![Some(self.piece(tok, &who))], things: vec![], hands: 0, turn });
            }""","""            if let Some(Does { job, option, long, takes, how }) = self.jobs[i] {
                let whole = |lot: u32| body(lot, if job.has & 1 != 0 { What::Body } else { What::Trunk }, job.has);
                let mut job = job;
                let (t, rate, turn, who, tok) = match how {
                    How::Row => {
                        let k = boxed(self, m.id).unwrap_or(0);
                        let Some((d, tok)) = &inside[k] else { return self.idle(i, m, mind) };
                        // (it has the time there is until the next stroke)
                        let have = (every as f32 - home) * self.stroke.beat;
                        (((u - home) * self.stroke.beat * (long / have).clamp(0.7, 1.4)).min(long - 0.05), 1.0, (n * 32 + k as i64) as u64, d.clone(), *tok)
                    }
                    How::Over => {
                        let round = long as f64 + 6.0;
                        let s = self.secs + i as f64 * 7.3;
                        let t = (s % round) as f32;
                        if t > long { return self.idle(i, m, mind); }
                        (t, 1.0, (s / round) as u64 * 256 + i as u64, whole(7000 + i as u32), 0x4000 + i as Tok)
                    }
                    How::Beats { every, on, same } => {
                        // (a beat of a score is as long as one of the house when nobody has touched the wheel: what falls on a beat there falls on one here)
                        let k = ((beat - on as f64) / every as f64).floor().max(0.0);
                        let into = beat - on as f64 - k * every as f64;
                        let t = (into * BEAT as f64) as f32;
                        if into < 0.0 || t > long { return self.idle(i, m, mind); }
                        job.beat = (k * every as f64) as u32 + on;
                        let who = 20_000 + i as u32 * 64 + if same { 0 } else { k as u32 % 64 };
                        (t, BEAT / self.stroke.beat, k as u64 * 256 + i as u64, whole(who), 0x1_0000 + who)
                    }
                };
                let nobody = takes & (takes::BODY | takes::TRUNK) == 0;
                let who = if nobody {
                    // (what runs, or has just stopped running; or there is nothing in it at all)
                    let load = Piece { tok, what: What::Load, is: Seen::Load { of: Bulk::Metal, kg: if m.make == "ladle" { 6000.0 } else { 90.0 }, hot: true }, plate: Plate::default(), to: None };
                    if takes & takes::LOAD != 0 { vec![Some(load)] } else { vec![] }
                } else {
                    if who.some { all.push((who.clone(), m.spot([0.0, 1.5, -0.8]))); }
                    (job.tall, job.seed) = (who.cm as f32 / 100.0, job.seed + turn);
                    vec![Some(self.piece(tok, &who))]
                };
                doing = Some(Doing { option, job, t, rate, long, done: 0, who, things: vec![], hands: 0, turn });
                if m.make == "ladle" || how == (How::Beats { every: 64, on: 0, same: true }) { return Station { doing, state: 0.9, ..self.idle(i, m, mind) }; }
            }"""),
("""use bloom_mill::score::{Fx, Score};
use bloom_mill::station::{self, Job, Mind, Spec};""","""use bloom_mill::score::{Fx, Score, BEAT};
use bloom_mill::station::{self, takes, Job, Mind, Spec};"""),
("""        use bloom_mill::station::takes;
""",""""""),
]
