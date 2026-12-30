//! One particular weapon: whose make, what kind, which parts, how good, and all that follows from
//! that. A `Piece` is a handful of numbers; everything else is worked out from it, the same every time.

use crate::class::{Action, Class, Era, Harm, Hold};
use crate::dice::Dice;
use crate::finish::{self, FINISHES};
use crate::kit::{Bench, Bone, Joint, Palm};
use crate::load::Load;
use crate::maker::Maker;
use crate::model::Model;
use crate::paint::{Mat, Weave};
use crate::parts::{Part, Seat, Slot, Spec, PARTS, SLOTS};
use crate::quirk::{Trick, QUIRKS};
use crate::story::STORIES;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const GRADES: [&str; 6] = ["makeshift", "plain", "good", "fine", "masterly", "storied"];
/// The colour each grade is shown in.
pub const GRADE_HUE: [u32; 6] = [0x9A948C, 0xD8D4CC, 0x6CC070, 0x5AA0E8, 0xB070E8, 0xF0A030];

/// How many lengths a lash is in when it is out.
pub const LASH: usize = 14;

fn none() -> [u16; SLOTS] {
    [0; SLOTS]
}
fn is_zero(v: &u8) -> bool {
    *v == 0
}
fn has_none(v: &u32) -> bool {
    *v == 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Piece {
    pub maker: Maker,
    pub class: Class,
    /// index into [`GRADES`]
    pub grade: u8,
    pub seed: u32,
    /// one more than the place of each part in `PARTS`; 0 where there is none
    #[serde(default = "none")]
    pub part: [u16; SLOTS],
    /// which of the finishes, by its place in `FINISHES`
    pub finish: u16,
    #[serde(default)]
    pub load: Load,
    /// one more than the place in `QUIRKS`
    #[serde(default)]
    pub quirk: [u8; 2],
    /// one more than the place in `STORIES`
    #[serde(default)]
    pub story: u16,
    /// 0 out of the grease .. 100 finished
    #[serde(default, skip_serializing_if = "is_zero")]
    pub worn: u8,
    /// lives it has taken; somebody has been keeping count
    #[serde(default, skip_serializing_if = "is_zero")]
    pub tally: u8,
    /// it has been made out of somebody, and this is the number on it: there is a page about it elsewhere (`bloom_core::life::wrought`).
    /// Nought for every weapon that is only a weapon
    #[serde(default, skip_serializing_if = "has_none")]
    pub wrought: u32,
}

/// Where a part stands in the table, by its name.
pub fn part_no(id: &str) -> Option<u16> {
    PARTS.iter().position(|p| p.id == id).map(|i| i as u16 + 1)
}
pub fn part(no: u16) -> Option<&'static Part> {
    PARTS.get((no as usize).checked_sub(1)?)
}

