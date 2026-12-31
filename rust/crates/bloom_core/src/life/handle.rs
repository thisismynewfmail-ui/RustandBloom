//! What things are for. Everything that stands, lies or hangs about does something for whoever
//! puts a hand to it.
//!
//! `serves` says which needs a go at a thing answers, for the player (here) and for everybody
//! else (`pastime.rs`). The rest is what else comes of it, a verb at a time, with its sound and
//! with what there is to see; what one reads off it, or notices in it, is in `closely.rs`.
//! Whatever is going (a tap, a drawer, a wheel) looks it, and stops by itself: `Stage::going`.

use super::tidings::Tone;
use super::hands::*;
use super::item::{self, *};
use super::med::Part;
use super::person::{Id, *};
use super::space;
use super::stage::*;
use crate::anim::clip::Act;
use crate::body::wardrobe::{self, Garment, Slot};
use crate::time::{DAY, HOUR};
use crate::world::block::*;
use crate::world::chunk::Reader;
use crate::world::props::{self, p, Prop, Use, AWAY, CLEAN, GOING};
use glam::Vec3;

/// Which needs a go at it answers, and how far. For the player and for anybody else.
pub fn serves(u: Use) -> [(&'static str, f32); 3] {
    const NO: (&str, f32) = ("", 0.0);
    match u {
        Use::Sit(v) => [("comfort", 0.22 * v), ("sleep", 0.01), NO],
        Use::Sleep(v) => [("sleep", 0.12 * v), ("comfort", 0.20 * v), NO],
        Use::Eat(v) => [("food", v), ("fun", 0.03), NO],
        Use::Drink(w, wake, a) => [("water", w), ("sleep", wake.max(0.0) * 0.2), ("fun", 0.03 + a * 0.1)],
        Use::Read(v) => [("fun", 0.16 * v), ("purpose", 0.05 * v), NO],
        Use::Play(v) => [("fun", 0.24 * v), ("comfort", 0.02), NO],
        Use::Music(v) => [("fun", 0.20 * v), ("company", 0.03), ("comfort", 0.05 * v)],
        Use::Admire(v) => [("fun", 0.05 + 0.05 * v), ("comfort", 0.07 * v), NO],
        Use::Wash(v) => [("wash", 0.35 + 0.65 * v), ("comfort", 0.12 * v), NO],
        Use::Relieve => [("relief", 1.0), ("comfort", 0.03), NO],
        Use::Cook(v) => [("purpose", 0.06 + 0.06 * v), ("food", 0.05), NO],
        Use::Store(_) => [("purpose", 0.05), ("comfort", 0.02), NO],
        Use::Light => [("comfort", 0.06), ("safety", 0.03), NO],
        Use::Warm(v) => [("comfort", 0.24 * v), ("sleep", 0.01), NO],
        Use::Tool => [("purpose", 0.08), ("fun", 0.03), NO],
        Use::Table => [("comfort", 0.05), ("purpose", 0.03), NO],
        Use::Phone => [("company", 0.16), NO, NO],
        Use::Vend => [("fun", 0.05), ("water", 0.12), ("food", 0.08)],
        Use::Groom(v) => [("wash", 0.10 + 0.10 * v), ("comfort", 0.06 * v), NO],
        Use::Write => [("purpose", 0.11), ("fun", 0.03), NO],
        Use::Hide => [("safety", 0.08), ("fun", 0.03), NO],
        // one looks, and is sorry; and looks
        Use::Dread(v) => [("fun", 0.04), ("safety", -0.10 * v), ("comfort", -0.06 * v)],
        Use::Dish => [("purpose", 0.04), ("wash", 0.02), NO],
        Use::Dress => [("fun", 0.07), ("comfort", 0.06), NO],
        Use::Bin => [("purpose", 0.04), NO, NO],
        Use::Post => [("company", 0.09), ("purpose", 0.03), NO],
        Use::Rock => [("comfort", 0.07), ("company", 0.05), NO],
        Use::Kick => [("fun", 0.07), NO, NO],
        Use::Latch => [("purpose", 0.03), ("safety", 0.02), NO],
        Use::Spout => [("wash", 0.20), ("water", 0.20), ("fun", 0.08)],
        Use::Pail => [("purpose", 0.05), ("water", 0.06), NO],
        Use::Brew => [("water", 0.20), ("comfort", 0.09), NO],
        Use::Bench(_) => [("purpose", 0.12), ("fun", 0.02), NO],
        Use::Chore(_) => [("purpose", 0.13), NO, NO],
        Use::Train(_) => [("purpose", 0.08), ("fun", 0.08), ("wash", -0.04)],
        Use::Study(v) => [("purpose", 0.12 * v), ("fun", 0.10 * v), NO],
        Use::Tell(_) => [("purpose", 0.03), ("safety", 0.02), NO],
        Use::Weigh => [("purpose", 0.05), NO, NO],
        Use::Paint => [("fun", 0.13), ("purpose", 0.12), NO],
        Use::Launder => [("purpose", 0.07), ("wash", 0.10), NO],
        Use::Sprinkle => [("purpose", 0.08), ("fun", 0.04), NO],
        Use::Pray(v) => [("purpose", 0.12 * v), ("comfort", 0.08 * v), ("company", 0.05)],
        Use::Smoke(v) => [("comfort", 0.14 * v), ("fun", 0.06 * v), NO],
        Use::Scent(v) => [("comfort", 0.09 * v), ("wash", 0.04), NO],
        Use::Cool(v) => [("comfort", 0.14 * v), NO, NO],
        Use::Breathe => [("safety", 0.07), ("comfort", 0.03), NO],
        Use::Company(v) => [("company", 0.20 * v), ("fun", 0.06 * v), NO],
        Use::Ring => [("company", 0.05), ("fun", 0.03), NO],
        Use::Tend => [("safety", 0.05), ("comfort", 0.05), NO],
    }
}

/// What one gets better at by it.
pub fn teaches(u: Use) -> Option<Skill> {
    Some(match u {
        Use::Read(_) | Use::Study(_) | Use::Tell(_) | Use::Weigh => Skill::Science,
        Use::Music(_) | Use::Paint => Skill::Art,
        Use::Cook(_) | Use::Brew => Skill::Cook,
        Use::Tool | Use::Bench(_) => Skill::Craft,
        Use::Chore(s) | Use::Train(s) => s,
        Use::Sprinkle => Skill::Farm,
        Use::Tend => Skill::Medicine,
        Use::Company(_) => Skill::Animals,
        _ => return None,
    })
}

/// What the body does with it, and for how many seconds.
pub fn gesture(k: u16) -> (Act, f32) {
    if let Some(g) = super::fitter::gesture(k) {
        return g;
    }
    match k {
        p::FIDDLE => return (Act::Saw, 14.0),
        p::DRUM => return (Act::Pound, 10.0),
        p::PIANO | p::HARPSICHORD | p::POSITIVE_ORGAN | p::SYNTH | p::CALLIOPE => return (Act::Type, 16.0),
        p::GUITAR | p::OUD | p::KOTO | p::HARP => return (Act::Strum, 16.0),
        p::FLUTE_BAMBOO | p::MOUTH_ORGAN => return (Act::BiteNails, 12.0),
        p::SQUEEZEBOX => return (Act::Milk, 14.0),
        p::BROOM => return (Act::Sweep, 9.0),
        p::MENDING | p::NET => return (Act::Sew, 14.0),
        p::SCUTTLE => return (Act::Gather, 4.0),
        p::BUTTER_CHURN => return (Act::Pound, 12.0),
        p::PUNCHBAG => return (Act::Punch, 9.0),
        p::TARGET => return (Act::DrawBow, 8.0),
        p::WEIGHTS => return (Act::Heave, 9.0),
        p::YOGA_MAT => return (Act::Stretch, 10.0),
        p::TREADMILL => return (Act::Bounce, 12.0),
        p::POOL_TABLE | p::SHIPS_WHEEL => return (Act::Push, 9.0),
        // (nobody sits in it; it is pushed all the same)
        p::SWING => return (Act::Push, 8.0),
        p::SLIDE | p::ROCKING_HORSE => return (Act::Cheer, 8.0),
        p::TV | p::SCREEN_WALL => return (Act::None, 24.0),
        _ => {}
    }
    match props::DEFS[k as usize].what {
        Use::Sit(_) | Use::Sleep(_) => (Act::None, 26.0),
        Use::Eat(_) => (Act::Eat, 9.0),
        Use::Drink(..) => (Act::Drink, 5.2),
        Use::Read(_) => (Act::Read, 16.0),
        Use::Play(_) | Use::Cook(_) | Use::Vend | Use::Study(_) | Use::Bench(_) => (Act::Operate, 9.0),
        Use::Music(_) => (Act::Groove, 12.0),
        Use::Admire(_) => (Act::Think, 5.0),
        Use::Wash(_) | Use::Dish | Use::Spout => (Act::Scrub, 7.0),
        Use::Relieve => (Act::None, 6.0),
        Use::Store(_) | Use::Latch | Use::Light | Use::Launder | Use::Rock => (Act::Open, 3.0),
        Use::Warm(_) => (Act::WarmHands, 12.0),
        Use::Tool | Use::Chore(_) => (Act::Hammer, 8.0),
        Use::Table => (Act::Scrub, 4.0),
        Use::Phone => (Act::Call, 9.0),
        Use::Groom(_) | Use::Dress => (Act::FixHair, 6.0),
        Use::Write => (Act::Write, 14.0),
        Use::Hide => (Act::LookAround, 5.0),
        Use::Dread(_) => (Act::Recoil, 2.4),
        Use::Bin | Use::Post => (Act::Place, 1.6),
        Use::Kick => (Act::Kick, 1.0),
        Use::Pail | Use::Sprinkle => (Act::Water, 5.0),
        Use::Brew => (Act::Pour, 5.0),
        Use::Train(_) => (Act::Stretch, 9.0),
        Use::Tell(_) => (Act::Shade, 3.0),
        Use::Weigh => (Act::Place, 3.0),
        Use::Paint => (Act::Paint, 16.0),
        Use::Pray(_) => (Act::Pray, 12.0),
        Use::Smoke(_) => (Act::Think, 14.0),
        Use::Scent(_) | Use::Breathe => (Act::Sigh, 4.0),
        Use::Cool(_) => (Act::Fidget, 4.0),
        Use::Company(_) => (Act::Point, 6.0),
        Use::Ring => (Act::Wave, 2.0),
        Use::Tend => (Act::Sew, 7.0),
    }
}

/// And what one hears of it.
pub fn sound_of(k: u16) -> &'static str {
    if let Some(s) = super::fitter::sound(k) {
        return s;
    }
    match k {
        p::RAG_DOLL | p::TOY | p::HOBBY_HORSE | p::MARIONETTE | p::TIN_SOLDIERS => return "knock",
        p::ARCADE | p::HANDHELD | p::SLOTS | p::SCREEN_WALL | p::DIVE_COUCH => return "ding",
        p::BROOM => return "sweep",
        p::PUNCHBAG | p::TREADMILL | p::YOGA_MAT => return "thud",
        p::ROBOT_VACUUM => return "servo",
        p::PIANO | p::HARPSICHORD | p::SYNTH | p::MUSIC_BOX => return "phrase_key",
        p::GUITAR | p::OUD | p::KOTO | p::HARP | p::FIDDLE => return "phrase_string",
        p::FLUTE_BAMBOO | p::MOUTH_ORGAN | p::SQUEEZEBOX | p::POSITIVE_ORGAN | p::CALLIOPE | p::BARREL_ORGAN | p::SONGBIRD => return "phrase_wind",
        p::DRUM => return "phrase_drum",
        _ => {}
    }
    match props::DEFS[k as usize].what {
        Use::Eat(_) => "eat",
        Use::Drink(..) => "drink",
        Use::Read(_) | Use::Post => "page",
        Use::Write | Use::Paint => "scribble",
        Use::Play(_) | Use::Dish | Use::Table => "rattle",
        Use::Music(_) => "phrase_key",
        Use::Wash(_) | Use::Spout | Use::Pail | Use::Sprinkle => "pour",
        Use::Relieve => "flush",
        Use::Cook(_) | Use::Brew => "steam",
        Use::Store(_) => "drawer",
        Use::Bench(_) | Use::Tool | Use::Tell(_) | Use::Latch | Use::Study(_) => "click",
        Use::Warm(_) | Use::Smoke(_) => "match",
        Use::Phone | Use::Vend => "ding",
        Use::Sit(_) | Use::Sleep(_) | Use::Hide | Use::Dress | Use::Groom(_) | Use::Launder | Use::Rock | Use::Cool(_) => "cloth",
        Use::Chore(_) => "wood",
        Use::Train(_) | Use::Kick => "thud",
        Use::Weigh => "metal",
        Use::Ring => "ding",
        Use::Scent(_) | Use::Breathe | Use::Pray(_) => "breath",
        Use::Dread(_) => "flesh",
        Use::Light | Use::Admire(_) | Use::Bin | Use::Company(_) | Use::Tend => "tick",
    }
}

/// Something that is going, or that somebody has picked up.
#[derive(Clone, Debug)]
pub struct Going {
    id: u32,
    col: (i32, i32),
    /// what its `fill` will be when it stops
    back: f32,
    until: f32,
    /// who has it in their hands, and what they have there
    who: Id,
    item: u16,
}

impl Going {
    /// Is it in somebody's hand?
    pub(super) fn held(&self) -> bool {
        self.who != 0
    }
}

