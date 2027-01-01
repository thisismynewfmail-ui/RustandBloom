//! Why anyone does anything.
//!
//! Needs pull, moods colour, habits lean, the clock insists. A small network, shared by
//! a people and corrected every time a choice turns out better or worse than hoped,
//! bends the reckoning; each person's own habits bend it further.

use super::arms::Why;
use super::person::{Needs, Person, Role};
use crate::genome::Pheno;
use crate::mood::Mood;
use crate::rng::Rng;
use crate::time::Clock;
use serde::{Deserialize, Serialize};

macro_rules! goals {
    ($($id:ident $text:literal ($lo:literal $hi:literal) [$($n:ident $v:literal),*];)*) => {
        /// Things worth an hour of someone's life.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum Goal { $($id),* }
        impl Goal {
            pub const ALL: &'static [Goal] = &[$(Goal::$id),*];
            pub fn text(self) -> &'static str { [$($text),*][self as usize] }
            /// Shortest and longest it is kept up, hours.
            pub fn hours(self) -> (f32, f32) { [$(($lo, $hi)),*][self as usize] }
            /// What an hour of it does.
            pub fn gives(self) -> &'static [(&'static str, f32)] {
                const T: &[&[(&str, f32)]] = &[$(&[$((stringify!($n), $v)),*]),*];
                T[self as usize]
            }
        }
    };
}
goals! {
    Sleep "sleep" (1.0 9.5) [sleep 0.125, comfort 0.09];
    Eat "find something to eat" (0.3 0.8) [food 1.2, water 0.5, comfort 0.1, company 0.15];
    Drink "have a drink" (0.2 0.5) [water 2.4];
    Relieve "answer nature" (0.1 0.2) [relief 9.0];
    Wash "wash" (0.3 0.6) [wash 2.2, comfort 0.4];
    Work "get to work" (1.5 4.5) [purpose 0.09];
    Rest "sit down for a while" (0.4 1.5) [comfort 0.6, sleep 0.03];
    Chat "talk to someone" (0.3 1.2) [company 0.55, fun 0.15];
    Drinkup "go out for the evening" (1.0 3.5) [fun 0.30, company 0.32, water 0.3, food 0.12, purpose -0.02];
    Fun "enjoy themselves" (0.7 2.5) [fun 0.42, company 0.08];
    Read "read" (0.5 2.0) [fun 0.22, comfort 0.25, purpose 0.05];
    Worship "pray" (0.4 1.2) [purpose 0.22, comfort 0.15, company 0.1];
    Learn "go to school" (2.0 5.0) [purpose 0.08, company 0.10, fun 0.02];
    Play "play" (0.7 2.2) [fun 0.55, company 0.25];
    Court "see the one they are thinking of" (0.7 2.5) [company 0.45, fun 0.35, purpose 0.05];
    Visit "visit someone" (0.6 2.0) [company 0.40, fun 0.15, comfort 0.10];
    Shop "go to the shops" (0.4 1.0) [fun 0.10, purpose 0.06];
    Stroll "take the air" (0.4 1.5) [fun 0.22, comfort 0.05, purpose 0.02];
    Explore "see what is out there" (6.0 60.0) [purpose 0.06, fun 0.06];
    Build "build" (2.0 5.0) [purpose 0.12];
    Forage "bring something home from the land" (1.5 5.0) [purpose 0.08, fun 0.03];
    Beg "ask for help" (1.0 3.0) [food 0.08, water 0.05];
    Steal "take what they need" (0.3 0.8) [];
    Mourn "grieve" (0.5 1.5) [purpose 0.05, comfort 0.08];
    Heal "get seen to" (0.6 3.0) [comfort 0.15, safety 0.2];
    Guard "keep watch" (2.0 5.0) [purpose 0.10];
    Trade "carry goods to another town" (6.0 60.0) [purpose 0.08];
    Hide "stay out of sight" (0.4 2.5) [safety 0.3];
    // (what comes after here was added later. Add to the end: minds are saved by position)
    Solitude "get away from everybody" (0.5 2.2) [comfort 0.18, fun 0.10];
    Report "tell somebody what they saw" (0.1 0.25) [];
    Captive "wait for a chance" (0.6 1.6) [company 0.02];
    Arm "see about a weapon" (0.3 0.8) [purpose 0.10, safety 0.05];
    Revel "keep the feast" (1.0 3.2) [fun 0.38, company 0.35, food 0.20, water 0.20, purpose 0.05];
    Busk "play in the street" (0.8 2.4) [fun 0.12, purpose 0.12, company 0.10];
    // (only those who run on a cell: `made`)
    Charge "find a socket" (0.5 3.0) [comfort 0.2];
    // (`owners`)
    Refit "see about a part" (0.4 2.0) [purpose 0.05];
}
pub const NG: usize = Goal::ALL.len();

/// An intention that has been settled on, with a place and an end.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Errand {
    pub goal: Goal,
    pub lot: Option<(u16, u16)>,
    /// spot within the lot; `u16::MAX` anywhere there
    pub spot: u16,
    pub with: u32,
    /// set out, got there, finished
    pub set_out: f64,
    pub arrive: f64,
    pub until: f64,
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// what tipped it, loudest first
    pub why: String,
    /// the notice this answers, if any
    #[serde(default)]
    pub task: u32,
    /// at a run
    #[serde(default)]
    pub haste: bool,
}