impl Piece {
    /// A new one: of this make and kind, this good, with everything else left to chance.
    pub fn forge(maker: Maker, class: Class, grade: u8, d: &mut Dice) -> Piece {
        let grade = grade.min(5);
        if grade == 5 {
            // storied ones are not made up on the spot
            let v: Vec<usize> = STORIES.iter().enumerate().filter(|(_, s)| s.maker == maker && s.class == class && s.grade == 5).map(|s| s.0).collect();
            if !v.is_empty() {
                return Piece::storied(v[d.below(v.len())], d);
            }
        }
        let grade = grade.min(4);
        let mut part = none();
        let mut without: &[Slot] = &[];
        let mut action = class.action();
        for (k, slot) in Slot::ALL.iter().enumerate() {
            if without.contains(slot) {
                continue;
            }
            let p = pick_part(*slot, maker, class, action, grade, d);
            part[k] = p;
            if let (Slot::Frame, Some(f)) = (slot, part_of(p)) {
                (without, action) = (f.without, f.action.unwrap_or(action));
            }
        }
        let finish = finish::pick(maker, class, grade, d);
        let load = pick_load(maker, class, grade, d);
        let mut quirk = [0u8; 2];
        let n = [0, 0, 1, 1, 2, 2][grade as usize] + d.chance(0.25) as usize;
        for q in quirk.iter_mut().take(n.min(2)) {
            *q = crate::quirk::pick(maker, class, grade, d);
        }
        if quirk[0] == quirk[1] {
            quirk[1] = 0;
        }
        Piece { maker, class, grade, seed: d.next() as u32, part, finish, load, quirk, story: 0, worn: 0, tally: 0, wrought: 0 }
    }
    /// What the great works make of somebody: a weapon of that kind, this good (0 to 4). `print` says which limb it was, `no` is its number, and `heavy` if they were built to lift.
    pub fn great(class: Class, heavy: bool, grade: u8, print: u32, no: u32) -> Piece {
        Piece::great_of(class, heavy, false, grade, print, no)
    }
    /// The same; `china`: out of somebody of that, whose first shot goes just where it is meant, and says little.
    pub fn great_of(class: Class, heavy: bool, china: bool, grade: u8, print: u32, no: u32) -> Piece {
        let grade = grade.min(4);
        let mut part = none();
        if class == Class::Whip {
            for id in ["handle bound for one", "ball of a shoulder", if heavy { "fourteen great bones" } else { "fourteen bones" }] {
                if let Some(n) = part_no(id) { part[PARTS[n as usize - 1].slot as usize] = n; }
            }
        } else {
            // (what one sees of it is her arm, and that is drawn by whoever has seen it: `of::drawn`)
            let v: &[&str] = match class {
                Class::Long => &["whole arm, palm up", "eye in a tube of brass"],
                Class::Revolver => &["forearm that breaks at the elbow", "eye under a hood"],
                Class::Shotgun => &["forearm of somebody built to lift", "eye under a hood"],
                _ if china => &["forearm", "eye under a hood", "cup of china", "cartridges in her hand"],
                _ => &["forearm", "eye under a hood", "cartridges in her hand"],
            };
            for id in v { if let Some(n) = part_no(id) { part[PARTS[n as usize - 1].slot as usize] = n; } }
        }
        Piece { maker: Maker::Works, class, grade, seed: print, part, finish: finish::no("in their own colours").unwrap_or(0), load: Load::Plain, quirk: [0; 2], story: 0, worn: 0, tally: 0, wrought: no }
    }
    /// One of those that people tell each other about: always the same parts.
    pub fn storied(k: usize, d: &mut Dice) -> Piece {
        let s = &STORIES[k];
        let mut part = none();
        for id in s.parts {
            if let Some(n) = part_no(id) {
                part[PARTS[n as usize - 1].slot as usize] = n;
            }
        }
        let quirk = [0, 1].map(|i| s.quirks.get(i).and_then(|q| crate::quirk::no(q)).unwrap_or(0));
        Piece { maker: s.maker, class: s.class, grade: s.grade, seed: if s.seed != 0 { s.seed } else { d.next() as u32 }, part, finish: finish::no(s.finish).unwrap_or(0), load: s.load, quirk, story: k as u16 + 1, worn: 0, tally: 0, wrought: 0 }
    }
    pub fn story(&self) -> Option<&'static crate::story::Story> {
        STORIES.get((self.story as usize).checked_sub(1)?)
    }
    pub fn dice(&self, tag: &str) -> Dice {
        Dice::new(self.seed as u64 ^ (self.class as u64) << 40 ^ (self.maker as u64) << 48).fork(tag)
    }
    pub fn action(&self) -> Action {
        part(self.part[0]).and_then(|p| p.action).unwrap_or(self.class.action())
    }
    /// How much nearer things look through whatever is on top of it: 1 for sights one looks along and not through.
    pub fn glass(&self) -> f32 {
        const GLASS: [(&str, f32); 15] = [("gilt opera glass", 2.2), ("captain's spyglass", 3.0), ("telescope", 4.0), ("short glass", 2.2), ("long glass", 5.0), ("black glass", 5.0), ("night box", 3.5), ("slim glass", 4.0), ("opera glass", 2.2), ("spyglass", 3.0), ("sextant", 1.8), ("bottle glass", 2.4), ("copper spyglass", 3.0), ("little telescope", 3.0), ("eye on a stem", 2.6)];
        // (some see further than others)
        if self.maker == Maker::Works && self.class == Class::Long {
            return crate::of::known(self.wrought).filter(|o| o.glass > 0).map_or(3.4, |o| o.glass as f32 / 10.0);
        }
        part(self.part[Slot::Sight as usize]).and_then(|p| GLASS.iter().find(|g| g.0 == p.id)).map_or(1.0, |g| g.1)
    }
    /// The colours one takes away from it: most of it, what the hands are on, and whatever catches the eye.
    pub fn hues(&self) -> [u32; 3] {
        let fin = &FINISHES[(self.finish as usize).min(FINISHES.len() - 1)];
        let look = (fin.look)(&mut self.dice("look"));
        let mid = |m: &crate::paint::Mat| { let r = m.ramp; r[r.len() / 2] };
        let hold = if matches!(self.class.hold(), Hold::Shoulder | Hold::Pole | Hold::Bow) { look.wood } else { look.wrap };
        [mid(&look.metal), mid(&hold), if self.load != Load::Plain { self.load.hues()[0] } else { mid(&look.trim) }]
    }
    pub fn has(&self, t: Trick) -> bool {
        t == Trick::True && self.maker == Maker::Works && part(self.part[Slot::Muzzle as usize]).is_some_and(|p| p.id == "cup of china") || self.maker.trick() == t || self.quirk.iter().any(|q| crate::quirk::at(*q).is_some_and(|q| q.does == Some(t))) || self.story().is_some_and(|s| s.does == Some(t))
    }
    /// Everything that shows. Two that look alike have the same one.
    pub fn look_key(&self) -> u64 {
        let mut k = self.seed as u64 ^ (self.class as u64) << 40 ^ (self.maker as u64) << 48 ^ (self.finish as u64) << 20;
        for p in self.part {
            k = crate::dice::mix(k ^ p as u64);
        }
        let k = crate::dice::mix(k ^ self.load as u64 ^ (self.worn as u64 / 25) << 8 ^ (self.tally.min(12) as u64) << 16);
        // (whose it was is to be seen on it, and that is said by its number)
        if self.wrought == 0 { k } else { crate::dice::mix(k ^ (self.wrought as u64) << 24 ^ crate::of::known(self.wrought).map_or(0, |o| o.key())) }
    }

    /// Put it together.
    pub fn build(&self) -> Bench {
        let fin = &FINISHES[(self.finish as usize).min(FINISHES.len() - 1)];
        let mut d = self.dice("look");
        let mut look = (fin.look)(&mut d);
        if self.load != Load::Plain {
            look.glow = self.load.mat();
        }
        if let Some(o) = crate::of::known(self.wrought) {
            look = o.laid_over(look);
        }
        let mut b = Bench::new(look.sorted(), self.dice("paint"));
        let mut w = self.dice("whim");
        let spec = Spec { class: self.class, action: self.action(), maker: self.maker, grade: self.grade, long: long(self.class) * w.range(0.86, 1.16), load: self.class.base().load, kind: self.load, whim: [w.f(), w.f(), w.f(), w.f()] };
        let mut seat = Seat::default();
        for p in self.part.iter().filter_map(|n| part(*n)) {
            let from = b.faces.len();
            b.slot = p.slot;
            (p.make)(&mut b, &mut seat, &spec);
            if self.class == Class::Whip && p.slot == Slot::Barrel {
                // the coil is on a bone of its own, so that it can be out of the way when it unrolls (`lash`)
                b.faces[from..].iter_mut().for_each(|f| f.bone = Bone::Cover);
                if let Some(j) = b.joints.iter().find(|j| j.bone == Bone::Charm).copied() {
                    b.joints.push(Joint { bone: Bone::Cover, ..j });
                }
            }
        }
        self.settle(&mut b, &seat);
        b
    }
    /// Of a whip, what unrolls: `LASH` lengths of it one after another, each standing on its own bone (`Bone::ALL`), so
    /// long that they are this many squares together. In the colours of whatever it is coiled up out of.
    pub fn lash(&self, long: f32) -> Option<Model> {
        if self.class != Class::Whip {
            return None;
        }
        let whole = self.build();
        if self.maker == Maker::Works {
            let mut b = Bench::new(whole.look, self.dice("lash"));
            crate::parts::great::unrolled(&mut b, &whole.look, long / LASH as f32, self.part.contains(&part_no("fourteen great bones").unwrap_or(0)));
            return Some(Model::of(b));
        }
        let mut hues: Vec<[u8; 4]> = whole.faces.iter().filter(|f| f.bone == Bone::Cover).flat_map(|f| whole.tiles[f.tile as usize].px.iter().copied()).filter(|p| p[3] > 200).collect();
        if hues.is_empty() {
            return None;
        }
        hues.sort_by_key(|p| p[0] as u32 * 3 + p[1] as u32 * 6 + p[2] as u32);
        let n = hues.len() as f32 - 1.0;
        let mat = Mat::new([0.06, 0.24, 0.44, 0.64, 0.84, 0.97].map(|k| { let p = hues[(n * k) as usize]; (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32 })).fall(0.5).grain(1.1).weave(Weave::Ribs);
        let mut b = Bench::new(whole.look, self.dice("lash"));
        let one = long / LASH as f32;
        for i in 0..LASH {
            let thick = 1.75 - 1.2 * i as f32 / LASH as f32;
            b.on(Bone::ALL[i], |b| { b.rod([0.0; 3], [0.0, one + 0.12, 0.0], thick, false, mat); });
        }
        Some(Model::of(b))
    }
    /// Whatever the parts have not said about where hands and eyes go follows from where the parts
    /// are.
    fn settle(&self, b: &mut Bench, s: &Seat) {
        let (hold, action) = (self.class.hold(), self.action());
        let at = &mut b.at;
        if self.class.flies() && hold != Hold::Bow {
            if at.muzzle == Vec3::ZERO {
                at.muzzle = Vec3::new(0.0, 0.0, s.nose);
            }
            if at.eye == Vec3::ZERO {
                at.eye = Vec3::new(0.0, s.crown[2] + 1.0, s.crown[0]);
            }
            if at.fore.is_none() && self.class.two() {
                at.fore = Some((Vec3::new(0.0, s.chin[1] - 0.8, s.chin[0] - 4.0), Palm::Under));
            }
            if at.butt.is_none() && hold == Hold::Shoulder {
                at.butt = Some(Vec3::new(0.0, s.tail[1], s.tail[0]));
            }
            at.eject.get_or_insert(s.port.into());
            if matches!(action, Action::Pump | Action::Lever | Action::Bolt | Action::Break | Action::Wheel | Action::TopBreak) {
                at.gate.get_or_insert(s.port.into());
            }
        }
        if at.bores.is_empty() {
            at.bores.push(at.muzzle);
        }
    }
    /// Paint what goes over all of it: the skin its finish or its maker's book lays over it, a mark, and what the years
    /// have done to its edges.
    fn dress(&self, b: &mut Bench) {
        let (coat, look, g) = (crate::coats::of(self.maker), b.look, self.grade.min(5) as usize);
        crate::mark::seat(b);
        let mut d = self.dice("skin");
        let mut skins = look.skin;
        // (what people tell each other about looks as they tell it: nothing is laid over that)
        let told = self.story().is_some();
        if !told && d.below(100) < coat.laid[g] as usize && skins.iter().all(|s| s.is_none()) && !coat.book.is_empty() {
            let w: Vec<f32> = coat.book.iter().map(|p| if p.least <= self.grade { p.weight } else { 0.0 }).collect();
            skins[0] = (coat.book[d.weighted(&w)].skin)(&look, &mut d);
        }
        skins.iter().for_each(|s| crate::skin::lay_round(b, s, &mut d, told));
        // blades have a book of their own, unless what lies over the rest lies over them as well
        if !told && skins.iter().all(|s| s.is_none() || s.on & crate::skin::BLADE == 0) {
            let mut d = self.dice("steel");
            if let Some(p) = crate::coats::steel::page(self.maker, self.grade, &mut d) {
                (p.skins)(&look, &mut d).iter().for_each(|s| crate::skin::lay(b, s, &mut d));
            }
        }
        let mut d = self.dice("mark");
        if let Some(m) = look.mark {
            crate::mark::stamp(b, &m, &mut d);
        } else if !told && d.below(100) < coat.marked[g] as usize && !coat.marks.is_empty() {
            let w: Vec<f32> = coat.marks.iter().map(|m| if m.least <= self.grade { m.weight } else { 0.0 }).collect();
            // (a crest may be too large for a pocket pistol: then something smaller)
            for _ in 0..4 {
                if crate::mark::stamp(b, &coat.marks[d.weighted(&w)], &mut d) {
                    break;
                }
            }
        }
        // (in the four steps in which `look_key` tells one from another)
        let through = matches!(self.maker, Maker::Visitor | Maker::Elder);
        crate::mark::chip(b, (self.worn.min(100) / 25) as f32 * 0.25, through, &mut self.dice("worn"));
    }
    pub fn model(&self) -> Model {
        if let Some(m) = crate::of::drawn(self) {
            return m;
        }
        let mut b = self.build();
        self.dress(&mut b);
        let mut m = Model::of(b);
        if self.class.action() == Action::Hand {
            m.stand();
        }
        m
    }
}