/// Recorded, or as good as: one sets it going and it plays by itself.
fn plays_itself(k: u16) -> bool {
    matches!(k, p::RADIO | p::JUKEBOX | p::SPEAKER | p::GRAMOPHONE | p::MUSIC_BOX | p::BARREL_ORGAN | p::SONGBIRD)
}
/// Has a switch, and stays as it was left.
fn switched(q: &Prop) -> bool {
    matches!(q.def().what, Use::Light | Use::Cool(_)) && q.kind != p::PAINTED_FAN || matches!(q.kind, p::TV | p::SCREEN_WALL | p::ROBOT_VACUUM) || super::fitter::switched(q.kind)
}
/// Lit by a wick or by a wire?
fn wick(q: &Prop) -> bool {
    !matches!(q.culture, 2 | 3) || matches!(q.kind, p::CANDLES | p::CANDLE_STAND | p::TIN_LANTERN | p::OIL_LAMP | p::VIGIL_LAMP | p::SKULL_CANDLE)
}

impl Stage {
    /// Needle and thread: some stitches in whatever the player has on that wants it most. What there is to say about it, and whether that
    /// used the thread up.
    pub fn sew_up(&mut self) -> (String, bool) {
        let m = self.me();
        let Some(g) = m.wear.items.iter_mut().filter(|g| g.quality > 1).max_by_key(|g| g.quality) else { return ("There is not a loose thread on you.".into(), false) };
        g.quality -= 1;
        let what = g.def().name;
        m.practise(Skill::Craft, 0.3);
        (format!("You sew up what has given way in your {what}. It will hold, and that was the last of the thread."), true)
    }

    // ------------------------------------------------------------- going