/// What the moment looks like from inside one head.
#[derive(Clone, Copy, Debug, Default)]
pub struct Moment {
    pub hour: f32,
    pub weekday: usize,
    pub rain: f32,
    pub cold: f32,
    pub dark: bool,
    /// somebody dear, awake and within reach
    pub sweetheart: bool,
    pub friend: bool,
    /// siren, fighting, machines about
    pub alarm: f32,
    pub sites: bool,
    /// how badly hands are wanted at whatever is being built, and how much they are one to lend theirs
    pub call: f32,
    pub handy: f32,
    /// 0 a day like any other .. 1 the whole place is keeping a feast (`nights`)
    pub feast: f32,
    /// and how much of an evening it promises to be: tomorrow is a day off, friends are going
    pub eve: f32,
    /// it is market day
    pub market: bool,
    /// there is something to be seen to, on them or on somebody of theirs, or they would like to have one (`owners`): 0..1
    pub part: f32,
    /// somebody is standing about somewhere with a good arm on, and nobody in
    pub prey: f32,
}

const NI: usize = 42;
const NH: usize = 22;

/// Forty-two senses in, twenty-two hidden, one leaning per goal out.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Net {
    a: Vec<f32>,
    b: Vec<f32>,
    /// how many outcomes it has learned from, and how surprised it still is
    pub seen: u64,
    pub surprise: f32,
}
#[derive(Clone, Debug)]
pub struct Thought {
    pub x: [f32; NI],
    pub h: [f32; NH],
    pub y: [f32; NG],
}
impl Net {
    pub fn new(seed: u64) -> Net {
        let mut r = Rng::new(seed);
        let k = (1.0 / NI as f32).sqrt();
        Net { a: (0..NH * (NI + 1)).map(|_| r.normal(0.0, k)).collect(), b: (0..NG * (NH + 1)).map(|_| r.normal(0.0, 0.04)).collect(), seen: 0, surprise: 0.1 }
    }
    /// Make room for senses and goals added since this one was saved. What it had learned it
    /// keeps; to whatever is new it has no opinion yet. This holds only as long as both lists
    /// are added to at the end.
    pub fn fit(&mut self) {
        let was = self.a.len() / NH;
        if was != NI + 1 && was > 1 && self.a.len() % NH == 0 {
            let mut a = Vec::with_capacity(NH * (NI + 1));
            for row in self.a.chunks(was) {
                let (w, bias) = row.split_at(was - 1);
                a.extend((0..NI).map(|i| w.get(i).copied().unwrap_or(0.0)));
                a.push(bias[0]);
            }
            self.a = a;
        }
        self.b.resize(NG * (NH + 1), 0.0);
        if self.a.len() != NH * (NI + 1) {
            *self = Net::new(self.seen);
        }
    }
    pub fn think(&self, x: [f32; NI]) -> Thought {
        let mut h = [0.0; NH];
        for (j, h) in h.iter_mut().enumerate() {
            let row = &self.a[j * (NI + 1)..(j + 1) * (NI + 1)];
            *h = (row[NI] + row.iter().zip(&x).map(|(w, x)| w * x).sum::<f32>()).tanh();
        }
        let mut y = [0.0; NG];
        for (g, y) in y.iter_mut().enumerate() {
            let row = &self.b[g * (NH + 1)..(g + 1) * (NH + 1)];
            *y = (row[NH] + row.iter().zip(&h).map(|(w, h)| w * h).sum::<f32>()).tanh();
        }
        Thought { x, h, y }
    }
    /// It went this well, -1..1. Lean toward it, or away.
    pub fn learn(&mut self, t: &Thought, g: Goal, went: f32) {
        let g = g as usize;
        let err = (went.clamp(-1.0, 1.0) - t.y[g]).clamp(-1.0, 1.0);
        self.surprise += (err.abs() - self.surprise) * 0.002;
        self.seen += 1;
        let dy = err * (1.0 - t.y[g] * t.y[g]);
        const LR: f32 = 0.015;
        for j in 0..NH {
            let w = self.b[g * (NH + 1) + j];
            let dh = dy * w * (1.0 - t.h[j] * t.h[j]);
            self.b[g * (NH + 1) + j] += LR * dy * t.h[j];
            for i in 0..NI {
                self.a[j * (NI + 1) + i] += LR * dh * t.x[i];
            }
            self.a[j * (NI + 1) + NI] += LR * dh;
        }
        self.b[g * (NH + 1) + NH] += LR * dy;
    }
    /// Activity for the overlay: input to hidden and hidden to output weights.
    pub fn weights(&self) -> (&[f32], &[f32], usize, usize, usize) {
        (&self.a, &self.b, NI, NH, NG)
    }
}

/// What each of them means, for whoever is looking in.
pub const SENSES: [&str; NI] = [
    "hunger", "thirst", "tiredness", "bladder", "grime", "loneliness", "dullness", "discomfort", "danger", "aimlessness", "joy", "sadness", "anger", "fear", "grief", "boredom", "love", "shame",
    "morning", "noon", "on shift", "day off", "rain", "cold", "dark", "alarm", "outgoing", "careful", "curious", "fierce", "night owl", "restraint", "open", "money", "wounds", "drink", "young", "old", "married", "employed", "crowded", "shut in",
];