/// How long a barrel, a blade or a haft ordinarily is, in texels.
pub fn long(c: Class) -> f32 {
    match c {
        Class::Pistol => 9.0, Class::Revolver => 10.0, Class::Smg => 11.0, Class::Carbine => 17.0, Class::Rifle => 24.0, Class::Long => 32.0, Class::Shotgun => 22.0, Class::Scatter => 19.0, Class::Rotary => 24.0,
        Class::Thumper => 14.0, Class::Ray => 10.0, Class::Rail => 24.0, Class::Arc => 14.0, Class::Flamer => 16.0, Class::Emitter => 14.0, Class::Bow => 60.0, Class::Crossbow => 18.0,
        Class::Knife => 11.0, Class::Cleaver => 12.0, Class::Scalpel => 5.0, Class::Sword => 34.0, Class::Curved => 38.0, Class::Great => 50.0, Class::Hatchet => 20.0, Class::Mace => 24.0, Class::Cudgel => 26.0,
        Class::Board => 40.0, Class::Sledge => 36.0, Class::Spear => 78.0, Class::Bill => 70.0, Class::Whip => 14.0, Class::Baton => 22.0, Class::Prod => 42.0, Class::Stick => 44.0,
    }
}

fn part_of(n: u16) -> Option<&'static Part> {
    part(n)
}
fn pick_part(slot: Slot, maker: Maker, class: Class, action: Action, grade: u8, d: &mut Dice) -> u16 {
    let w: Vec<f32> = PARTS.iter().map(|p| if p.slot == slot && p.least <= grade && p.fits.contains(&class) { p.from.iter().find(|f| f.0 == maker).map_or(0.0, |f| f.1) } else { 0.0 }).collect();
    let all: f32 = w.iter().sum();
    // plain work goes without what it can do without
    let fed = matches!(action, Action::Slide | Action::Auto | Action::Open | Action::Spin | Action::Cell | Action::Jars | Action::Tank);
    let bare = match slot { Slot::Frame | Slot::Barrel | Slot::Grip => 0.0, Slot::Mag if fed => 0.0, Slot::Stock if class.hold() == Hold::Shoulder => 0.0, Slot::Charm => [3.0, 3.0, 1.6, 0.8, 0.3, 0.0][grade as usize], Slot::Muzzle | Slot::Under => [1.0, 0.8, 0.5, 0.25, 0.1, 0.0][grade as usize], _ => [0.4, 0.2, 0.1, 0.0, 0.0, 0.0][grade as usize] };
    if all <= 0.0 || d.f() * (all + bare) >= all {
        return 0;
    }
    d.weighted(&w) as u16 + 1
}
fn pick_load(maker: Maker, class: Class, grade: u8, d: &mut Dice) -> Load {
    use Load::*;
    if !class.flies() && !matches!(class, Class::Baton | Class::Prod | Class::Stick) && grade < 3 {
        return Plain;
    }
    let p = [0.10, 0.04, 0.14, 0.32, 0.62, 1.0][grade as usize];
    let own: &[(Load, f32)] = match maker {
        Maker::Hob => &[(Ember, 1.0), (Sting, 1.0)],
        Maker::Verrier => &[(Ember, 1.0), (Rime, 0.6), (Hum, 0.5)],
        Maker::Union | Maker::Quietline => &[(Burst, 1.0), (Spark, 0.8), (Sting, 0.8), (Ember, 0.6)],
        Maker::Raijin => &[(Spark, 3.0), (Star, 0.8), (Hum, 0.8), (Rime, 0.6)],
        Maker::Eisenbart => &[(Shove, 1.4), (Burst, 1.0), (Rime, 0.6)],
        Maker::Shirakawa => &[(Rime, 1.6), (Sting, 0.8), (Ember, 0.4)],
        Maker::Cinderlock => &[(Ember, 2.0), (Vitriol, 0.8), (Burst, 1.0), (Spark, 0.5)],
        Maker::Wrackham => &[(Rime, 0.8), (Sting, 1.0), (Shove, 0.6)],
        Maker::Sethar => &[(Ember, 2.6), (Hum, 0.8), (Sting, 0.8)],
        Maker::Gutter => &[(Ember, 1.6), (Spark, 1.0), (Vitriol, 1.4), (Burst, 1.0)],
        Maker::Tarnish => &[(Vitriol, 1.4), (Spark, 0.8), (Ember, 0.8), (Sting, 0.6)],
        Maker::Visitor => &[(Star, 3.0), (Hum, 1.0), (Shove, 1.0), (Vitriol, 0.8), (Rime, 0.8)],
        Maker::Husbandry => &[(Marrow, 1.6), (Spark, 2.0), (Hum, 1.0), (Sting, 1.0)],
        Maker::Elder => &[(Shove, 1.6), (Hum, 1.6), (Rime, 1.0)],
        Maker::Nobody => &[(Ember, 0.6)],
        Maker::Works => return Plain,
    };
    // what fell with the star is never ordinary
    if maker == Maker::Visitor || class == Class::Ray || d.chance(p) {
        let w: Vec<f32> = own.iter().map(|l| l.1).collect();
        return own[d.weighted(&w)].0;
    }
    Plain
}