    /// Set it going: what it looks like changes, and in so many seconds changes back.
    pub(super) fn start(&mut self, q: &Prop, secs: f32) {
        if crate::world::berths::make_of(q.kind).is_some() {
            // (whatever runs on a head shows by itself what it is about: `doing`. How full it is says only whether it burns)
            return;
        }
        self.turn_to(q, GOING, if q.fill == GOING { 1.0 } else { q.fill }, secs, 0);
    }
    /// Somebody picks it up. It will be put back, with so much left in it, when they let go of it.
    /// (Across the town nobody can tell whether the cup is on the table or in the hand.)
    pub(super) fn borrow(&mut self, q: &Prop, back: f32, who: Id) {
        if (Vec3::from(q.pos) - self.you.pos).length() < 34.0 {
            self.turn_to(q, AWAY, back, 1e9, who);
        }
    }
    fn turn_to(&mut self, q: &Prop, fill: f32, back: f32, secs: f32, who: Id) {
        let col = ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5);
        if !self.show_fill(q.id, col, fill) {
            return;
        }
        let until = self.time + secs;
        match self.going.iter_mut().find(|g| g.id == q.id && g.col == col) {
            Some(g) => (g.until, g.who) = (until, who),
            None => self.going.push(Going { id: q.id, col, back, until, who, item: goods(q.kind) }),
        }
    }
    /// For the eye only: nothing that has to be remembered.
    fn show_fill(&mut self, id: u32, col: (i32, i32), fill: f32) -> bool {
        let Some(c) = self.store.col(col.0, col.1) else { return false };
        let (at, lit) = {
            let mut c = c.write();
            let Some(q) = c.props.iter_mut().find(|q| q.id == id) else { return false };
            if q.fill == fill {
                return true;
            }
            q.fill = fill;
            let v = (q.pos.map(|v| v.floor() as i32), matches!(q.def().what, Use::Light | Use::Warm(_)));
            c.version += 1;
            v
        };
        self.events.push(if lit { Event::Block { x: at[0], y: at[1], z: at[2] } } else { Event::Door { x: at[0], y: at[1], z: at[2] } });
        true
    }
    /// A lamp, lit or put out by somebody who lives with it.
    pub(super) fn lamp(&mut self, q: &Prop, to: f32) {
        self.show_fill(q.id, ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5), to);
    }
    /// Taps run dry, drawers slide home, and whoever has got up has put their cup down.
    pub(super) fn wind_down(&mut self) {
        let mut i = 0;
        while i < self.going.len() {
            let g = &self.going[i];
            if if g.held() { self.get(g.who).is_some_and(|a| a.hold.contains(&g.item)) } else { self.time < g.until } {
                i += 1;
                continue;
            }
            let g = self.going.swap_remove(i);
            if g.held() {
                self.put_back(&g);
            }
            self.show_fill(g.id, g.col, g.back);
        }
    }
    /// Whoever has it in their hands has seen to it. It is gone from where it was for so many seconds more (or it is put down
    /// as soon as they let go of it, with nought), and is then as it was before, or as it is to be from now on.
    pub(super) fn tidied(&mut self, id: u32, secs: f32, back: Option<f32>) {
        let until = self.time + secs;
        if let Some(g) = self.going.iter_mut().find(|g| g.id == id) {
            g.back = back.unwrap_or(g.back);
            if secs > 0.0 {
                (g.who, g.until) = (0, until);
            }
        }
    }
    /// Put down there, by whoever has it in their arms: for the eye and for the feet, and not for good, for it is nobody's
    /// work to be written down. False if it cannot be.
    pub(super) fn set_it_down(&mut self, id: u32, at: Vec3) -> bool {
        let col = ((at.x.floor() as i32) >> 5, (at.z.floor() as i32) >> 5);
        let Some(k) = self.going.iter().position(|g| g.id == id && g.col == col) else { return false };
        let Some(c) = self.store.col(col.0, col.1) else { return false };
        {
            let mut c = c.write();
            let Some(q) = c.props.iter_mut().find(|q| q.id == id) else { return false };
            q.pos = at.into();
            c.version += 1;
            c.ground += 1;
        }
        let g = self.going.swap_remove(k);
        self.show_fill(g.id, g.col, g.back);
        self.changed((at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32));
        true
    }
    /// On the table where they were sitting, if there is one in reach; else where it was.
    fn put_back(&mut self, g: &Going) {
        let Some(me) = self.get(g.who).map(|a| a.pos) else { return };
        let Some(t) = self.find_prop(me, 1.5, |q| q.def().tags.contains(&"top")) else { return };
        let Some(at) = rest_on(&t, me, 0.1) else { return };
        if ((at.x.floor() as i32) >> 5, (at.z.floor() as i32) >> 5) != g.col {
            return;
        }
        if let Some(c) = self.store.col(g.col.0, g.col.1) {
            if let Some(q) = c.write().props.iter_mut().find(|q| q.id == g.id) {
                q.pos = at.into();
            }
        }
    }

    // ------------------------------------------------------------- whose, and with what

    /// Whose it is, if not the player's or anybody's.
    pub fn whose(&self, q: &Prop) -> Id {
        if q.owner == PLAYER { 0 } else { self.landlord(q.pos[0].floor() as i32, q.pos[2].floor() as i32) }
    }
    /// What the player has in the hand.
    pub fn stack_in_hand(&self) -> Option<&Stack> {
        self.soc.p(PLAYER).bag.slots.get(self.you.slot)?.as_ref()
    }
    /// The best thing to eat in the bag that would look well on a plate.
    fn morsel(&self) -> Option<Stack> {
        let good = |s: &&Stack| !s.drained() && item::prop_of(s.id).is_some_and(|k| matches!(props::DEFS[k as usize].what, Use::Eat(_)));
        let mine = &self.soc.p(PLAYER).bag;
        self.stack_in_hand().filter(good).or_else(|| mine.iter().filter(good).max_by(|a, b| a.def().value.total_cmp(&b.def().value))).cloned()
    }
    /// Whatever has gone into the bag from a table: a stack that remembers what it is.
    pub(super) fn bagged(&self, q: &Prop) -> Stack {
        let d = q.def();
        // (what has been taken off a wall is a sheet of paper)
        let mut s = Stack::new(goods(if matches!(q.kind, p::PINNED_NOTE | p::BILL) { p::LETTER } else { q.kind }), 1);
        s.owner = if q.owner != 0 && q.owner != PLAYER { q.owner } else { self.whose(q) };
        let food = matches!(s.def().kind, What::Food { .. });
        if food {
            s.data = if q.fill == CLEAN { WASHED } else { (q.fill.clamp(0.0, 1.0) * 100.0) as u32 };
        } else if matches!(d.what, Use::Dish) {
            s.data = (q.fill < 0.5) as u32;
        } else if matches!(d.what, Use::Dress) {
            // (whether what it shows is still on it)
            s.data = (q.at_rest().fill > 0.5) as u32;
        } else {
            s.data = q.seed;
        }
        // (one apple is as good as another)
        s.make = Some([q.culture as u32, q.tier as u32, if food || matches!(d.what, Use::Dish) { 0 } else { q.seed }]);
        if let Some(w) = self.soc.page(s.no()) {
            // (how good it is stands on its page, and whose name is on the plate)
            (s.q, s.text) = (super::wrought::wares::scales(w.grade).q, (!w.plate.is_empty()).then(|| w.plate.clone()));
        }
        s
    }
    /// And out of it again.
    fn unbagged(&self, s: &Stack, at: Vec3, yaw: f32) -> Option<Prop> {
        let k = item::prop_of(s.id)?;
        let me = self.soc.p(PLAYER);
        let (culture, tier, seed) = match s.make {
            Some([c, t, n]) => (c as u8, t as u8, n),
            None => {
                let (c, t) = props::proper(k, me.culture, 3u8.saturating_sub(s.q / 2));
                (c, t, s.data)
            }
        };
        let fill = match s.def().kind { What::Food { .. } if s.data == WASHED => CLEAN, What::Food { .. } => s.data as f32 / 100.0, _ if matches!(props::DEFS[k as usize].what, Use::Dish) => 1.0 - s.data.min(1) as f32, _ if matches!(props::DEFS[k as usize].what, Use::Dress) && s.make.is_some() => s.data.min(1) as f32, _ => 1.0 };
        let seed = if seed == 0 { (at.x * 64.0) as i32 as u32 ^ ((at.z * 64.0) as i32 as u32) << 9 } else { seed };
        Some(Prop { id: 0, kind: k, pos: at.into(), yaw, culture, tier, seed, fill, owner: PLAYER })
    }
    /// Water to be had within a few steps.
    fn water_near(&self, at: Vec3) -> Option<Option<Prop>> {
        let wet = |q: &Prop| match q.def().what { Use::Wash(v) => v > 0.25, Use::Spout => true, Use::Pail => q.fill > 0.5, Use::Drink(..) => !q.def().carry && matches!(q.kind, p::WELL | p::FOUNTAIN | p::WATER_COOLER | p::COOLING_JARS), _ => false };
        if let Some(q) = self.find_prop(at, 5.5, wet) {
            return Some(Some(q));
        }
        let c = at.floor().as_ivec3();
        (-3..=3).any(|x| (-3..=3).any(|z| (-2..=0).any(|y| self.store.get(c.x + x, c.y + y, c.z + z).is_some_and(|s| id(s) == WATER)))).then_some(None)
    }
    /// Everything within so many metres, and no more than `up` above or below.
    pub fn about(&self, at: Vec3, r: f32, up: f32, ok: impl Fn(&Prop) -> bool) -> Vec<Prop> {
        let mut v = vec![];
        for cx in ((at.x - r).floor() as i32) >> 5..=((at.x + r).floor() as i32) >> 5 {
            for cz in ((at.z - r).floor() as i32) >> 5..=((at.z + r).floor() as i32) >> 5 {
                if let Some(c) = self.store.col(cx, cz) {
                    v.extend(c.read().props.iter().filter(|q| (q.pos[0] - at.x).hypot(q.pos[2] - at.z) < r && (q.pos[1] - at.y).abs() < up && ok(q)).cloned());
                }
            }
        }
        v
    }
    /// What stands on a table and is empty, or dirty.
    fn leavings(&self, t: &Prop) -> Vec<Prop> {
        let Some((h, _)) = props::top(t.kind, t.culture, t.tier) else { return vec![] };
        self.about(t.pos.into(), t.def().size[0].max(t.def().size[2]) / 64.0, 1.8, |q| {
            let spent = match q.def().what { Use::Drink(..) | Use::Eat(_) => q.def().carry && q.fill == 0.0, Use::Dish => q.fill < 0.5 && q.fill > AWAY, _ => false };
            spent && (q.pos[1] - t.pos[1] - h).abs() < 0.15
        })
    }

    // ------------------------------------------------------------- what can be done with it

    /// What there is to do with a thing, likeliest first.
    pub(super) fn uses(&self, q: &Prop) -> Vec<Verb> {
        let d = q.def();
        let (on, me) = (q.fill > 0.5, self.soc.p(PLAYER));
        if super::stand::is_stand(q.kind) {
            // (one of a nest's is let into the floor: its dials, and whoever is over it)
            if let Some((nest, k)) = self.plate_of_theirs(q) { return if self.soc.nest(nest).is_some_and(|n| n.in_seat(super::nest::Form::Shown, k).is_some()) { vec![Verb::Adjust, Verb::LetDown] } else { vec![Verb::Adjust] } }
            // (its dials; and then whoever is over it, or could be. Nobody pulls it away from under somebody by a slip of the finger)
            let busy = self.soc.stand(q.id).is_some_and(|s| s.who != 0);
            let mut v = vec![Verb::Adjust];
            if busy { v.push(Verb::LetDown) } else {
                if self.one_for_the_stand(q).is_some() { v.push(Verb::Exhibit) }
                v.push(if self.whose(q) != 0 { Verb::Steal } else { Verb::Take });
            }
            return v;
        }
        let mut v = match d.what {
            _ if crate::world::berths::make_of(q.kind).is_some() => self.with_somebody_in(q),
            Use::Eat(_) if q.fill > 0.0 => vec![Verb::Eat],
            Use::Drink(..) if q.fill > 0.0 || !d.carry => vec![Verb::Drink],
            Use::Eat(_) if !d.carry => vec![if self.morsel().is_some() { Verb::Serve } else { Verb::Wipe }],
            Use::Drink(..) | Use::Eat(_) if q.fill == CLEAN => vec![Verb::Wipe],
            Use::Drink(..) | Use::Eat(_) => vec![Verb::Rinse],
            Use::Dish if q.fill < 0.5 => vec![Verb::Rinse],
            Use::Dish => vec![if self.morsel().is_some() { Verb::Serve } else { Verb::Wipe }],
            _ if switched(q) => {
                let s = match (on, wick(q)) { (true, true) => Verb::Douse, (false, true) => Verb::Kindle, (true, false) => Verb::SwitchOff, _ => Verb::SwitchOn };
                match d.what {
                    Use::Play(_) if on => vec![Verb::Play, s],
                    // a fan is still when it is at rest
                    Use::Cool(_) | Use::Chore(_) => vec![if on { Verb::SwitchOn } else { Verb::SwitchOff }],
                    _ => vec![s],
                }
            }
            Use::Sit(_) => vec![Verb::Sit],
            Use::Sleep(_) => vec![Verb::Sleep],
            Use::Read(_) => vec![Verb::Read],
            Use::Music(_) if q.kind == p::BELL => vec![Verb::Ring],
            Use::Music(_) if plays_itself(q.kind) => vec![Verb::Listen],
            Use::Play(_) | Use::Music(_) => vec![Verb::Play],
            Use::Wash(_) => vec![Verb::Wash],
            Use::Relieve => vec![Verb::Relieve],
            Use::Cook(_) => vec![Verb::Cook],
            Use::Store(_) => vec![Verb::Store],
            Use::Light | Use::Cool(_) => vec![Verb::Switch],
            Use::Warm(_) if on => vec![Verb::Warm, Verb::Douse],
            Use::Warm(_) => vec![Verb::Kindle],
            Use::Tool => vec![Verb::Use],
            Use::Table if !self.leavings(q).is_empty() => vec![Verb::Clear],
            Use::Table if self.place_at(q).is_some() => vec![Verb::Sit],
            Use::Table => vec![Verb::Wipe],
            Use::Phone => vec![Verb::Call],
            Use::Vend => vec![if q.kind == p::ATM { Verb::Bank } else { Verb::Buy }],
            Use::Groom(_) => vec![Verb::Groom],
            Use::Write => vec![Verb::Write],
            Use::Hide => vec![Verb::Hide],
            Use::Dread(_) => super::closely::disguise(q),
            Use::Dress => vec![if on { Verb::Wear } else { Verb::Dress }],
            Use::Bin => vec![if self.stack_in_hand().is_some_and(rubbish) { Verb::Throw } else { Verb::Rummage }],
            Use::Post if q.kind == p::DRONE_DOCK => vec![Verb::Buy],
            Use::Post => vec![if me.bag.count(goods(p::LETTER)) + me.bag.count(PAPER_SHEET) > 0 { Verb::Post } else { Verb::Collect }],
            Use::Rock => vec![Verb::Rock],
            Use::Kick => vec![if on { Verb::Kick } else { Verb::Right }],
            Use::Latch if q.kind == p::PLUNGER => vec![Verb::Push],
            Use::Latch => vec![if on { Verb::Unhook } else { Verb::Hook }],
            Use::Spout => vec![Verb::Turn],
            Use::Pail => vec![if on { Verb::Tip } else { Verb::Fill }],
            Use::Brew => vec![Verb::Brew],
            Use::Bench(_) => vec![Verb::Craft],
            Use::Chore(_) => vec![Verb::Work],
            Use::Train(_) => vec![Verb::Train],
            Use::Study(_) => vec![Verb::Study],
            Use::Admire(_) => vec![Verb::Look],
            Use::Tell(_) => vec![Verb::Tell],
            Use::Weigh => vec![Verb::Weigh],
            Use::Paint => vec![Verb::Paint],
            Use::Launder => vec![Verb::Hang],
            Use::Sprinkle => vec![Verb::Water],
            Use::Pray(_) => vec![Verb::Pray],
            Use::Smoke(_) => vec![Verb::Smoke],
            Use::Scent(_) => vec![Verb::Smell],
            Use::Breathe => vec![Verb::Breathe],
            Use::Company(_) => vec![Verb::Keep],
            Use::Ring => vec![Verb::Ring],
            Use::Tend => vec![Verb::Dose],
        };
        if let Some((w, _)) = self.opens(q) {
            // (what one does at the desk of a station is on the page that lies there, and there is nothing else to it)
            if q.kind == p::WORKS_DESK { v.clear(); }
            // (and nothing is on two keys at once)
            v.retain(|x| *x != w);
            v.insert(0, w);
        }
        let theirs = self.whose(q) != 0;
        if d.carry {
            v.push(if theirs { Verb::Steal } else { Verb::Take });
        } else if !theirs && !matches!(q.kind, p::WELL | p::FOUNTAIN | p::WORKS_DESK) {
            v.push(Verb::Take);
        }
        v
    }

    /// A chair drawn up to a table, with nobody on it.
    fn place_at(&self, t: &Prop) -> Option<Prop> {
        let me = self.you.pos;
        let far = |q: &Prop| (Vec3::from(q.pos) - me).length();
        let r = t.def().size[0].max(t.def().size[2]) / 64.0 + 0.9;
        self.about(t.pos.into(), r, 1.0, |q| matches!(q.def().what, Use::Sit(_)) && self.free_seat(q.pos.into())).into_iter().min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// What a go at it gives: all of it the first time, and less the sooner one is back.
    pub(super) fn enjoy(&mut self, q: &Prop) -> f32 {
        let u = q.def().what;
        let k = self.freshly(q, 5.0 * HOUR);
        let m = self.me();
        for (n, v) in serves(u) {
            m.need.add(n, if v > 0.0 { v * k } else { v });
        }
        if let Some(s) = teaches(u) {
            m.practise(s, 0.35 * k);
        }
        k
    }
    /// How long it is since one had anything out of this, as part of `whole` minutes.
    fn freshly(&mut self, q: &Prop, whole: f64) -> f32 {
        let now = self.soc.clock.t;
        self.had.insert(q.id, now).map_or(1.0, |t| ((now - t) / whole).clamp(0.05, 1.0) as f32)
    }
    fn hear(&mut self, name: &'static str, at: Vec3, loud: f32) {
        self.events.push(Event::Sound { name, at, loud });
    }

    /// Do it.
    pub(super) fn handle(&mut self, v: Verb, q: &Prop) -> Then {
        let d = q.def();
        let at = Vec3::from(q.pos) + Vec3::Y * (d.size[1] / 32.0 * 0.6).min(1.2);
        let col = ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5);
        let say = |s: &str| Then::Say(s.to_string());
        if let Some((_, t)) = self.opens(q).filter(|o| o.0 == v) {
            return t;
        }
        match v {
            Verb::Adjust => return Then::OpenStand(q.id),
            Verb::LetDown => {
                return match self.lets_them_down(q) { Ok(s) | Err(s) if !s.is_empty() => Then::Say(s), _ => Then::Nothing };
            }
            Verb::Exhibit => {
                let Some(who) = self.one_for_the_stand(q) else { return Then::Say("There is nobody near enough to it.".into()) };
                return match self.onto_the_stand(q, who) { Ok(()) => Then::Nothing, Err(e) => Then::Say(e) };
            }
            _ => {}
        }
        if matches!(d.what, Use::Dread(_)) {
            return self.dread(v, q);
        }
        let sound = sound_of(q.kind);
        match v {
            Verb::Read => {
                self.enjoy(q);
                self.hear(sound, at, 0.4);
                if !super::papers::hung(q.id) {
                    self.start(q, 12.0);
                }
                self.open_page(q)
            }
            Verb::Play => {
                self.enjoy(q);
                self.noises.push(Noise { at, loud: 10.0, by: PLAYER, dire: false, plea: Plea::None });
                self.start(q, 10.0);
                if let Use::Music(_) = d.what {
                    self.gladden(at, 14.0, 0.25);
                    return Then::Tune(tune_of(q.kind));
                }
                self.hear(sound, at, 0.5);
                Then::Say(self.game(q))
            }
            Verb::Listen => {
                let k = self.enjoy(q);
                self.start(q, 30.0);
                self.gladden(at, 12.0, 0.15 * k);
                Then::Tune(tune_of(q.kind))
            }
            Verb::Wash => {
                self.enjoy(q);
                self.hear("splash", at, 0.4);
                self.start(q, 7.0);
                let m = self.me();
                m.wear.items.iter_mut().for_each(|g| g.blood *= 0.3);
                m.mood.disgust *= 0.4;
                // the cups in one's bag may as well be done too
                let mut n = 0;
                for s in self.me().bag.slots.iter_mut().flatten() {
                    let dish = item::prop_of(s.id).is_some_and(|k| matches!(props::DEFS[k as usize].what, Use::Dish)) && s.data == 1;
                    if dish || s.drained() && s.data != WASHED {
                        s.data = if dish { 0 } else { WASHED };
                        n += s.n;
                    }
                }
                Then::Say(if n > 0 { format!("Clean again, and {} with you.", if n == 1 { "the washing up".into() } else { format!("{n} things washed up") }) } else { "Clean again.".into() })
            }
            Verb::Relieve => {
                self.enjoy(q);
                let modern = matches!(q.kind, p::TOILET | p::HIGH_CISTERN | p::GILT_PRIVY);
                self.hear(if modern { "flush" } else { "thud" }, at, 0.5);
                self.start(q, 6.0);
                say("Much better.")
            }
            Verb::Cook => {
                self.start(q, 40.0);
                self.hear(sound, at, 0.35);
                self.me().practise(Skill::Cook, 0.05);
                self.at_bench = None;
                Then::OpenBench(ST_STOVE)
            }
            Verb::Store => {
                self.start(q, 9.0);
                self.hear(sound, at, 0.5);
                // (somebody's own box, even in somebody else's house)
                let c = (q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32);
                Then::OpenBox(match self.soc.land.lot_at(c.0, c.2) { Some((t, l)) if !self.chests.contains_key(&c) => Box_::Lot(t, l), _ => Box_::Chest(c.0, c.1, c.2) })
            }
            Verb::Switch | Verb::SwitchOn | Verb::SwitchOff | Verb::Kindle | Verb::Douse => {
                let lit = q.fill > 0.5;
                self.refill(q, if lit { 0.0 } else { 1.0 });
                self.hear(match v { Verb::Kindle => "match", Verb::Douse => "breath", _ => "click" }, at, 0.45);
                if !lit && !matches!(d.what, Use::Cool(_) | Use::Chore(_)) {
                    self.me().need.add("comfort", 0.02);
                }
                Then::Nothing
            }
            Verb::Warm => {
                self.enjoy(q);
                let m = self.me();
                m.body.heat += (36.9 - m.body.heat) * 0.5;
                m.mood.fear *= 0.8;
                m.mood.sadness *= 0.9;
                self.hear("crackle", at, 0.3);
                Then::Nothing
            }
            Verb::Sit => {
                // (at a table: on whatever is drawn up to it)
                let Some(s) = self.place_at(q) else { return Then::Nothing };
                self.nook = Some((s.kind, s.pos.into()));
                Then::SitAt { at: s.pos.into(), yaw: s.yaw, h: props::rest_height(s.kind, s.culture, s.tier) }
            }
            Verb::Clear => {
                let v = self.leavings(q);
                let (n, owner) = (v.len(), self.whose(q));
                for x in &v {
                    if let Some(x) = self.lift_prop(x.id, (x.pos[0].floor() as i32) >> 5, (x.pos[2].floor() as i32) >> 5) {
                        // (nobody minds that they are carried off to the sink)
                        let s = Stack { owner: 0, ..self.bagged(&x) };
                        self.give(s);
                    }
                }
                self.hear("rattle", at, 0.6);
                self.me().need.add("purpose", 0.03 * n as f32);
                if owner != 0 {
                    let now = self.soc.clock.t;
                    let t = self.soc.p_mut(owner).tie_mut(PLAYER, now);
                    t.like = (t.like + 0.01).min(1.0);
                }
                Then::Say(if n == 1 { "One for the washing up.".into() } else { format!("{n} for the washing up.") })
            }
            Verb::Wipe => {
                let k = self.freshly(q, 3.0 * HOUR);
                let m = self.me();
                m.need.add("purpose", 0.03 * k);
                m.practise(Skill::Endure, 0.05 * k);
                self.hear("cloth", at, 0.4);
                Then::Say(if k > 0.5 { format!("You wipe the {}. It was worse than it looked.", d.name) } else { format!("The {} is as clean as it will ever be.", d.name) })
            }
            Verb::Rinse => {
                let Some(tap) = self.water_near(q.pos.into()) else { return say("There is no water to wash it in.") };
                if let Some(t) = tap {
                    self.start(&t, 4.0);
                }
                self.refill(q, if matches!(d.what, Use::Dish) { 1.0 } else { CLEAN });
                self.hear("splash", at, 0.4);
                self.me().need.add("purpose", 0.02);
                Then::Say(format!("You rinse the {} and stand it to dry.", d.name.split(" of ").next().unwrap_or(d.name)))
            }
            Verb::Serve => {
                let Some(s) = self.morsel() else { return say("You have nothing to put on it.") };
                if !d.carry {
                    // a bowl that is always out: it is filled up again
                    self.me().bag.take(s.id, 1);
                    self.refill(q, 1.0);
                    self.me().need.add("purpose", 0.05);
                    self.hear("rattle", at, 0.4);
                    return Then::Say(format!("You fill the {} with what you have.", d.name));
                }
                let Some(mut f) = self.unbagged(&s, Vec3::from(q.pos) + Vec3::Y * 0.034, q.yaw) else { return Then::Nothing };
                f.owner = q.owner;
                self.me().bag.take(s.id, 1);
                self.stand_prop(f);
                self.hear("rattle", at, 0.4);
                self.me().need.add("purpose", 0.03);
                Then::Say(format!("{}, on a plate.", capital(&item::some(1, &s.name()))))
            }
            Verb::Call => {
                self.enjoy(q);
                self.hear(sound, at, 0.4);
                self.events.push(Event::Toast(Tone::Omen, if q.kind == p::TELEGRAPH { "The key is warm. Somebody has only just stopped." } else { "A dial tone, and under it, very faintly, counting." }.into()));
                Then::OpenPhone
            }
            Verb::Buy => self.buy(q, at),
            Verb::Bank => {
                // coin that weighs down the bag goes in; what it is worth stays in one's name
                let m = self.me();
                let mut n = m.bag.take(COIN, 9999) as f32;
                for (i, v) in [(SILVER_INGOT, 18.0), (GOLD_INGOT, 40.0)] {
                    n += m.bag.take(i, 99) as f32 * v;
                }
                let k = self.freshly(q, 2.0 * DAY);
                let more = if k >= 1.0 { 3.0 } else { 0.0 };
                self.me().coins += n + more;
                self.start(q, 5.0);
                self.hear(if n + more > 0.0 { "coin" } else { "click" }, at, 0.5);
                if n > 0.0 { Then::Say(format!("It takes in {n:.0}, and does not ask where from.")) } else if more > 0.0 { say("It knows your face. It gives you three coins of interest, and does not say on what.") } else { say("Nothing more today. It goes on looking at you.") }
            }
            Verb::Groom => {
                self.enjoy(q);
                let m = self.me();
                m.mood.pride = (m.mood.pride + 0.08).min(1.0);
                m.mood.shame *= 0.7;
                self.hear(sound, at, 0.3);
                if d.carry && q.kind != p::BRONZE_MIRROR {
                    return Then::Say(match q.kind { p::RAZOR => "You shave, and have all your blood left.", p::KOHL => "You draw round your eyes until they are somebody else's.", _ => "That is better. Something of yours stays in the bristles." }.into());
                }
                Then::OpenMirror
            }
            Verb::Write => {
                self.start(q, 40.0);
                self.hear(sound, at, 0.35);
                self.me().need.add("purpose", 0.02);
                self.at_bench = None;
                Then::OpenBench(ST_DESK)
            }
            Verb::Craft => {
                let Use::Bench(b) = d.what else { return Then::Nothing };
                self.start(q, 40.0);
                self.hear(sound, at, 0.4);
                self.at_bench = None;
                Then::OpenBench(b)
            }
            Verb::Hide => {
                self.nook = Some((q.kind, q.pos.into()));
                self.me().need.add("safety", 0.08);
                self.hear("leaves", at, 0.4);
                self.events.push(Event::Toast(Tone::Word, format!("Inside the {}, nobody would know.", d.name)));
                Then::SitAt { at: q.pos.into(), yaw: q.yaw, h: 0.3 }
            }
            Verb::Wear => self.try_on(q, at),
            Verb::Dress => {
                let want = garment_on(q);
                let Some(i) = self.soc.p(PLAYER).bag.slots.iter().position(|s| s.as_ref().and_then(|s| s.wear.as_ref()).is_some_and(|g| want == Some(g.def))) else { return Then::Say(format!("It was made to show {}, and will have nothing else.", want.map_or("something".into(), |w| item::some(1, wardrobe::DEFS[w as usize].name)))) };
                self.me().bag.slots[i] = None;
                self.refill(q, 1.0);
                self.me().need.add("purpose", 0.05);
                self.hear("cloth", at, 0.5);
                Then::Nothing
            }
            Verb::Throw => {
                let Some(s) = self.stack_in_hand().cloned() else { return Then::Nothing };
                self.me().bag.take(s.id, 1);
                self.refill(q, 1.0);
                self.me().need.add("purpose", 0.02);
                self.hear("rattle", at, 0.5);
                Then::Say(format!("Good riddance to {}.", Stack { n: 1, ..s }.said()))
            }
            Verb::Rummage => self.rummage(q, at),
            Verb::Post => self.post(at),
            Verb::Collect => self.collect(q, at),
            Verb::Rock => {
                self.enjoy(q);
                self.start(q, 16.0);
                self.hear("wood", at, 0.25);
                self.gladden(at, 5.0, 0.2);
                say(if self.near(q.pos.into(), 0.9).any(|s| s.tall < 1.0 && !s.head) { "The breathing slows. So does yours." } else { "There is nobody in it. It takes a while to stop." })
            }
            Verb::Kick => {
                let Some(q) = self.lift_prop(q.id, col.0, col.1) else { return Then::Nothing };
                let mut to = Vec3::from(q.pos);
                let dir = Vec3::new(self.you.look.x, 0.0, self.you.look.z).normalize_or(Vec3::NEG_Z);
                let store = self.store.clone();
                let mut r = Reader::new(&store);
                // down the street until something is in the way
                for _ in 0..7 {
                    let n = to + dir * 0.42;
                    if !passable(r.get(n.x.floor() as i32, (n.y + 0.3).floor() as i32, n.z.floor() as i32)) {
                        break;
                    }
                    let (h, _) = space::footing(&mut r, n.x, n.y, n.z);
                    if h < 0.5 || h > n.y + 0.4 {
                        break;
                    }
                    to = Vec3::new(n.x, h, n.z);
                }
                self.enjoy(&q);
                self.hear("knock", at, 0.8);
                self.noises.push(Noise { at, loud: 14.0, by: PLAYER, dire: false, plea: Plea::None });
                let turn = self.rng.range(-1.5, 1.5);
                self.stand_prop(Prop { pos: to.into(), yaw: q.yaw + turn, fill: 0.0, ..q });
                Then::Nothing
            }
            Verb::Right => {
                self.refill(q, 1.0);
                self.me().need.add("purpose", 0.03);
                self.hear("tick", at, 0.4);
                Then::Nothing
            }
            Verb::Hook | Verb::Unhook => {
                let on = q.fill > 0.5;
                self.refill(q, if on { 0.0 } else { 1.0 });
                self.hear("click", at, 0.6);
                self.me().need.add("purpose", 0.01);
                if q.kind == p::MOUSETRAP && on {
                    let (mut r, m) = (self.rng.fork("trap"), self.me());
                    m.hurt(Part::HandR, How::Blunt, 5.0, 0.0, &mut r);
                    self.events.push(Event::Hurt { part: Part::HandR, force: 0.2, how: How::Blunt });
                    return say("It has you by the finger. It is a very good trap.");
                }
                Then::Nothing
            }
            Verb::Push => {
                self.start(q, 5.0);
                self.hear("click", at, 0.8);
                self.hear("thunder", at + Vec3::new(9.0, -20.0, 14.0), 0.7);
                self.noises.push(Noise { at, loud: 40.0, by: PLAYER, dire: true, plea: Plea::None });
                let m = self.me();
                m.practise(Skill::Craft, 0.2);
                m.mood.surprise = (m.mood.surprise + 0.4).min(1.0);
                say("The wire goes into the wall. A long way down, something that was waiting for it falls in.")
            }
            Verb::Turn => {
                self.enjoy(q);
                self.start(q, 22.0);
                self.hear("splash", at, 1.0);
                self.noises.push(Noise { at, loud: 18.0, by: PLAYER, dire: false, plea: Plea::None });
                self.gladden(at, 16.0, 0.2);
                let n = self.quench(q.pos.into(), 7) + self.irrigate(q.pos.into(), 5.0, 3.0);
                Then::Say(if n > 0 { "The street has a river in it. The fires go out.".into() } else { "The street has a river in it, for as long as that lasts.".into() })
            }
            Verb::Fill => {
                let Some(tap) = self.water_near(at) else { return say("There is nothing here to fill it from.") };
                if let Some(t) = tap {
                    self.start(&t, 4.0);
                }
                self.refill(q, 1.0);
                self.me().need.add("purpose", 0.02);
                self.hear("pour", at, 0.5);
                Then::Nothing
            }
            Verb::Tip => {
                self.refill(q, 0.0);
                self.me().need.add("purpose", 0.02);
                self.hear("splash", at, 0.6);
                let (fires, plants) = (self.quench(q.pos.into(), 3), self.irrigate(q.pos.into(), 3.0, 5.0));
                say(if fires > 0 { "It goes out with a noise like somebody being told something." } else if plants > 0 { "The earth takes it all, and at once." } else { "It runs away between the boards, to where it was always going." })
            }
            Verb::Brew => {
                self.start(q, 9.0);
                self.hear("steam", at, 0.6);
                if self.freshly(q, 0.75 * HOUR) < 1.0 {
                    return say("It has only just been emptied. Give it a while to boil.");
                }
                let hot = |k: u16| ["tea", "coffee", "chocolate"].iter().any(|w| props::DEFS[k as usize].name.contains(w)) && props::DEFS[k as usize].carry && k != p::TEAPOT;
                let mut r = self.rng.fork("kettle");
                let k = props::choose("drink", q.culture, q.tier, &[], &mut r, &hot).unwrap_or(p::TEACUP);
                let mut s = Stack::new(goods(k), 1);
                s.make = Some([q.culture as u32, q.tier as u32, 0]);
                self.me().need.add("comfort", 0.04);
                self.me().practise(Skill::Cook, 0.1);
                let n = item::some(1, &s.name());
                self.give(s);
                Then::Say(format!("It sings, and you pour yourself {n}."))
            }
            Verb::Work => self.work_at(q, at),
            Verb::Train => {
                let k = self.enjoy(q);
                self.start(q, 8.0);
                self.hear(sound, at, 0.6);
                let m = self.me();
                m.body.wind = (m.body.wind - 0.2).max(0.1);
                m.need.add("water", -0.03);
                m.need.add("food", -0.02);
                m.muscle = (m.muscle + 0.0006 * k).min(1.0);
                Then::Say(self.exertion(q))
            }
            Verb::Study => {
                self.enjoy(q);
                self.start(q, 20.0);
                self.hear(sound, at, 0.35);
                Then::Say(self.studied(q))
            }
            Verb::Tell => {
                self.enjoy(q);
                self.hear(sound, at, 0.3);
                let Use::Tell(f) = d.what else { return Then::Nothing };
                Then::Say(self.read_off(f, q))
            }
            Verb::Weigh => {
                self.enjoy(q);
                self.start(q, 5.0);
                self.hear(sound, at, 0.3);
                Then::Say(self.weighed())
            }
            Verb::Paint => self.paint(q, at),
            Verb::Hang => {
                let (on, line) = (q.fill > 0.5, q.kind == p::LAUNDRY);
                let k = self.enjoy(q);
                if line {
                    self.refill(q, if on { 0.0 } else { 1.0 });
                }
                self.hear("cloth", at, 0.5);
                let m = self.me();
                m.wear.items.iter_mut().for_each(|g| g.blood *= 0.4);
                say(if line && on { "Dry, and stiff, and smelling of outside." } else if line { "It takes the wind at once, as if somebody were in it." } else if k > 0.5 { "You get the worst of it out. The worst of it goes down the drain and does not dissolve." } else { "That will not get any whiter." })
            }
            Verb::Water => {
                self.enjoy(q);
                self.start(q, 4.0);
                self.hear("pour", at, 0.4);
                let n = self.irrigate(q.pos.into(), 5.0, 6.0);
                Then::Say(if n > 0 { format!("{} drinks it and leans towards you.", if n == 1 { "Whatever is planted here".to_string() } else { format!("Everything planted here, {n} of them,") }) } else { "There is nothing planted within reach.".into() })
            }
            Verb::Pray => {
                self.enjoy(q);
                self.start(q, 14.0);
                self.hear("breath", at, 0.3);
                let m = self.me();
                m.mood.fear *= 0.6;
                m.mood.grief *= 0.85;
                m.mood.shame *= 0.7;
                Then::Say(self.answer(q))
            }
            Verb::Smoke => {
                if !self.soc.p(PLAYER).adult(&self.soc.clock) {
                    return say("Not yet, for a few years.");
                }
                self.enjoy(q);
                self.start(q, 14.0);
                self.hear("match", at, 0.4);
                let m = self.me();
                m.body.wind = (m.body.wind - 0.06).max(0.0);
                m.body.toxin += 0.01;
                m.mood.fear *= 0.75;
                m.mood.anger *= 0.8;
                say(match q.kind { p::SNUFFBOX => "It goes in like a nail, and out like a gunshot.", p::HOOKAH => "The water talks. For a while nobody else has to.", p::CIGARS => "It tastes of a room full of men deciding something.", _ => "You let it out slowly. It keeps the shape of your lungs for a moment." })
            }
            Verb::Smell => {
                self.enjoy(q);
                self.start(q, 40.0);
                self.hear("breath", at, 0.3);
                let m = self.me();
                m.mood.disgust *= 0.4;
                m.mood.sadness *= 0.9;
                say(if q.kind == p::CENSER { "Resin and old wood. Under it is what it is there to cover." } else { "Orris and something animal. It will be on your hands all day." })
            }
            Verb::Breathe => {
                self.enjoy(q);
                self.start(q, 8.0);
                self.hear("breath", at, 0.5);
                let m = self.me();
                (m.body.air, m.body.nausea) = (1.0, m.body.nausea * 0.4);
                m.body.toxin = (m.body.toxin - 0.10).max(0.0);
                say(if q.kind == p::AIR_BAR { "Pine, says the label. It is what somebody who had never seen one thought pine was." } else { "Your own breath, very loud, and nothing else getting in." })
            }
            Verb::Keep => self.keep_company(q, at),
            Verb::Ring => {
                if q.kind == p::BELL {
                    // it does not matter who rings it, or why: people come out and look
                    self.start(q, 12.0);
                    if let Some(t) = self.soc.land.town_at(q.pos[0] as i32, q.pos[2] as i32).map(|t| t.place) {
                        self.soc.toll(t, PLAYER);
                    } else {
                        self.hear("bell", at, 1.2);
                    }
                    return Then::Nothing;
                }
                self.enjoy(q);
                self.start(q, 3.0);
                self.hear(if q.kind == p::CONCH { "howl" } else { "ding" }, at, 0.9);
                self.noises.push(Noise { at, loud: 22.0, by: PLAYER, dire: false, plea: Plea::None });
                self.summon(at)
            }
            Verb::Dose => {
                let k = self.freshly(q, 12.0 * HOUR);
                if k < 0.5 {
                    return say("Not again so soon. You have to have some left.");
                }
                self.enjoy(q);
                self.start(q, 10.0);
                self.hear("flesh", at, 0.25);
                let m = self.me();
                if q.kind == p::LEECHES {
                    m.body.toxin = (m.body.toxin - 0.3).max(0.0);
                    m.body.ill = (m.body.ill - 0.1).max(0.0);
                    m.body.blood = (m.body.blood - 0.05).max(0.3);
                    return say("They let go when they are done, one after the other, like guests.");
                }
                m.body.blood = (m.body.blood + 0.15).min(1.0);
                m.need.add("water", 0.25);
                m.body.treat(Med::Painkiller, 0.4, None, None);
                say("Cold goes up the inside of your arm. Then it is your temperature.")
            }
            Verb::Use => {
                self.enjoy(q);
                self.hear("metal", at, 0.4);
                Then::Say(format!("You oil the {}, and tighten what has worked loose.", d.name))
            }
            Verb::Look => {
                let k = self.enjoy(q);
                Then::Say(if k > 0.3 { self.closely(q) } else { format!("The {} is still there.", d.name) })
            }
            _ => Then::Nothing,
        }
    }

    // ------------------------------------------------------------- what takes more than a line

    fn gladden(&mut self, at: Vec3, r: f32, v: f32) {
        for a in self.live.iter_mut().flatten().filter(|a| (a.pos - at).length() < r) {
            a.feel("joy", v);
        }
    }
    /// Put out what burns, so many blocks around.
    fn quench(&mut self, at: Vec3, r: i32) -> usize {
        let c = at.floor().as_ivec3();
        let mut n = 0;
        for y in -1..=3 {
            for z in -r..=r {
                for x in -r..=r {
                    let q = (c.x + x, c.y + y, c.z + z);
                    if self.store.get(q.0, q.1, q.2).is_some_and(|s| id(s) == FIRE) {
                        space::put(&self.store, q.0, q.1, q.2, AIR);
                        self.changed(q);
                        n += 1;
                    }
                }
            }
        }
        if n > 0 {
            self.hear("steam", at, 0.9);
        }
        n
    }
    /// Water what is planted near: it is as good as so many more hours of growing.
    fn irrigate(&mut self, at: Vec3, r: f32, hours: f64) -> usize {
        let near = |x: f32, z: f32| (x - at.x).hypot(z - at.z) < r;
        let mut n = 0;
        for (_, s) in self.sown.iter_mut().filter(|(c, _)| near(c.0 as f32 + 0.5, c.2 as f32 + 0.5) && (c.1 as f32 - at.y).abs() < 3.0) {
            s.since -= hours * HOUR;
            n += 1;
        }
        for b in self.beds.iter_mut().filter(|b| near(b.cell.0 as f32 + 0.5, b.cell.1 as f32 + 0.5)) {
            b.since -= hours * HOUR;
            n += 1;
        }
        n
    }
    /// Whoever is close enough, and minded to, comes to see what is wanted.
    fn summon(&mut self, at: Vec3) -> Then {
        let mine = |s: &Stage, i: Id| s.soc.p(i).role == Role::Servant || s.soc.p(i).tie(PLAYER).is_some_and(|t| t.like > 0.05);
        let v: Vec<(f32, Id)> = self.near(at, 18.0).filter(|s| s.kind == Being::Person && !s.down).map(|s| ((s.pos - at).length(), s.id)).filter(|s| mine(self, s.1)).collect();
        let Some((_, id)) = v.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)) else { return Then::Say("You listen for footsteps. There are none that come any nearer.".into()) };
        if let Some(a) = self.get_mut(id) {
            if a.react.is_none() && a.chat.is_none() {
                a.plan.push_front(super::live::Step::Wait(3.0));
                a.plan.push_front(super::live::Step::Near { who: PLAYER, gap: 1.5, pace: super::live::Pace::Brisk });
                a.t = 0.0;
            }
        }
        Then::Say(format!("{} looks up, and comes.", self.soc.p(id).given))
    }

    /// Coins in, something out.
    fn buy(&mut self, q: &Prop, at: Vec3) -> Then {
        let (price, v): (f32, Vec<u16>) = match q.kind {
            p::GACHA => (1.0, [p::LUCKY_COIN, p::KNUCKLEBONES, p::CLOCKWORK_BEETLE, p::HUMBUGS, p::DARUMA, p::TOY, p::TIN_SOLDIERS].map(goods).to_vec()),
            p::DRONE_DOCK => (6.0, vec![BANDAGE, goods(p::TAKEAWAY), goods(p::DATA_SLATE), goods(p::HANDHELD), goods(p::FILTER_MASK), CELL, goods(p::BURGER)]),
            _ => (2.0, [p::SODA, p::BLACK_CAN, p::PASTRY, p::CUP_NOODLES, p::HUMBUGS].map(goods).to_vec()),
        };
        if self.me().coins < price {
            return Then::Say(if price > 1.0 { format!("It wants {price:.0} coins.") } else { "It wants a coin.".into() });
        }
        self.me().coins -= price;
        let i = *self.rng.pick(&v);
        let mut s = Stack::new(i, 1);
        s.make = item::prop_of(i).map(|k| { let (c, t) = props::proper(k, q.culture, q.tier); [c as u32, t as u32, self.rng.next_u64() as u32 >> 1] });
        let n = item::some(1, &s.name());
        self.give(s);
        self.start(q, 6.0);
        self.enjoy(q);
        self.hear("coin", at, 0.5);
        self.hear("thud", at, 0.5);
        Then::Say(match q.kind { p::DRONE_DOCK => format!("Something comes down out of the dark, lets go of {n}, and is gone."), p::GACHA => format!("It rolls out: {n}. Not the one you were after."), _ => format!("It lets {n} fall, from higher than it needed to.") })
    }

    /// What people throw away says a good deal about them.
    fn rummage(&mut self, q: &Prop, at: Vec3) -> Then {
        let fresh = self.freshly(q, 20.0 * HOUR);
        self.start(q, 14.0);
        self.hear("rattle", at, 0.6);
        let m = self.me();
        m.need.add("wash", -0.08);
        m.mood.disgust = (m.mood.disgust + 0.12).min(1.0);
        if !self.onlookers(&[PLAYER]).is_empty() {
            let m = self.me();
            m.mood.shame = (m.mood.shame + 0.2).min(1.0);
        }
        if fresh < 0.8 {
            return Then::Say("You have been through this one already.".into());
        }
        if matches!(q.kind, p::PART_HEAP | p::PART_BLANKET) {
            return Then::Say(self.through_the_heap(q));
        }
        let poor = 4 - q.tier.min(4) as usize;
        let (s, said) = match self.rng.below(9 + poor) {
            0 => (Stack::new(COIN, 1 + q.tier as u16 * 2), "Somebody was careless."),
            1 => (Stack::new(SCRAP, 2), "Something that was mended until there was nothing left to mend."),
            2 => (Stack::new(goods(p::LETTER), 1), "Torn across, and thought better of."),
            3 => (Stack::new(BONE, 2), "Boiled clean. You decide it was mutton."),
            4 => (Stack::new(CLOTH, 1), "A good piece of cloth, if one cuts round the stain."),
            5 => (Stack::new(goods(p::BOTTLE), 1), "There is some left in it. You wonder why."),
            6 => (Stack::new(TAG, 1), "An ear tag. It has been worn. The number is not one of theirs."),
            7 => (Stack::new(goods(p::CRUST), 1), "Hard as a slate, but somebody would eat it. You would."),
            _ => return Then::Say(["Peelings, ash, and hair that does not match anybody who lives here.", "Wet paper. A glove with the fingers cut off, all but one. You put it back.", "Nothing. It is warm at the bottom, though."][self.rng.below(3)].into()),
        };
        self.give(s);
        Then::Say(said.into())
    }

    /// A letter, to whoever one would most like to have it.
    fn post(&mut self, at: Vec3) -> Then {
        let now = self.soc.clock.t;
        let to = self.soc.p(PLAYER).ties.iter().filter(|t| self.soc.p(t.who).alive() && t.who != PLAYER).max_by(|a, b| (a.like + a.love).total_cmp(&(b.like + b.love))).map(|t| t.who);
        let Some(to) = to else { return Then::Say("You cannot think of a single name to put on it.".into()) };
        if self.me().bag.take(goods(p::LETTER), 1) == 0 {
            self.me().bag.take(PAPER_SHEET, 1);
        }
        self.hear("page", at, 0.5);
        self.hear("thud", at, 0.2);
        let place = self.soc.p(to).town;
        self.soc.p_mut(to).remember(Memory { when: now, act: Deed::Kind, by: PLAYER, to, place, feel: 0.35, sure: 1.0, from: 0, note: "a letter".into() });
        let t = self.soc.p_mut(to).tie_mut(PLAYER, now);
        t.like = (t.like + 0.05).min(1.0);
        t.known = (t.known + 0.02).min(1.0);
        let m = self.me();
        for (n, v) in serves(Use::Post) {
            m.need.add(n, v);
        }
        Then::Say(format!("It will be with {} by the morning, if it is not opened on the way.", self.soc.p(to).given))
    }
    /// And whether anybody has thought of the player.
    fn collect(&mut self, q: &Prop, at: Vec3) -> Then {
        self.hear("drawer", at, 0.4);
        self.start(q, 4.0);
        if self.freshly(q, 22.0 * HOUR) < 0.95 {
            return Then::Say("Nothing more today.".into());
        }
        // what has come by post; or else whoever thinks most of them has thought of them
        let town = self.soc.land.town_at(q.pos[0] as i32, q.pos[2] as i32).map(|t| t.place).unwrap_or(self.soc.p(PLAYER).town);
        let mut id = self.soc.letters_for_you(town).next().map(|l| l.id);
        if id.is_none() {
            let from = self.soc.people.iter().skip(2).filter(|a| a.alive()).filter_map(|a| a.tie(PLAYER).map(|t| (t.like + t.love, a.id))).filter(|t| t.0 > 0.12).max_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1);
            id = from.map(|from| self.soc.take_up_pen(from, super::pen::Why::Chat, super::pen::Matter { to: PLAYER, ..Default::default() }, super::post::Spot::Waiting(town), None));
        }
        match id.and_then(|id| self.take_letter(id)) {
            Some(g) => Then::Say(format!("There is a letter for you{}.", if g.hand.is_empty() { ", and nobody has signed it".into() } else { format!(", from {}", g.hand) })),
            None => {
                self.me().need.add("company", -0.02);
                Then::Say("A card saying that somebody was here to read the meter. You have no meter.".into())
            }
        }
    }

    /// Clothes off a stand and onto oneself, or into the bag.
    fn try_on(&mut self, q: &Prop, at: Vec3) -> Then {
        self.enjoy(q);
        self.hear("cloth", at, 0.5);
        if q.kind == p::WIG_STAND {
            self.start(q, 60.0);
            let m = self.me();
            m.mood.pride = (m.mood.pride + 0.15).min(1.0);
            return Then::Say("You are somebody else for as long as it itches.".into());
        }
        let Some(def) = garment_on(q) else { return Then::Nothing };
        let owner = self.whose(q);
        let mut r = crate::rng::Rng::new(q.seed as u64);
        let mut s = Stack::garment(Garment::make(def, 5 - q.tier.min(4), &mut r));
        s.owner = owner;
        let (worth, name) = (s.value(), s.name());
        self.refill(q, 0.0);
        self.give(s);
        if owner != 0 {
            self.caught(owner, worth);
        }
        Then::Say(format!("{}. It is still warm from the light.", capital(&item::some(1, &name))))
    }

    /// Work that wants doing.
    fn work_at(&mut self, q: &Prop, at: Vec3) -> Then {
        let fresh = self.enjoy(q);
        self.start(q, 9.0);
        self.hear(sound_of(q.kind), at, 0.5);
        self.me().need.add("sleep", -0.01);
        let me = self.you.pos;
        Then::Say(match q.kind {
            p::BROOM => {
                // whatever lies about is swept together
                let v: Vec<u32> = self.things.iter().filter(|t| (t.pos - me).length() < 5.0 && t.stack.lump.is_none()).map(|t| t.id).collect();
                let n = v.len();
                v.into_iter().for_each(|i| self.pick_up(i));
                if n > 0 { format!("You sweep up, and find {n} thing{} worth keeping.", if n == 1 { "" } else { "s" }) } else { "You sweep. It comes to rather more hair than you would expect.".into() }
            }
            p::SCUTTLE => {
                if let Some(f) = self.find_prop(q.pos.into(), 7.0, |x| matches!(x.def().what, Use::Warm(_)) && x.fill <= 0.5) {
                    self.refill(&f, 1.0);
                    return Then::Say(format!("You see to the {}. It catches.", f.def().name));
                }
                if fresh >= 1.0 {
                    self.give(Stack::new(COAL, 1));
                    "The fire wants for nothing. You keep a piece back.".into()
                } else {
                    "The fire wants for nothing.".into()
                }
            }
            p::SPINNING => {
                if self.me().bag.take(WOOL, 1) > 0 {
                    self.give(Stack::new(THREAD, 2));
                    "The wool goes in as a cloud and comes out as a line.".into()
                } else {
                    "There is a hank on it already. You give it an hour's turn, and it does not get any longer.".into()
                }
            }
            p::MENDING => {
                let m = self.me();
                match m.wear.items.iter_mut().filter(|g| g.quality > 1).max_by_key(|g| g.quality) {
                    Some(g) if fresh >= 0.6 => {
                        g.quality -= 1;
                        format!("You mend your {}. The stitches are small and very even; you did not know you could.", g.label())
                    }
                    _ => "You darn somebody's sock, round a hole the shape of somebody's heel.".into(),
                }
            }
            p::NET => {
                if fresh >= 1.0 {
                    self.give(Stack::new(goods(p::FISH), 1));
                    "You find the hole, and close it. Somebody missed one, in the corner. It is still looking.".into()
                } else {
                    "Knot after knot. The sea will undo them all.".into()
                }
            }
            p::BUTTER_CHURN => {
                self.me().need.add("food", 0.06);
                "It thickens all at once, like a mood. You lick the dasher.".into()
            }
            _ => "That is one thing done.".into(),
        })
    }

    /// Something alive, or that behaves as if it were.
    fn keep_company(&mut self, q: &Prop, at: Vec3) -> Then {
        let k = self.enjoy(q);
        self.hear("bubbles", at, 0.3);
        self.start(q, 8.0);
        Then::Say(match q.kind {
            p::BEE_SKEP if k >= 1.0 => {
                self.give(Stack::new(HONEY, 1));
                let (mut r, m) = (self.rng.fork("bees"), self.me());
                m.hurt(Part::HandL, How::Point, 2.0, 0.0, &mut r);
                "You take one comb. They take one of you.".into()
            }
            p::BEE_SKEP => "They hum on one note. When you hum with them, they change it.".into(),
            p::HOLO_KOI => "They come up to be fed. There is nothing of them to feed, and they know the hour.".into(),
            _ => "They come to the glass, all together, and look at your mouth.".into(),
        })
    }

    /// A sitting at a time: lines, a sky, the rest of it; and at the end it is a picture.
    fn paint(&mut self, q: &Prop, at: Vec3) -> Then {
        if self.freshly(q, 0.5 * HOUR) < 0.6 {
            return Then::Say("The paint wants to dry first.".into());
        }
        self.had.remove(&q.id);
        self.enjoy(q);
        self.hear("scribble", at, 0.4);
        let next = q.fill - 0.35;
        if next > 0.0 {
            self.refill(q, next);
            return Then::Say(if next > 0.5 { "A line where the land will be." } else { "The sky goes on. It is not the colour you mixed." }.into());
        }
        let k = self.me().skill(Skill::Art);
        let mut s = Stack::new(goods(p::PAINTING), 1);
        s.q = (4.0 - k * 3.0).round().clamp(1.0, 5.0) as u8;
        s.make = Some([self.soc.p(PLAYER).culture as u32, (1.0 + k * 3.4) as u32, q.seed.wrapping_mul(31) ^ self.soc.clock.t as u32 | 1]);
        self.give(s);
        self.refill(q, 1.0);
        let m = self.me();
        m.mood.pride = (m.mood.pride + 0.3).min(1.0);
        Then::Say("It is finished. There is somebody in it whom you do not remember putting there.".into())
    }

    // ------------------------------------------------------------- blows

    /// Is a blow at it what the thing is there for? A punchbag takes it, even from somebody who stands too far off to learn anything by it, and
    /// a cone goes down the street with it: that is not work done on breaking it (`holds_out`).
    pub fn absorbs(&self, a: &Aim) -> bool {
        let Aim::Prop { prop: q, dist, .. } = a else { return false };
        match q.def().what { Use::Train(_) => true, Use::Kick => *dist <= 3.0 && q.fill > 0.5, _ => false }
    }
    /// A fist, a boot or whatever is in the hand lands on a thing.
    pub fn knock(&mut self, a: &Aim) -> Then {
        let Aim::Prop { prop: q, dist, at } = a else { return Then::Nothing };
        if *dist > 3.0 || q.kind == p::BLOSSOM {
            return Then::Nothing;
        }
        let (d, at, owner) = (q.def(), *at, self.whose(q));
        let col = ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5);
        self.noises.push(Noise { at, loud: 9.0, by: PLAYER, dire: false, plea: Plea::None });
        if d.tags.contains(&"odd") {
            // it was never only a lamp
            let dir = (self.you.eye - at).normalize_or(Vec3::Y);
            self.events.push(Event::Blood { at, dir, amount: 0.5 });
            self.hear("flesh", at, 0.8);
            let m = self.me();
            m.mood.fear = (m.mood.fear + 0.25).min(1.0);
            if self.rng.chance(0.4) {
                self.lift_prop(q.id, col.0, col.1);
                self.hear("scream", at, 0.5);
                let of = if self.rng.chance(0.5) { AMBER } else { MARROW };
                self.drop_at(Stack::new(of, 1), at, Vec3::Y * 2.0);
                return Then::Say("It comes off the wall with a sound like a tooth. Behind it there is a small wet hole, closing.".into());
            }
            self.start(q, 6.0);
            return Then::Say("It bleeds. What comes out is amber, and as warm as you are.".into());
        }
        match d.what {
            Use::Train(_) => return self.handle(Verb::Train, q),
            Use::Kick if q.fill > 0.5 => return self.handle(Verb::Kick, q),
            _ => {}
        }
        if props::brittle(q.kind) {
            let Some(q) = self.lift_prop(q.id, col.0, col.1) else { return Then::Nothing };
            self.hear("glass", at, 0.9);
            self.events.push(Event::Spark { at });
            if matches!(d.what, Use::Drink(..)) && q.fill > 0.1 {
                self.hear("splash", at, 0.3);
            }
            let bare = self.stack_in_hand().is_none_or(|s| !matches!(s.def().kind, What::Use(_) | What::Weapon(_)));
            let mirror = matches!(d.what, Use::Groom(_));
            let (mut r, m) = (self.rng.fork("shards"), self.me());
            m.mood.anger *= 0.8;
            if mirror {
                m.mood.fear = (m.mood.fear + 0.08).min(1.0);
            }
            let cut = bare && r.chance(0.3);
            if cut {
                m.hurt(Part::HandR, How::Edge, 7.0, 0.0, &mut r);
                self.events.push(Event::Hurt { part: Part::HandR, force: 0.25, how: How::Edge });
            }
            if owner != 0 {
                self.caught(owner, d.value);
            }
            let n = q.called();
            return Then::Say(if cut { format!("The {n} goes to pieces, and one of them is in your hand.") } else if mirror { "Every piece of it still has you in it.".into() } else { format!("The {n} goes to pieces.") });
        }
        if d.carry {
            // off the table and across the room, and what was in it with it
            let kept = self.emptied(q);
            if let Some(q) = self.lift_prop(q.id, col.0, col.1) {
                let mut s = self.bagged(&q);
                self.bind_text(&mut s, &q);
                s.owner = owner;
                let v = self.you.look * 2.6 + Vec3::Y * 1.6;
                self.drop_at(s, at + Vec3::Y * 0.1, v);
                for s in kept {
                    self.drop_at(s, at, Vec3::Y * 1.2);
                }
                self.hear("knock", at, 0.5);
            }
            return Then::Nothing;
        }
        self.hear(match d.what { Use::Cook(_) | Use::Vend | Use::Spout => "metal", Use::Sit(_) | Use::Sleep(_) | Use::Launder => "cloth", _ if d.size[1] < 2.0 => "thud", _ => "wood" }, at, 0.7);
        if matches!(d.what, Use::Vend) && q.kind == p::VENDING && self.rng.chance(0.12) {
            self.hear("thud", at, 0.6);
            self.give(Stack::new(goods(p::SODA), 1));
            return Then::Say("Something falls that nobody paid for.".into());
        }
        self.me().mood.anger *= 0.9;
        Then::Nothing
    }

    // ------------------------------------------------------------- out of the hand

    /// Where a small thing would come to stand if it were let go of here.
    fn landing(&self, a: &Aim, k: u16) -> Option<Vec3> {
        let d = &props::DEFS[k as usize];
        let r = d.size[0].min(d.size[2]) / 64.0;
        match a {
            Aim::Prop { prop, dist, at } if *dist < 3.4 => rest_on(prop, *at, r).or_else(|| {
                // beside what already stands there, on the nearer side
                let q = &**prop;
                let to = Vec3::new(self.you.pos.x - q.pos[0], 0.0, self.you.pos.z - q.pos[2]).normalize_or(Vec3::X);
                let by = Vec3::from(q.pos) + to * (q.def().size[0].max(q.def().size[2]) / 64.0 + r + 0.02);
                let t = self.find_prop(q.pos.into(), 1.6, |t| rest_on(t, by, r).is_some_and(|s| (s.y - q.pos[1]).abs() < 0.06))?;
                q.def().carry.then(|| rest_on(&t, by, r)).flatten()
            }),
            Aim::Block { at, normal, dist, .. } if normal.y > 0.5 && *dist < 4.6 => Some(Vec3::new((at.x * 8.0).round() / 8.0, at.y, (at.z * 8.0).round() / 8.0)),
            _ => None,
        }
    }

    /// The spot where what is in the hand would be set down, if it would be: food goes in the
    /// mouth, unless there is a table under it, or one stoops to the floor.
    fn put_where(&self, a: &Aim, s: &Stack, k: u16) -> Option<Vec3> {
        let food = matches!(s.def().kind, What::Food { .. });
        let floor = matches!(a, Aim::Block { .. });
        self.landing(a, k).filter(|_| !food || !floor || self.you.crouch || s.drained())
    }
    /// What `by_hand` would do just now, in a word or two.
    pub fn hand_does(&self, a: &Aim) -> Option<&'static str> {
        if let Some(t) = self.head_does(self.you.slot, a) {
            return Some(t);
        }
        let s = self.stack_in_hand()?;
        let food = matches!(s.def().kind, What::Food { .. });
        if !food && s.def().kind != What::Goods {
            return None;
        }
        let Some(k) = item::prop_of(s.id) else { return Some("Eat") };
        if self.put_where(a, s, k).is_some() {
            return Some("Put it down");
        }
        let d = &props::DEFS[k as usize];
        if food {
            return (!s.drained()).then_some(if matches!(d.what, Use::Drink(..)) { "Drink" } else { "Eat" });
        }
        if !d.carry {
            return None;
        }
        let q = self.unbagged(s, self.you.pos, 0.0)?;
        self.uses(&q).first().filter(|v| !waits(**v)).map(|v| v.text())
    }

    /// Use what is in a slot: set it down where one is looking, or eat, drink, read, play, light
    /// or put it on. Nothing for what is not goods or food; those have ways of their own.
    pub fn by_hand(&mut self, slot: usize, a: &Aim, turn: f32) -> Option<Then> {
        if let Some(t) = self.heads_by_hand(slot, a) {
            return Some(t);
        }
        let s = self.soc.p(PLAYER).bag.slots.get(slot)?.clone()?;
        if s.id == VOICE_BOX {
            return Some(self.says_its_piece(&s));
        }
        let food = matches!(s.def().kind, What::Food { .. });
        if !food && s.def().kind != What::Goods {
            return None;
        }
        let Some(k) = item::prop_of(s.id) else { return self.consume(slot).map(Then::Say) };
        let d = &props::DEFS[k as usize];
        if let Some(at) = self.put_where(a, &s, k) {
            let yaw = (turn / 0.2618).round() * 0.2618;
            let Some(mut q) = self.unbagged(&s, at, yaw) else { return Some(Then::Nothing) };
            // (what is stolen is still stolen when it stands on somebody's shelf)
            q.owner = PLAYER;
            self.unbind_text(&s, &mut q);
            if self.stand_prop(q) {
                self.take_from(slot);
                self.hear(if props::brittle(k) { "tick" } else { "knock" }, at, 0.35);
            }
            return Some(Then::Nothing);
        }
        if food {
            return self.consume(slot).map(Then::Say);
        }
        if !d.carry {
            return Some(Then::Say(format!("The {} wants a floor to stand on.", d.name)));
        }
        let mut q = self.unbagged(&s, self.you.pos + Vec3::Y * 1.1, 0.0)?;
        q.id = u32::MAX - s.id as u32;
        // what is written on this one in particular
        if let (Use::Read(_), Some(t)) = (d.what, &s.text) {
            self.enjoy(&q);
            self.hear("page", q.pos.into(), 0.4);
            let (title, text) = t.split_once('\n').unwrap_or(("", t));
            return Some(self.open_words(k, title, text.trim_start_matches('\n')));
        }
        let v = self.uses(&q);
        let verb = *v.first()?;
        if verb == Verb::Read {
            // from now on it says this, wherever it is read
            let mut one = s.clone();
            self.bind_text(&mut one, &q);
            if let Some(Some(x)) = self.me().bag.slots.get_mut(slot) {
                x.text = one.text;
            }
        }
        let t = match verb {
            v if waits(v) => Then::Say(format!("Put the {} down first.", d.name)),
            Verb::Store => self.unpack(slot, &s),
            _ => self.handle(verb, &q),
        };
        // a cigar is a cigar once
        if q.kind == p::CIGARS && verb == Verb::Smoke {
            self.take_from(slot);
        }
        Some(t)
    }
    pub fn take_from(&mut self, slot: usize) {
        let b = &mut self.me().bag.slots[slot];
        match b {
            Some(s) if s.n > 1 => s.n -= 1,
            _ => *b = None,
        }
    }
    /// A sack is what is in it.
    fn unpack(&mut self, slot: usize, s: &Stack) -> Then {
        let v = match item::prop_of(s.id) { Some(p::SACK) => Stack::new(GRAIN, 8), Some(p::WOOL_BALE) => Stack::new(CLOTH, 3), _ => return Then::Say("There is nothing in it but the shape of what was.".into()) };
        self.take_from(slot);
        self.hear("cloth", self.you.eye, 0.5);
        let n = item::some(v.n, &v.name());
        self.give(v);
        Then::Say(format!("You open it: {n}."))
    }

    /// Is the player somewhere nobody would look?
    pub(super) fn hidden(&self) -> bool {
        self.nook.is_some_and(|(k, at)| matches!(props::DEFS[k as usize].what, Use::Hide) && (self.you.pos - at).length() < 0.9)
    }
    /// Sitting down is worth as much as what one sits on.
    pub(super) fn settle_in(&mut self, hours: f32) {
        let Some((k, at)) = self.nook else { return };
        if (self.you.pos - at).length() > 1.2 {
            self.nook = None;
            return;
        }
        if let Use::Sit(v) | Use::Sleep(v) = props::DEFS[k as usize].what {
            self.me().need.add("comfort", v * 0.5 * hours);
        }
    }
}