pub fn senses(p: &Person, ph: &Pheno, c: &Clock, m: &Moment) -> [f32; NI] {
    let a = std::f32::consts::TAU * m.hour / 24.0;
    let t = &ph.temper;
    let n = p.need.list();
    let f = &p.mood;
    let age = p.age(c);
    let b = |v: bool| v as u8 as f32;
    [
        1.0 - n[0], 1.0 - n[1], 1.0 - n[2], 1.0 - n[3], 1.0 - n[4], 1.0 - n[5], 1.0 - n[6], 1.0 - n[7], 1.0 - n[8], 1.0 - n[9],
        f.joy, f.sadness, f.anger, f.fear, f.grief, f.boredom, f.love, f.shame,
        a.sin(), a.cos(), b(on_shift(p, m)), b(day_off(p, m.weekday)), m.rain, m.cold, b(m.dark), m.alarm,
        t.extra, t.consc, t.novelty, t.aggro, t.chrono * 2.0 - 1.0, t.self_control, t.open,
        (p.coins + 1.0).ln() / 8.0, p.body.plight(), p.body.drunk, b(age < 18.0), b(age > 62.0), b(p.partner != 0), b(p.post.is_some()), p.crowded, p.plight.as_ref().map_or(0.0, |q| q.sure),
    ]
}

/// The hour someone would like to be in bed, and up.
pub fn bedtime(p: &Person, ph: &Pheno, age: f32) -> (f32, f32) {
    let (start, end) = p.shift();
    let natural = if age < 12.0 { 20.0 } else if age < 18.0 { 21.8 } else { 21.6 + 3.0 * ph.temper.chrono };
    // (nobody goes up to bed with customers in the shop)
    let bed = if p.role == Role::None { natural } else if end > 23.0 { end + 1.0 } else { natural.max(end + 0.6) };
    let long = if age < 12.0 { 10.0 } else if age > 60.0 { 7.0 } else { 8.0 };
    // early starts mean early nights
    let up = (bed + long).min(if p.role == Role::None { 34.0 } else { 24.0 + start - 1.0 });
    (up - long, up)
}
pub fn asleep_hours(hour: f32, (bed, up): (f32, f32)) -> bool {
    let h = if hour < up - 24.0 { hour + 24.0 } else { hour };
    h >= bed && h < up
}
pub fn on_shift(p: &Person, m: &Moment) -> bool {
    let tin = p.tireless();
    if tin && p.rota.is_none_or(|r| r.to - r.from > 23.0) {
        // by day and by night, and while the others are dancing
        return true;
    }
    // (or for as long as the place may be open, where people live: `hours::keep_hours`)
    let (a, b) = p.shift();
    // (the small hours belong to the evening before)
    let late = m.hour + 24.0 < b;
    let (h, day) = if late { (m.hour + 24.0, (m.weekday + 6) % 7) } else { (m.hour, m.weekday) };
    let noon = p.rota.is_some_and(|r| h >= r.noon.0 && h < r.noon.1);
    h >= a && h < b && !noon && !day_off(p, day) && (tin || !(m.feast > 0.5 && super::nights::spared(p.role)))
}
/// Most keep one day in seven; the watch, the inns and the sick do not.
pub fn day_off(p: &Person, weekday: usize) -> bool {
    if p.tireless() {
        return p.rota.is_some_and(|r| r.off < 7 && r.off as usize == weekday);
    }
    if let Some(r) = p.rota {
        // where a place never shuts, they take theirs in turn
        return weekday == if r.off < 7 { r.off as usize } else { (p.id % 7) as usize };
    }
    match p.role {
        Role::Guard | Role::Captain | Role::Soldier | Role::Medic | Role::Nurse | Role::Barkeep | Role::Cook | Role::Waiter | Role::Priest | Role::Monk | Role::Ruler | Role::Servant | Role::Herder | Role::Minstrel => {
            // they take theirs in turn
            weekday == (p.id % 7) as usize
        }
        _ => weekday == 6,
    }
}

/// How loudly a want speaks: a murmur when nearly content, a shout when desperate.
fn pang(x: f32) -> f32 {
    let d = 1.0 - x;
    d * d * 1.1 + if x < 0.25 { (0.25 - x) * 7.0 } else { 0.0 }
}