/// What it does, how it is held, and what it is called: worked out once for each piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Weapon {
    pub piece: Piece,
    pub name: String,
    pub harm: Harm,
    /// what it does on top of that, and how much of the harm that is
    pub extra: Option<(Harm, f32)>,
    pub damage: f32,
    pub pellets: u8,
    pub pace: f32,
    pub load: u8,
    pub spread: f32,
    pub reach: f32,
    pub kick: f32,
    pub reload: f32,
    pub weight: f32,
    pub noise: f32,
    pub speed: f32,
    pub value: f32,
    pub hold: Hold,
    pub action: Action,
    pub era: Era,
    /// chance that it does not go off, each time
    pub jam: f32,
    /// 0 anybody .. 1 nobody has worked it out: how much one must know of such things
    pub knack: f32,
    /// share of a strong man's strength it asks for
    pub brawn: f32,
    /// how people look at it: -1 rubbish .. 1 they want one
    pub cool: f32,
    /// how frightening it is to look at, 0 .. 1
    pub dire: f32,
    /// the colour of what comes out of it
    pub hue: u32,
}

impl Piece {
    pub fn weapon(&self) -> Weapon {
        let b = self.class.base();
        let mut m = crate::parts::Mods::ONE;
        let mut and = |o: &crate::parts::Mods| {
            m.damage *= o.damage;
            m.pace *= o.pace;
            m.load *= o.load;
            m.spread *= o.spread;
            m.reach *= o.reach;
            m.kick *= o.kick;
            m.reload *= o.reload;
            m.weight *= o.weight;
            m.noise *= o.noise;
            m.value *= o.value;
            m.cool += o.cool;
            m.odd += o.odd;
        };
        self.part.iter().filter_map(|n| part(*n)).for_each(|p| and(&p.mods));
        self.quirk.iter().filter_map(|q| crate::quirk::at(*q)).for_each(|q| and(&q.mods));
        and(&self.maker.mods());
        if let Some(s) = self.story() {
            and(&s.mods);
        }
        and(&FINISHES[(self.finish as usize).min(FINISHES.len() - 1)].mods);
        let mut d = self.dice("numbers");
        let g = self.grade.min(5) as usize;
        let (good, dear) = ([0.80, 0.94, 1.03, 1.14, 1.28, 1.46][g], [0.35, 0.85, 1.4, 2.6, 5.5, 16.0][g]);
        // (made to measure: of these one is as good as the next of its grade)
        let loose = if self.maker == Maker::Works { 0.0 } else { 1.0 };
        let mut off = |w: f32| d.near(1.0, w * loose);
        let old = self.worn.min(100) as f32 / 100.0;
        let action = self.action();
        let mut harm = b.harm;
        let mut extra = self.load.harm().filter(|_| self.load.share() > 0.0).map(|h| (h, self.load.share()));
        if b.harm == Harm::Shock {
            extra = extra.filter(|e| e.0 != Harm::Shock);
        }
        if let (Class::Ray | Class::Rail, Some((h, _))) = (self.class, extra) {
            // what it is loaded with is all that comes out of it
            harm = h;
            extra = None;
        }
        let jam = match self.maker { Maker::Gutter => 0.055, Maker::Tarnish => 0.02, Maker::Hob | Maker::Union | Maker::Visitor | Maker::Elder | Maker::Husbandry => 0.0, _ => 0.006 };
        let jam = if self.has(Trick::Sure) || !self.class.flies() { 0.0 } else { jam * [2.0, 1.0, 0.8, 0.5, 0.3, 0.2][g] + (old - 0.45).max(0.0) * 0.12 };
        let era = self.class.era().max(self.maker.era().min(if self.class.flies() { Era::Star } else { Era::Coil }));
        let knack = [0.02, 0.18, 0.30, 0.45, 0.62, 0.74, 0.92][era as usize] + m.odd;
        let hues = self.load.hues();
        let bore = b.load.max(1) as f32;
        let load = if b.load == 0 { 0 } else if b.load == 1 { 1 } else { (bore * m.load * off(0.10)).round().clamp(1.0, 250.0) as u8 };
        let mut w = Weapon {
            piece: *self,
            name: String::new(),
            harm,
            extra,
            damage: b.damage * m.damage * good * off(0.10) * (1.0 - 0.25 * old),
            pellets: b.pellets,
            pace: (b.pace * m.pace * off(0.08) / (0.9 + 0.1 * good)).max(0.03),
            load,
            spread: b.spread * m.spread * off(0.12) * (1.12 - 0.12 * good) * (1.0 + 0.8 * old),
            reach: b.reach * m.reach * off(0.05),
            kick: (b.kick * m.kick * off(0.10)).min(1.4),
            reload: b.reload * m.reload * off(0.08) / (0.85 + 0.15 * good),
            weight: b.weight * m.weight * off(0.06),
            noise: b.noise * m.noise,
            speed: b.speed,
            value: (b.value * m.value * dear * off(0.12) * (1.0 - 0.55 * old)).max(0.5),
            hold: self.class.hold(),
            action,
            era,
            jam,
            // (anybody can see which end of a stick to hold, even if it hums)
            knack: (knack * if self.class.flies() { 1.0 } else { 0.35 }).clamp(0.0, 1.0),
            brawn: ((b.weight * m.weight - 1.0) * 0.055 + b.kick * m.kick * 0.18).clamp(0.0, 0.95),
            cool: (m.cool + [-0.45, -0.10, 0.10, 0.32, 0.60, 0.95][g] - old * 0.5 + if self.load != Load::Plain { 0.12 } else { 0.0 }).clamp(-1.0, 1.0),
            dire: (((b.damage * b.pellets as f32) / 160.0).min(0.6) + if self.load != Load::Plain { 0.12 } else { 0.0 } + if matches!(self.maker, Maker::Husbandry | Maker::Elder) { 0.25 } else { 0.0 }).clamp(0.05, 1.0),
            hue: hues[(self.seed >> 7) as usize % hues.len()],
        };
        if self.has(Trick::Twin) && b.load > 1 {
            w.pellets = w.pellets.saturating_mul(2);
            w.damage *= 0.62;
        }
        w.name = crate::name::name(self);
        w
    }
}

/// How many weapons could be made that are not the same, leaving the dice within the numbers and
/// the paint out of it.
pub fn how_many() -> f64 {
    static N: OnceLock<f64> = OnceLock::new();
    *N.get_or_init(|| {
        let mut all = 0.0f64;
        for m in Maker::ALL {
            for (c, _) in m.makes() {
                let mut n = 1.0f64;
                for s in Slot::ALL {
                    n *= PARTS.iter().filter(|p| p.slot == s && p.fits.contains(c) && p.from.iter().any(|f| f.0 == *m)).count().max(1) as f64;
                }
                n *= FINISHES.iter().filter(|f| f.maker == *m).count().max(1) as f64;
                n *= 4.0 * (1.0 + QUIRKS.len() as f64);
                all += n;
            }
        }
        all
    })
}