/// The point on top of something nearest to where one means, clear of the edge by `r`.
pub fn rest_on(t: &Prop, near: Vec3, r: f32) -> Option<Vec3> {
    let (h, b) = props::top(t.kind, t.culture, t.tier)?;
    let q = glam::Quat::from_rotation_y(t.yaw);
    let l = q.inverse() * (near - Vec3::from(t.pos));
    let fit = |v: f32, lo: f32, hi: f32| if hi - lo < 2.0 * r { (lo + hi) * 0.5 } else { v.clamp(lo + r, hi - r) };
    Some(Vec3::from(t.pos) + q * Vec3::new(fit(l.x, b[0], b[2]), h, fit(l.z, b[1], b[3])))
}

/// What cannot be done with a thing for as long as one is holding it.
fn waits(v: Verb) -> bool {
    matches!(v, Verb::Take | Verb::Steal | Verb::Sit | Verb::Sleep | Verb::Kindle | Verb::Douse | Verb::SwitchOn | Verb::SwitchOff | Verb::Cook | Verb::Kick | Verb::Brew | Verb::Hang | Verb::Wipe | Verb::Serve | Verb::Rinse)
}

/// Would one throw it away without a thought?
fn rubbish(s: &Stack) -> bool {
    matches!(s.def().kind, What::Goods | What::Material | What::Food { .. })
}