/// Weigh every goal. Returns them best first with the reason that mattered most.
pub fn weigh(p: &Person, ph: &Pheno, c: &Clock, m: &Moment, t: &Thought) -> Vec<(Goal, f32, &'static str)> {
    let n = &p.need;
    let f = &p.mood;
    let q = &ph.temper;
    let age = p.age(c);
    let minor = age < 18.0;
    let shift = on_shift(p, m);
    // (nobody looks at the clock on a night like this)
    let up_late = if minor { m.feast * 1.0 } else { m.feast * 3.0 + m.eve * (3.0 + 1.4 * q.extra.max(-0.8) + 0.8 * p.has_tag("night owl") as u8 as f32 + 0.8 * p.has_tag("life of the party") as u8 as f32) };
    let sleepy = { let (bed, up) = bedtime(p, ph, age); asleep_hours(m.hour, (bed + up_late, up + up_late * 0.5)) };
    let evening = { let h = if m.hour < 5.0 { m.hour + 24.0 } else { m.hour }; let e = m.eve.max(m.feast); (1.0 - ((h - 20.0 - 1.9 * e) / (3.2 + 2.6 * e)).powi(2)).max(0.0) };
    let meal = [7.3f32, 12.6, 18.8].iter().map(|h| (1.0 - ((m.hour - h) / 1.1).powi(2)).max(0.0)).fold(0.0, f32::max);
    let foul = m.rain * 0.7 + (m.cold - 0.6).max(0.0);
    // (an empty purse is no hardship to somebody who has nothing to buy)
    let cell = p.droid.as_deref();
    let poor = if cell.is_some() { 0.0 } else { (1.0 - p.coins / 14.0).clamp(0.0, 1.0) };
    // and what it is there for pulls at whoever has a governor, the more the longer they have been away from it
    let bound = cell.map_or(0.0, |d| d.pull(q.consc, q.agree));
    // (and it holds whoever has a place to be: one does not get up from the desk because one is lonely)
    let tether = cell.filter(|_| p.post.is_some()).map_or(0.0, |d| d.tether(q.consc, q.agree));
    // what it does to them to go about in a body that is not all theirs, or not all there
    let bent = cell.map_or(Default::default(), |d| super::works::Bent::of(d, q));
    let ill = p.body.plight();
    // what is left of their patience with other people, and what is over the brim
    let (full, over) = (p.crowded, (p.crowded - 0.5).max(0.0) * 2.0);
    let some = |x: f32| x * (1.0 - 0.85 * full) - over * 0.55;
    let mut out: Vec<(Goal, f32, &'static str)> = Vec::with_capacity(NG);
    for g in Goal::ALL.iter().copied() {
        let (u, why): (f32, &'static str) = match g {
            Goal::Refit if m.part <= 0.0 || minor => continue,
            // (whoever is sent, goes; and nobody gets up earlier than somebody who has been saving for it since the spring. What has been decided once and for all one takes the morning off for)
            Goal::Refit => (if cell.is_some() { 1.05 + 1.5 * m.part } else { 0.12 + 0.80 * m.part + if m.part > 0.97 { 0.45 } else if shift { -0.5 } else { 0.0 } - if (8.5..18.0).contains(&m.hour) { 0.0 } else { 0.9 } - ill }, "there is something to be seen to"),
            // (what it is for comes before what it runs on, as long as there is anything at all to run on)
            Goal::Charge => match cell { Some(d) => (pang(d.charge) * 1.7 - 0.2 - if d.charge > super::made::LOW { 0.22 * d.compelled(q.consc, q.agree) } else { 0.0 }, if d.charge < super::made::LOW { "the lamps are going yellow" } else { "the cell is running down" }), None => continue },
            // what one has to have a body for, or a purse
            Goal::Sleep | Goal::Eat | Goal::Drink | Goal::Relieve | Goal::Wash | Goal::Drinkup | Goal::Court | Goal::Heal | Goal::Shop | Goal::Beg | Goal::Steal | Goal::Arm if cell.is_some() => continue,
            Goal::Forage if cell.is_some() && p.role != Role::Hunter => continue,
            Goal::Sleep => (pang(n.sleep) * 0.9 + if sleepy { 1.15 } else { -0.55 } + f.sadness * 0.1, if n.sleep < 0.3 { "worn out" } else { "it is late" }),
            Goal::Eat => (pang(n.food) * 1.5 + meal * 0.45 * (1.15 - n.food), if n.food < 0.35 { "hungry" } else { "it is mealtime" }),
            Goal::Drink => (pang(n.water) * 1.5, "thirsty"),
            Goal::Relieve => (pang(n.relief) * 1.8, "it cannot wait"),
            Goal::Wash => (pang(n.wash) * 0.9 + if m.hour > 5.5 && m.hour < 9.0 { 0.12 } else { 0.0 }, "feels grimy"),
            Goal::Work if minor || matches!(p.role, Role::None | Role::Beggar | Role::Stock | Role::Wanderer | Role::Explorer | Role::Builder | Role::Trader | Role::Hunter | Role::Guard | Role::Soldier) => continue,
            Goal::Work => (if shift { 0.95 + 0.16 * q.consc + pang(n.purpose) * 0.3 + poor * 0.25 - ill * 1.4 - f.grief * 0.5 } else { -0.4 + 0.1 * q.consc + poor * 0.1 } + bound, "there is work to do"),
            Goal::Guard if p.role.law() => (if shift { 1.05 + 0.12 * q.consc - ill * 1.2 } else { -0.3 } + m.alarm * 0.8 + bound, "on duty"),
            Goal::Build if p.role == Role::Builder => (if shift && m.sites { 1.05 - foul * 0.35 + 0.1 * q.consc } else { -0.4 }, "a half-built wall is waiting"),
            // nobody else has to. But some people cannot walk past a wall going up with their hands in their pockets
            Goal::Build if !minor && m.sites && m.handy > 0.3 && !(shift && p.post.is_some()) => (
                0.12 + 0.75 * m.handy * m.call + pang(n.purpose) * 0.35 + 0.10 * q.agree + 0.06 * q.consc + if m.friend { 0.06 } else { 0.0 } - ill * 1.2 - foul * 0.4 - m.dark as u8 as f32 * 0.9 - over * 0.3,
                "they could do with another pair of hands",
            ),
            Goal::Forage if p.role == Role::Hunter => (if shift { 0.95 - foul * 0.3 } else { -0.2 }, "the larder"),
            Goal::Forage if !minor => (0.05 + 0.12 * q.novelty + poor * 0.3 - foul * 0.5 - m.dark as u8 as f32 * 0.8, "it costs nothing"),
            Goal::Trade if p.role == Role::Trader => (0.72 + 0.15 * q.novelty - ill - m.dark as u8 as f32 * 0.6, "prices are better elsewhere"),
            Goal::Explore if p.role == Role::Explorer => (0.70 + 0.22 * q.novelty - ill * 1.5 - foul * 0.6 - m.dark as u8 as f32 * 0.9, "the edge of the map"),
            Goal::Guard | Goal::Build | Goal::Forage | Goal::Trade | Goal::Explore => continue,
            Goal::Rest => (pang(n.comfort) * 0.7 + (0.4 - p.body.wind).max(0.0) + ill * 0.6 + if age > 62.0 { 0.12 } else { 0.0 }, if cell.is_some() { "there is sand in the joints" } else { "tired feet" }),
            Goal::Chat => (some(pang(n.company) * 0.75 + 0.10 * q.extra + if m.friend { 0.12 } else { 0.0 } + f.surprise * 0.3 + f.fear * 0.15), if n.company < 0.2 { "has not spoken to a soul all day" } else { "wants to talk" }),
            Goal::Drinkup if minor => continue,
            Goal::Drinkup => (some(evening * (0.40 + 0.16 * q.extra + 0.52 * m.eve + 0.15 * m.feast + pang(n.fun) * 0.5 + pang(n.company) * 0.3 + f.sadness * 0.15)) - poor * 0.5 - foul * 0.12 - if shift { 0.6 } else { 0.0 }, if m.eve > 0.4 { "there is nothing to get up for" } else { "the lamps are lit at the tavern" }),
            Goal::Fun => (pang(n.fun) * 0.75 + f.boredom * 0.35 + evening * (0.12 + 0.14 * m.eve) - poor * 0.15 - if shift { 0.45 } else { 0.0 }, "bored"),
            Goal::Revel if m.feast < 0.5 || (4.0..11.0).contains(&m.hour) => continue,
            Goal::Revel => (some(0.34 + evening * 0.62 + 0.10 * q.extra + pang(n.fun) * 0.35 + pang(n.company) * 0.25) + f.grief * 0.2 - foul * 0.4 - ill * 1.4 - if shift { 0.7 } else { 0.0 }, "it comes round once a year"),
            Goal::Busk if minor || !super::nights::musical(p) => continue,
            Goal::Busk => (0.22 + evening * 0.45 + poor * 0.30 + 0.10 * q.extra + 0.15 * m.feast - foul * 0.9 - over * 0.3 - if shift { 0.9 } else { 0.0 }, "somebody will stop and listen"),
            Goal::Read if age < 7.0 => continue,
            Goal::Read => (pang(n.fun) * 0.4 + 0.12 * q.open + foul * 0.25 + if p.has_tag("bookish") { 0.25 } else { 0.0 } - if shift { 0.4 } else { 0.0 }, "a good book"),
            Goal::Worship => (pang(n.purpose) * 0.35 + f.grief * 0.35 + f.fear * 0.15 + if p.has_tag("devout") { 0.30 } else { 0.0 } + if m.weekday == 6 && m.hour > 8.0 && m.hour < 12.0 { 0.35 } else { 0.0 } - if shift { 0.4 } else { 0.0 }, "something to believe in"),
            Goal::Learn if !(5.0..18.0).contains(&age) => continue,
            Goal::Learn => (if shift { 1.1 + 0.1 * q.consc } else { -0.6 }, "school"),
            Goal::Play if !minor => continue,
            Goal::Play => (pang(n.fun) * 0.95 + 0.30 - foul * 0.4 - if shift { 0.5 } else { 0.0 } - m.dark as u8 as f32 * 0.4, "it is more fun than anything"),
            Goal::Court if minor || !m.sweetheart => continue,
            Goal::Court => (0.18 + f.love * 0.5 + 0.12 * q.passion + pang(n.company) * 0.4 + evening * 0.2 - if shift { 0.7 } else { 0.0 }, "cannot stop thinking of them"),
            Goal::Visit => (some(pang(n.company) * 0.5 + 0.08 * q.bond) + if m.friend { 0.10 } else { -0.2 } - if shift { 0.6 } else { 0.0 } - foul * 0.15, "has not seen them in a while"),
            Goal::Shop if minor => continue,
            Goal::Shop => (0.10 + if m.market && m.hour < 15.0 { 0.28 } else { 0.0 } + (0.5 - larder(p)).max(0.0) * 0.8 + shabby(p) * 0.35 - poor * 0.4 - if shift { 0.5 } else { 0.0 } - if (8.5..19.0).contains(&m.hour) { 0.0 } else { 0.6 }, "the cupboard is bare"),
            Goal::Stroll => (pang(n.fun) * 0.35 + 0.08 + 0.10 * q.novelty + f.boredom * 0.2 + over * 0.25 - foul * 0.6 - if shift { 0.5 } else { 0.0 } - m.dark as u8 as f32 * (0.25 - 0.2 * m.eve), "a turn about the town"),
            Goal::Beg if minor || p.coins > 6.0 => continue,
            Goal::Beg => (poor * 0.4 + pang(n.food) * 0.4 + if p.role == Role::Beggar { 0.35 } else { -0.35 } - f.shame * 0.3 - 0.1 * q.consc, "nothing left to sell"),
            Goal::Steal if minor => continue,
            Goal::Steal => (0.30 + poor * 0.55 + pang(n.food) * 0.5 - 0.30 * (q.self_control + 0.8) - 0.22 * (q.empathy + 0.5) - 0.35 * f.shame - if shift { 0.3 } else { 0.0 } + if p.has_tag("sly") || p.has_tag("greedy") { 0.25 } else { 0.0 } + m.dark as u8 as f32 * 0.12 + m.prey * if m.dark { 1.1 } else { -0.2 }, "nobody would notice"),
            Goal::Mourn if f.grief < 0.15 => continue,
            Goal::Mourn => (f.grief * 0.9 - if shift { 0.2 } else { 0.0 }, "someone is missing"),
            Goal::Heal if ill < 0.12 => continue,
            Goal::Heal => (ill * 2.4, "hurt"),
            Goal::Hide if m.alarm < 0.1 && n.safety > 0.5 => continue,
            Goal::Solitude if full < 0.45 => continue,
            // even at work there comes a point where one has to stand outside for a minute
            Goal::Solitude => (over * 1.35 + (full - 0.45) * 0.5 + f.anger * 0.2 - pang(n.company) * 0.5 - foul * 0.2 - if shift { 0.65 } else { 0.0 }, if full > 0.85 { "cannot bear another minute of anybody" } else { "has had enough of people for now" }),
            Goal::Captive => continue,
            // (what they lack they have found out overnight: `armoury`. Nobody turns out their pockets at every corner)
            Goal::Arm if minor => continue,
            Goal::Arm => {
                let (why, want) = match (&p.lore.lack, &p.lore.wish) {
                    (Some(k), _) if k.want > 0.05 => (k.why, k.want),
                    (None, Some(w)) if p.coins > 14.0 => (Why::Fancy, w.want * 0.75),
                    _ => continue,
                };
                (0.14 + 0.60 * want - if why == Why::Rid { 0.0 } else { poor * 0.3 } - if shift { 0.5 } else { 0.0 } - if (8.0..18.2).contains(&m.hour) { 0.0 } else { 0.9 } - ill, why.text())
            }
            Goal::Report if p.word.is_none() => continue,
            Goal::Report => (p.word.as_ref().map_or(0.0, |w| 1.7 + (super::law::price(&w.m) / 40.0).min(1.0) * 1.2 + w.ring as u8 as f32 * 2.0 - ((c.t - w.m.when) / crate::time::HOUR) as f32 * 0.05), if p.word.as_ref().is_some_and(|w| w.ring) { "everybody has to be told" } else { "somebody has to be told" }),
            Goal::Hide => ((1.0 - n.safety) * 0.9 + m.alarm * (1.2 - if p.role.armed() { 1.0 } else if p.goes_armed() { 0.4 } else { 0.0 }) + 0.2 * q.neuro, "it is not safe out there"),
        };
        let habit = p.habit.get(g as usize).copied().unwrap_or(0.0);
        out.push((g, u + bent.on(g) + t.y[g as usize] * 0.30 + habit * 0.35 - if super::duty::leaves_for(g) { tether } else { 0.0 }, why));
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out
}

/// 0 nothing in the pockets .. 1 provided for.
fn larder(p: &Person) -> f32 {
    let food: f32 = p.bag.iter().filter_map(|s| if let super::item::What::Food { food, .. } = s.def().kind { Some(food * s.n as f32) } else { None }).sum();
    (food / 1.2).min(1.0)
}
/// 0 well turned out .. 1 in rags.
fn shabby(p: &Person) -> f32 {
    let n = p.wear.items.len().max(1) as f32;
    (p.wear.items.iter().map(|g| (g.quality as f32 - 2.0).max(0.0)).sum::<f32>() / n / 3.0).min(1.0)
}

/// How well life is going, all told.
pub fn wellbeing(n: &Needs, m: &Mood) -> f32 {
    let l = n.list();
    let low = l.iter().copied().fold(1.0, f32::min);
    l.iter().sum::<f32>() / l.len() as f32 * 0.6 + low * 0.25 + m.valence() * 0.25
}

/// Live through `hours` of doing something.
pub fn spend(p: &mut Person, ph: &Pheno, g: Goal, hours: f32) {
    if p.droid.as_ref().is_some_and(|d| !d.on) {
        // (nobody is in, and it is all one to them what time it is)
        return;
    }
    let q = &ph.temper;
    let asleep = g == Goal::Sleep;
    let mut k = [1.0; 10];
    if asleep {
        // the body idles
        k = [0.45, 0.4, 0.0, 0.35, 0.4, 0.0, 0.0, 0.0, 1.0, 0.0];
    } else {
        k[0] = ph.med.metab.clamp(0.6, 1.5);
        // being alone tells on some sooner than on others (see `presence`)
        k[5] = super::presence::Social::of(p, ph, 30.0).pine;
        // too many people is dull, and so is nobody at all
        k[6] = (1.0 + 0.25 * q.novelty).clamp(0.5, 1.6) * (1.0 + 0.9 * (p.crowded - 0.4).max(0.0) + 1.2 * (0.35 - p.need.company).max(0.0));
        k[9] = (1.0 + 0.25 * q.consc).clamp(0.5, 1.6);
        if matches!(g, Goal::Work | Goal::Build | Goal::Guard | Goal::Forage) {
            k[2] = 1.25;
            k[4] = 1.6;
            k[7] = 1.3;
        }
        if p.made() {
            // (it has the nights to get through as well as the days, and no feet to be tired on)
            (k[5], k[6], k[7]) = (k[5] * 0.6, k[6] * 0.6, k[7] * 0.35);
        }
    }
    let was = p.need;
    p.need.drain(hours, &k);
    for (n, v) in g.gives() {
        p.need.add(n, v * hours);
    }
    p.need = held(p.fate, was, p.need);
    if p.fast.is_some_and(|b| b.stills()) { p.need = stilled(was, p.need) }
    p.run_on(g, hours);
    let l = p.need.list();
    // feelings settle toward what life is like
    let tired = 1.0 - l[2];
    let mut to = Mood::default();
    let good = l.iter().sum::<f32>() / 10.0;
    to.joy = ((good - 0.62) * 1.6 - 0.15 * q.neuro).clamp(0.0, 0.7);
    to.sadness = ((0.42 - l[5]) * 0.8 + (0.35 - l[9]) * 0.5 + 0.08 * q.neuro).clamp(0.0, 0.7);
    to.anger = ((0.3 - l[0]) * 0.8 + tired * 0.15 * (1.0 + q.aggro)).clamp(0.0, 0.5);
    to.fear = ((0.6 - l[8]) * 1.1 + 0.05 * q.neuro).clamp(0.0, 0.9);
    to.boredom = ((0.4 - l[6]) * 1.2 + (p.crowded - 0.6).max(0.0) * 0.9 + (0.2 - l[5]).max(0.0) * 1.2).clamp(0.0, 0.8);
    to.anger = (to.anger + (p.crowded - 0.75).max(0.0) * 0.8 * (1.0 + 0.5 * q.aggro).max(0.2)).min(0.6);
    to.shame = (p.bare() - 0.3).max(0.0) * 0.8;
    to.pain = p.body.pain.min(1.0) * 0.8;
    to.love = p.mood.love;
    to.pride = p.mood.pride;
    to.grief = p.mood.grief;
    let keep = |x: f32, days: f32| x * (-hours / (24.0 * days)).exp();
    p.mood.toward(&to, 1.0 - (-hours * 0.8).exp());
    p.mood.love = keep(p.mood.love, 2.5);
    p.mood.pride = keep(p.mood.pride, 0.8);
    p.mood.grief = keep(p.mood.grief, 9.0);
    p.mood.surprise = keep(p.mood.surprise, 0.02);
    p.mood.disgust = keep(p.mood.disgust, 0.05);
}

/// An empty belly eats the rest of somebody, and thirst is quicker. It is a long business,
/// and only those who cannot get out to do anything about it come to the end of it.
pub fn famine(p: &mut Person, hours: f32) {
    if p.made() || p.fate.sated || p.fate.paused || p.plight.as_ref().is_none_or(|q| q.sure < 0.4) {
        return;
    }
    if p.need.water <= 0.0 {
        p.body.blood = (p.body.blood - 0.014 * hours).max(0.0);
    }
    if p.need.food <= 0.0 {
        p.body.blood = (p.body.blood - 0.004 * hours).max(0.0);
        p.muscle = (p.muscle - 0.004 * hours).max(0.02);
        p.fat = (p.fat - 0.006 * hours).max(0.01);
    }
}

/// Needs as the gardener's switches leave them. Nobody it is done to can tell.
/// Nor of whoever is where nothing in one runs down (`fast::By::stills`): the body stands still, and the rest of them does not.
pub fn stilled(was: Needs, now: Needs) -> Needs {
    Needs { food: was.food, water: was.water, sleep: was.sleep, relief: was.relief, wash: was.wash, comfort: was.comfort, ..now }
}
pub fn held(f: super::person::Fate, was: Needs, now: Needs) -> Needs {
    if f.paused {
        return was;
    }
    if f.sated { Needs { food: 1.0, water: 1.0, ..now } } else { now }
}

/// Compare how it went with how it was expected to go, and be changed by it.
pub fn reflect(p: &mut Person, ph: &Pheno, net: &mut Net, t: &Thought, g: Goal, before: f32) {
    let after = wellbeing(&p.need, &p.mood);
    let went = ((after - before) * 3.0).clamp(-1.0, 1.0);
    // (what suits an android is no lesson for the people it lives among)
    if !p.made() {
        net.learn(t, g, went);
    }
    if p.habit.len() != NG {
        p.habit.resize(NG, 0.0);
    }
    let k = 0.05 * (1.0 + 0.4 * ph.temper.learn).clamp(0.3, 2.0);
    let h = &mut p.habit[g as usize];
    *h = (*h + (went - *h) * k).clamp(-1.0, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::style::HEARTH;
    use crate::life::folk;

    /// Let one person live a fortnight with every place always open and see that the
    /// days look like days.
    #[test]
    fn a_fortnight_in_one_life() {
        let mut clock = Clock::new(612, 4);
        let mut r = Rng::new(4);
        let mut net = Net::new(9);
        let year = clock.year_days() as f64 * crate::time::DAY;
        let mut who: Vec<Person> = (0..24)
            .map(|i| {
                let mut p = folk::newborn(folk::founder(HEARTH, i % 2 == 0, 5, &mut r), HEARTH, "Test", clock.t - r.range(20.0, 58.0) as f64 * year, 0, &mut r);
                p.id = i + 2;
                p.role = [Role::Smith, Role::Farmer, Role::Barkeep, Role::Teacher][i as usize % 4];
                p.post = Some(super::super::person::Post { town: 0, lot: 0, spot: 0 });
                p.coins = 60.0;
                p
            })
            .collect();
        let mut hours = [[0.0f32; NG]; 4];
        let mut night = [0.0f32; 2];
        let start = clock.t;
        let mut free = vec![start; who.len()];
        while clock.t < start + 14.0 * 1440.0 {
            for (i, p) in who.iter_mut().enumerate() {
                if free[i] > clock.t {
                    continue;
                }
                let ph = p.pheno();
                let m = Moment { hour: clock.hour(), weekday: clock.weekday(), dark: clock.is_night(), friend: true, ..Default::default() };
                let t = net.think(senses(p, &ph, &clock, &m));
                let w = weigh(p, &ph, &clock, &m, &t);
                let g = w[0].0;
                let (lo, hi) = g.hours();
                let mut h = r.range(lo, hi);
                if g == Goal::Sleep {
                    let (_, up) = bedtime(p, &ph, 30.0);
                    h = ((up - m.hour) % 24.0).clamp(1.0, 9.5);
                }
                let before = wellbeing(&p.need, &p.mood);
                spend(p, &ph, g, h);
                reflect(p, &ph, &mut net, &t, g, before);
                hours[i % 4][g as usize] += h / 6.0 / 14.0;
                if g == Goal::Sleep {
                    night[(m.hour > 19.0 || m.hour < 7.0) as usize] += h;
                }
                free[i] = clock.t + h as f64 * 60.0;
            }
            clock.t += 6.0;
        }
        for (k, h) in hours.iter().enumerate() {
            let mut v: Vec<(f32, Goal)> = h.iter().zip(Goal::ALL).map(|(h, g)| (*h, *g)).collect();
            v.sort_by(|a, b| b.0.total_cmp(&a.0));
            eprintln!("{:12} {}", ["smith", "farmer", "barkeep", "teacher"][k], v.iter().take(9).map(|(h, g)| format!("{g:?} {h:.1}h")).collect::<Vec<_>>().join(", "));
            let of = |g: Goal| h[g as usize];
            assert!((5.5..10.0).contains(&of(Goal::Sleep)), "sleep {}", of(Goal::Sleep));
            assert!(of(Goal::Work) > 4.0 && of(Goal::Work) < 11.0, "work {}", of(Goal::Work));
            assert!(of(Goal::Eat) > 0.3);
        }
        let low: f32 = who.iter().map(|p| p.need.list().iter().copied().fold(1.0, f32::min)).sum::<f32>() / who.len() as f32;
        eprintln!("lowest need on average {low:.2}; net saw {} outcomes, surprise {:.3}; {:.0}% of sleep is at night", net.seen, net.surprise, night[1] / (night[0] + night[1]) * 100.0);
        assert!(low > 0.12 && night[1] > night[0] * 2.0);
    }

    /// A mind saved before there were as many senses or goals goes on where it left off.
    #[test]
    fn older_minds_still_fit() {
        let mut n = Net::new(3);
        let mut x = [0.0; NI];
        (x[0], x[7]) = (0.6, 0.3);
        let (ni, ng) = (NI - 2, NG - 2);
        let was = n.think(x);
        // as it would have been written with two fewer of each
        n.a = n.a.chunks(NI + 1).flat_map(|r| r[..ni].iter().copied().chain([r[NI]]).collect::<Vec<_>>()).collect();
        n.b.truncate(ng * (NH + 1));
        n.fit();
        let now = n.think(x);
        assert!((0..ng).all(|g| (was.y[g] - now.y[g]).abs() < 1e-6) && now.y[ng..].iter().all(|v| *v == 0.0));
    }

    /// Paused, nothing they need moves, but the day still leaves its mark on how they feel.
    #[test]
    fn a_paused_need_is_not_a_paused_heart() {
        let clock = Clock::new(612, 4);
        let mut r = Rng::new(4);
        let mut p = folk::newborn(folk::founder(HEARTH, true, 5, &mut r), HEARTH, "Test", clock.t - 30.0 * clock.year_days() as f64 * crate::time::DAY, 0, &mut r);
        let ph = p.pheno();
        p.need = Needs { food: 0.2, water: 0.3, fun: 0.1, ..Default::default() };
        p.mood.pride = 0.8;
        p.fate.paused = true;
        let was = p.need;
        let mut free = p.clone();
        free.fate.paused = false;
        spend(&mut p, &ph, Goal::Work, 3.0);
        spend(&mut free, &ph, Goal::Work, 3.0);
        assert_eq!(p.need, was);
        assert!(p.mood.boredom > 0.1 && (p.mood.pride - free.mood.pride).abs() < 1e-6, "{:?}", p.mood);
        p.fate = super::super::person::Fate { sated: true, ..Default::default() };
        spend(&mut p, &ph, Goal::Work, 3.0);
        assert!(p.need.food == 1.0 && p.need.water == 1.0 && p.need.sleep < was.sleep);
    }

    #[test]
    fn the_net_can_learn() {
        let mut n = Net::new(1);
        let mut r = Rng::new(2);
        // reading is good in the rain and bad in the sun
        let mut x = [0.0; NI];
        for _ in 0..6000 {
            x[22] = if r.chance(0.5) { 1.0 } else { 0.0 };
            x[3] = r.f32();
            let t = n.think(x);
            n.learn(&t, Goal::Read, if x[22] > 0.5 { 0.7 } else { -0.5 });
        }
        x[22] = 1.0;
        let wet = n.think(x).y[Goal::Read as usize];
        x[22] = 0.0;
        let dry = n.think(x).y[Goal::Read as usize];
        assert!(wet > 0.4 && dry < -0.2, "{wet} {dry}");
    }
}