pub(super) fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// The tune an instrument has in it.
pub(super) fn tune_of(k: u16) -> &'static str {
    match k {
        p::PIANO => "piano",
        p::HARPSICHORD => "harpsichord",
        p::GUITAR => "guitar",
        p::OUD => "oud",
        p::KOTO => "koto",
        p::FIDDLE => "fiddle",
        p::DRUM => "drum",
        p::HARP => "harp",
        p::FLUTE_BAMBOO => "flute",
        p::MOUTH_ORGAN | p::SQUEEZEBOX => "squeezebox",
        p::POSITIVE_ORGAN | p::CALLIOPE | p::BARREL_ORGAN => "organ",
        p::MUSIC_BOX | p::SONGBIRD => "musicbox",
        p::SYNTH | p::DECKS => "synth",
        p::RADIO | p::JUKEBOX | p::SPEAKER | p::GRAMOPHONE => "radio",
        p::ARCADE => "arcade",
        _ => "play",
    }
}

/// The garment on a stand: always the same one.
pub(super) fn garment_on(q: &Prop) -> Option<u16> {
    let named = |n: &str| wardrobe::DEFS.iter().position(|d| d.id == n).map(|i| i as u16);
    match q.kind {
        p::CLOGS => return named("geta"),
        p::SANDAL_RACK => return named("sandals"),
        p::SNOW_CLOAK => return named("cloak"),
        p::OILSKINS => return named("longcoat"),
        p::PLAGUE_MASK => return named("clothmask"),
        _ => {}
    }
    const OF: [&str; 9] = ["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu"];
    let own = OF.get(q.culture as usize)?;
    let cap = [14.0, 30.0, 60.0, 140.0, 1e9][q.tier.min(4) as usize];
    let mut v: Vec<(f32, u16)> = wardrobe::DEFS.iter().enumerate().filter(|(_, d)| matches!(d.slot, Slot::OuterTop | Slot::Jacket) && d.tags.contains(own) && d.price <= cap).map(|(i, d)| (d.price, i as u16)).collect();
    // the better half of what they could afford
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.truncate(v.len().div_ceil(2));
    (!v.is_empty()).then(|| v[q.seed as usize % v.len()].1)
}

#[cfg(test)]
pub mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::world::props::DEFS;

    /// An empty floor, and the player standing on it with a bag.
    pub fn room() -> Stage {
        let mut st = Stage::new(world(5), floor());
        let t = st.soc.clock.t;
        let m = st.me();
        (m.died, m.born, m.bag) = (None, t - 30.0 * 48.0 * 1440.0, Bag::sized(BAG));
        (st.you.here, st.you.pos, st.you.eye) = (true, Vec3::new(4.5, 64.0, 4.5), Vec3::new(4.5, 65.6, 4.5));
        st
    }
    pub fn stand(st: &mut Stage, k: u16, at: Vec3, fill: f32) -> Prop {
        let (c, t) = props::proper(k, 0, 2);
        st.stand_prop(Prop { id: 0, kind: k, pos: at.into(), yaw: 0.0, culture: c, tier: t, seed: 9, fill, owner: 0 });
        now(st, at)
    }
    /// The last thing that was stood there, as it is now.
    pub fn now(st: &Stage, at: Vec3) -> Prop {
        st.about(at, 3.0, 3.0, |_| true).into_iter().min_by(|a, b| (Vec3::from(a.pos) - at).length().total_cmp(&(Vec3::from(b.pos) - at).length())).expect("something")
    }
    pub fn aim(q: &Prop) -> Aim {
        Aim::Prop { at: Vec3::from(q.pos) + Vec3::Y * 0.1, prop: Box::new(q.clone()), dist: 1.0 }
    }
    pub fn clear(st: &mut Stage) {
        for x in -1..=1 {
            for z in -1..=1 {
                st.store.col(x, z).expect("floor").write().props.clear();
            }
        }
        st.things.clear();
        st.going.clear();
        st.had.clear();
        st.nook = None;
    }

    /// There is no thing that nothing can be done with, and nothing one can do is for show.
    #[test]
    fn every_thing_does_something_for_whoever_has_it() {
        let mut st = room();
        let at = Vec3::new(4.5, 64.0, 3.5);
        let state = |st: &Stage| {
            let q = st.soc.p(PLAYER);
            (q.need.list(), q.mood.list(), q.body.clone(), q.bag.slots.clone(), q.coins, st.about(Vec3::new(4.5, 64.0, 3.5), 9.0, 4.0, |_| true), st.things.len())
        };
        let (mut words, mut idle) = (std::collections::BTreeMap::<&str, usize>::new(), vec![]);
        // (what has wheels or floats is not furniture: `drive`)
        for (k, d) in DEFS.iter().enumerate().filter(|k| !crate::life::drive::fleet::is_vehicle(k.0 as u16)) {
            for fill in [1.0, 0.0] {
                let mut n = 1;
                let mut i = 0;
                while i < n {
                    clear(&mut st);
                    let m = st.me();
                    (m.need, m.coins) = (Needs { food: 0.4, water: 0.4, sleep: 0.4, relief: 0.4, wash: 0.4, company: 0.4, fun: 0.4, comfort: 0.4, safety: 0.4, purpose: 0.4 }, 50.0);
                    m.bag = Bag::sized(BAG);
                    let q = stand(&mut st, k as u16, at, fill);
                    if fill < 1.0 {
                        // there is water, and the coat that belongs on the stand
                        stand(&mut st, p::BASIN, at + Vec3::X * 2.6, 1.0);
                        if let (Use::Dress, Some(g)) = (d.what, garment_on(&q)) {
                            let g = Garment::make(g, 1, &mut st.rng);
                            st.give(Stack::garment(g));
                        }
                    }
                    let a = aim(&q);
                    let v = st.verbs(&a);
                    assert!(!v.is_empty(), "there is nothing to be done with the {}", d.name);
                    assert!(v.iter().all(|v| !v.text().is_empty()));
                    n = v.len();
                    let was = state(&st);
                    let t = st.enact(v[i], &a);
                    // (what is a place for somebody says that there is nobody in it, and that is all one gets out of it: `porter`)
                    let more = !matches!(t, Then::Nothing | Then::Say(_)) || matches!(&t, Then::Say(w) if !w.is_empty() && crate::world::berths::sockets(k as u16) > 0);
                    if !more && was == state(&st) {
                        idle.push(format!("{} ({:?} at {fill})", d.name, v[i]));
                    }
                    if i == 0 {
                        *words.entry(v[0].text()).or_default() += 1;
                    }
                    i += 1;
                }
            }
        }
        eprintln!("{} things; first of what one does with them: {}", DEFS.len(), words.iter().map(|(w, n)| format!("{w} {n}")).collect::<Vec<_>>().join(", "));
        assert!(idle.is_empty(), "nothing comes of it: {}", idle.join(", "));
    }

    /// A coffee on a table: picked up, set down again somewhere else, drunk in two swallows,
    /// washed, drunk from again, and thrown at the wall in the end.
    #[test]
    fn a_cup_of_coffee() {
        let mut st = room();
        let table = stand(&mut st, p::TABLE, Vec3::new(4.5, 64.0, 3.2), 1.0);
        let (h, _) = props::top(p::TABLE, table.culture, table.tier).expect("a table has a top");
        let mug = stand(&mut st, p::MUG, Vec3::new(4.3, 64.0 + h, 3.3), 1.0);
        assert_eq!(st.verbs(&aim(&mug)), [Verb::Drink, Verb::Take]);
        // off the table and into the bag
        st.enact(Verb::Take, &aim(&mug));
        assert!(st.about(Vec3::from(mug.pos), 2.0, 2.0, |q| q.kind == p::MUG).is_empty());
        let slot = st.me().bag.find(|s| s.id == goods(p::MUG)).expect("a mug in the bag");
        // and down again, where one looks, whole and standing on the table
        st.by_hand(slot, &Aim::Prop { at: Vec3::new(4.8, 64.0 + h, 3.0), prop: Box::new(table.clone()), dist: 1.4 }, 0.3);
        let q = st.about(table.pos.into(), 2.0, 2.0, |q| q.kind == p::MUG).pop().expect("on the table");
        assert!((q.pos[1] - 64.0 - h).abs() < 0.01 && (q.pos[0] - 4.8).abs() < 0.05 && (q.pos[2] - 3.0).abs() < 0.05, "{:?}", q.pos);
        assert_eq!((q.fill, q.culture, q.tier), (1.0, mug.culture, mug.tier));
        // drunk
        (st.me().need.water, st.me().need.sleep) = (0.3, 0.3);
        st.enact(Verb::Drink, &aim(&q));
        assert!(st.me().need.water > 0.4 && st.me().need.sleep > 0.35);
        assert_eq!(now(&st, Vec3::from(q.pos)).fill, 0.5);
        st.enact(Verb::Drink, &aim(&now(&st, Vec3::from(q.pos))));
        let q = now(&st, Vec3::from(q.pos));
        assert_eq!((q.fill, q.called().as_str()), (0.0, "empty mug"));
        // it cannot be washed without water; and with it, it can
        assert_eq!(st.verbs(&aim(&q))[0], Verb::Rinse);
        st.enact(Verb::Rinse, &aim(&q));
        assert_eq!(now(&st, Vec3::from(q.pos)).fill, 0.0);
        stand(&mut st, p::BASIN, Vec3::new(6.5, 64.0, 3.2), 1.0);
        st.enact(Verb::Rinse, &aim(&q));
        let q = now(&st, Vec3::from(q.pos));
        assert_eq!(q.fill, CLEAN);
        // an empty cup in the bag gives nobody a drink
        st.enact(Verb::Take, &aim(&q));
        let slot = st.me().bag.find(|s| s.id == goods(p::MUG)).expect("a mug in the bag");
        let was = st.me().need.water;
        assert!(st.consume(slot).expect("a word about it").contains("nothing left"));
        assert_eq!(st.me().need.water, was);
        st.by_hand(slot, &Aim::Prop { at: Vec3::new(4.8, 64.0 + h, 3.0), prop: Box::new(table.clone()), dist: 1.4 }, 0.3);
        // and broken it is gone
        let q = st.about(table.pos.into(), 2.0, 2.0, |q| q.kind == p::MUG).pop().expect("on the table");
        st.events.clear();
        st.knock(&aim(&q));
        assert!(st.about(table.pos.into(), 2.0, 2.0, |q| q.kind == p::MUG).is_empty());
        assert!(st.events.iter().any(|e| matches!(e, Event::Sound { name: "glass", .. })));
        // a second one, from the hand: half, the rest, and an empty mug
        st.give(Stack::new(goods(p::MUG), 1));
        let slot = st.me().bag.find(|s| s.id == goods(p::MUG)).expect("a mug");
        for left in [50, 0] {
            st.by_hand(slot, &Aim::None, 0.0);
            assert_eq!(st.me().bag.slots[slot].as_ref().map(|s| s.data), Some(left));
        }
    }

    #[test]
    fn bread_book_lamp_chair_pipe_and_fiddle() {
        let mut st = room();
        let at = Vec3::new(4.5, 64.0, 3.4);
        // eaten up, and nothing left; what came on a plate leaves the plate, to be washed
        let q = stand(&mut st, p::BREAD, at, 1.0);
        st.me().need.food = 0.2;
        for _ in 0..2 {
            let q = now(&st, q.pos.into());
            st.enact(Verb::Eat, &aim(&q));
        }
        assert!(st.me().need.food > 0.5 && st.about(at, 2.0, 2.0, |_| true).is_empty());
        let q = stand(&mut st, p::MEAL, at, 0.5);
        st.enact(Verb::Eat, &aim(&q));
        let q = now(&st, at);
        assert!(matches!(q.def().what, Use::Dish) && st.verbs(&aim(&q))[0] == Verb::Rinse, "{}", q.def().name);
        clear(&mut st);
        // a book opens, in the hand too, and says the same there
        let q = stand(&mut st, p::BOOK, at, 1.0);
        let Then::OpenBook { title, text, .. } = st.enact(Verb::Read, &aim(&q)) else { panic!("a book is for reading") };
        assert!(text.len() > 20);
        st.enact(Verb::Take, &aim(&q));
        let slot = st.me().bag.find(|s| s.id == goods(p::BOOK)).expect("the book");
        assert!(matches!(st.by_hand(slot, &Aim::None, 0.0), Some(Then::OpenBook { title: t, text: x, .. }) if t == title && x == text));
        clear(&mut st);
        // a lamp goes out, stays out, and is lit again
        let q = stand(&mut st, p::LAMP_TABLE, at, 1.0);
        st.enact(st.verbs(&aim(&q))[0], &aim(&q));
        assert_eq!(now(&st, at).fill, 0.0);
        let q = now(&st, at);
        st.enact(st.verbs(&aim(&q))[0], &aim(&q));
        assert_eq!(now(&st, at).fill, 1.0);
        clear(&mut st);
        // one sits at the height of the seat, and is the better for it by the hour
        let q = stand(&mut st, p::ARMCHAIR, at, 1.0);
        let Then::SitAt { at: s, h, .. } = st.enact(Verb::Sit, &aim(&q)) else { panic!("a chair is for sitting in") };
        assert!((0.3..0.7).contains(&h));
        (st.you.pos, st.me().need.comfort) = (s, 0.3);
        let mut plain = room();
        plain.me().need.comfort = 0.3;
        for s in [&mut st, &mut plain] {
            s.soc.pace = 6.0;
            for _ in 0..12 {
                s.keep_you(1.0);
            }
        }
        assert!(st.me().need.comfort > plain.me().need.comfort + 0.03, "{} {}", st.soc.p(PLAYER).need.comfort, plain.soc.p(PLAYER).need.comfort);
        clear(&mut st);
        // smoked
        let q = stand(&mut st, p::CLAY_PIPE, at, 1.0);
        (st.me().need.comfort, st.me().mood.fear) = (0.3, 0.8);
        st.enact(Verb::Smoke, &aim(&q));
        assert!(st.me().need.comfort > 0.33 && st.me().mood.fear < 0.7);
        clear(&mut st);
        // played: a tune of its own, and one gets better at it
        let q = stand(&mut st, p::FIDDLE, at, 1.0);
        let was = st.me().skill(Skill::Art);
        assert_eq!(st.enact(Verb::Play, &aim(&q)), Then::Tune("fiddle"));
        assert!(st.me().skill(Skill::Art) > was);
    }

    /// What is there to be hit takes a blow, and a cone that stands flies from it; anything else is the worse for it.
    #[test]
    fn a_blow_can_be_practice() {
        let mut st = room();
        let at = Vec3::new(4.5, 64.0, 3.4);
        for (k, fill, takes) in [(p::PUNCHBAG, 1.0, true), (p::TARGET, 1.0, true), (p::CONE, 1.0, true), (p::CONE, 0.0, false), (p::WARDROBE, 1.0, false), (p::MUG, 1.0, false)] {
            let q = stand(&mut st, k, at, fill);
            assert_eq!(st.absorbs(&aim(&q)), takes, "{}", q.def().name);
            // (from there nobody kicks anything)
            let far = Aim::Prop { at, prop: Box::new(q.clone()), dist: 3.4 };
            assert_eq!(st.absorbs(&far), takes && k != p::CONE, "{} from far off", q.def().name);
            clear(&mut st);
        }
    }

    /// Whatever is set going looks it, and stops by itself, and is at rest when the world is put away.
    #[test]
    fn what_is_going_stops() {
        let mut st = room();
        let at = Vec3::new(4.5, 64.0, 3.4);
        let q = stand(&mut st, p::DRESSER, at, 1.0);
        assert!(matches!(st.enact(Verb::Store, &aim(&q)), Then::OpenBox(_)));
        assert_eq!(now(&st, at).fill, GOING);
        assert_eq!(now(&st, at).at_rest().fill, 1.0);
        let open = props::still(q.kind, q.culture, q.tier, q.seed, GOING);
        assert_ne!(open.len(), props::still(q.kind, q.culture, q.tier, q.seed, 1.0).len(), "one sees that it is open");
        st.wind_down();
        assert_eq!(now(&st, at).fill, GOING);
        st.time += 60.0;
        st.wind_down();
        assert_eq!(now(&st, at).fill, 1.0);
        // tables are laid and cleared
        clear(&mut st);
        let t = stand(&mut st, p::TABLE, at, 1.0);
        let (h, _) = props::top(p::TABLE, t.culture, t.tier).expect("a top");
        for x in [-0.2, 0.2] {
            st.stand_prop(Prop { id: 0, kind: p::MUG, pos: [at.x + x, 64.0 + h, at.z], fill: 0.0, ..t.clone() });
        }
        assert_eq!(st.verbs(&aim(&t))[0], Verb::Clear);
        st.enact(Verb::Clear, &aim(&t));
        assert_eq!(st.me().bag.count(goods(p::MUG)), 2);
        assert_ne!(st.verbs(&aim(&t))[0], Verb::Clear);
        // and wash up with them in the bag
        let b = stand(&mut st, p::SINK, at + Vec3::X * 2.0, 1.0);
        st.enact(Verb::Wash, &aim(&b));
        assert!(st.me().bag.iter().filter(|s| s.id == goods(p::MUG)).all(|s| s.data == WASHED));
    }

    /// Whatever comes out of somebody's house is theirs, whoever carries it; and what is one's
    /// own can be picked up again in anybody's.
    #[test]
    fn theft_is_theft() {
        let mut st = room();
        // somebody's home, and a floor in it
        let (l, at) = st.soc.land.towns.iter().enumerate().find_map(|(ti, t)| t.lots.iter().enumerate().find_map(|(li, l)| { let k = (ti as u16, li as u16); let f = st.soc.lots.get(&k)?; (crate::civ::arch::ARCHES[l.order.arch as usize].cat == crate::civ::arch::Cat::Home && f.owner > 1).then_some((k, Vec3::new((l.stand.x + l.stand.w / 2) as f32 + 0.5, 64.0, (l.stand.z + l.stand.d / 2) as f32 + 0.5))) })).expect("a home");
        let mut c = crate::world::chunk::Column::empty((at.x as i32) >> 5, (at.z as i32) >> 5);
        for i in 0..1024 {
            c.set(i & 31, 63, i >> 5, STONE);
        }
        c.rebuild_top();
        st.store.insert(c);
        let owner = st.soc.lots[&l].owner;
        let q = stand(&mut st, p::GOBLET, at, 1.0);
        assert_eq!(st.whose(&q), owner);
        assert_eq!(st.verbs(&aim(&q)), [Verb::Drink, Verb::Steal]);
        // somebody is looking
        let id = (20..4000).find(|i| st.soc.p(*i).adult(&st.soc.clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made() && *i != owner).expect("somebody");
        let mut a = super::super::live::Live::new(id, at + Vec3::X * 2.0, 0.0, 1.6, 3);
        a.seen.push(super::super::live::Seen { id: PLAYER, at, sure: 1.0, clear: 1.0, t: 0.0 });
        st.live.push(Some(Box::new(a)));
        st.at.insert(id, st.live.len() - 1);
        st.events.clear();
        st.enact(Verb::Steal, &aim(&q));
        assert!(st.events.iter().any(|e| matches!(e, Event::Toast(_, t) if t.contains("saw that"))));
        let s = st.me().bag.iter().find(|s| s.id == goods(p::GOBLET)).cloned().expect("in the bag");
        assert_eq!(s.owner, owner);
        // it is as gilt as it was, on another table
        let back = st.unbagged(&s, at, 0.0).expect("a goblet");
        assert_eq!((back.culture, back.tier), (q.culture, q.tier));
        // what is broken was somebody's as well
        let v = stand(&mut st, p::VASE, at, 1.0);
        st.events.clear();
        st.knock(&aim(&v));
        assert!(st.events.iter().any(|e| matches!(e, Event::Toast(_, t) if t.contains("saw that"))));
        // and nobody minds what one brought oneself
        st.give(Stack::new(goods(p::BOOK), 1));
        let slot = st.me().bag.find(|s| s.id == goods(p::BOOK)).expect("a book");
        st.you.pos = at;
        st.by_hand(slot, &Aim::Block { cell: (0, 0, 0), next: (0, 0, 0), state: STONE, at, normal: Vec3::Y, dist: 1.0 }, 0.0);
        let q = st.about(at, 1.5, 1.0, |q| q.kind == p::BOOK).pop().expect("a book on the floor");
        assert_eq!((st.whose(&q), st.verbs(&aim(&q))), (0, vec![Verb::Read, Verb::Take]));
    }

    /// What has been taken off a stand is off it for good, wherever the stand is carried after that, until somebody puts it back.
    #[test]
    fn a_stand_stays_bare() {
        let mut st = room();
        let at = Vec3::new(4.5, 64.0, 3.4);
        let floor = Aim::Block { cell: (4, 63, 3), next: (4, 64, 3), state: STONE, at, normal: Vec3::Y, dist: 1.0 };
        // up with it, and down again on the same spot
        let moved = |st: &mut Stage| {
            st.enact(Verb::Take, &aim(&now(st, at)));
            let slot = st.me().bag.find(|s| s.id == goods(p::SANDAL_RACK)).expect("the rack in the bag");
            st.by_hand(slot, &floor, 0.0);
            now(st, at)
        };
        let coats = |st: &Stage| st.soc.p(PLAYER).bag.iter().filter(|s| s.wear.is_some()).count();
        let q = stand(&mut st, p::SANDAL_RACK, at, 1.0);
        assert_eq!(st.verbs(&aim(&q))[0], Verb::Wear);
        let q = moved(&mut st);
        assert_eq!((q.kind, st.verbs(&aim(&q))[0], q.seed), (p::SANDAL_RACK, Verb::Wear, 9));
        st.enact(Verb::Wear, &aim(&q));
        assert_eq!(coats(&st), 1);
        let q = moved(&mut st);
        assert_eq!((q.kind, st.verbs(&aim(&q))[0]), (p::SANDAL_RACK, Verb::Dress), "they are not on it twice");
        st.enact(Verb::Dress, &aim(&q));
        assert_eq!(coats(&st), 0);
        let q = moved(&mut st);
        assert_eq!(st.verbs(&aim(&q))[0], Verb::Wear);
        // one that comes out of a shop comes with what it shows
        clear(&mut st);
        st.me().bag = Bag::sized(BAG);
        st.give(Stack::new(goods(p::SANDAL_RACK), 1));
        st.by_hand(0, &floor, 0.0);
        assert_eq!(st.verbs(&aim(&now(&st, at)))[0], Verb::Wear);
    }

    /// The top of a table is where it looks, whichever way the table stands.
    #[test]
    fn things_stand_on_tables() {
        for (k, d) in DEFS.iter().enumerate().filter(|(_, d)| d.tags.contains(&"top")) {
            for (i, yaw) in [0.0, 0.7, 1.57, 3.9].into_iter().enumerate() {
                let (c, t) = props::proper(k as u16, i as u8, 2);
                let q = Prop { id: 1, kind: k as u16, pos: [10.0, 64.0, 10.0], yaw, culture: c, tier: t, seed: 1, fill: 1.0, owner: 0 };
                let at = rest_on(&q, Vec3::new(14.0, 65.0, 9.0), 0.08).unwrap_or_else(|| panic!("nothing can be put on the {}", d.name));
                let l = glam::Quat::from_rotation_y(-yaw) * (at - Vec3::from(q.pos));
                assert!(l.x.abs() < d.size[0] / 64.0 + 0.02 && l.z.abs() < d.size[2] / 64.0 + 0.02, "{}: {l}", d.name);
                assert!((0.2..1.35).contains(&l.y), "{} is {} high", d.name, l.y);
            }
        }
    }
}
