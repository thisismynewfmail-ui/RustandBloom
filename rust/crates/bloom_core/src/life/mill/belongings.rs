//! What somebody has with them when they come in there, and what becomes of it.
//!
//! Behind the Intake stand four who take it off them, one after the other (`bloom_mill::works::ROW`): what is in their hands and in the bag; whatever shines, and the money; whatever is small and loose; and
//! what they have hidden. All of it goes along behind them on one belt, each thing with their number on it, to a fifth, and he says what it is worth: up into the Store, into the money box, into the stove, into the
//! crate, on to somebody's own shelf, or down a flap in the floor. A head that was in somebody's bag is somebody, and is handed over the scales like anybody who comes.
//!
//! Where somebody has a thing is a matter of what it is and of who they are ([`kept_in`]): whoever has much to lose has more of it behind a hatch. It is theirs up to the very second in which it is
//! taken ([`Society::is_taken_off`]), and from that second on it is on the belt, as itself, and nowhere else: whoever is torn loose before that still has it. What they get back if somebody fetches them is whatever
//! nobody has bought, burnt or kept ([`Society::has_it_back`](super::deeds)).
//!
//! Nothing here asks whether anybody is looking.

use super::{Bulk, Cargo, Id, It, Place, Step, Ware};
use crate::body::wardrobe::Slot;
use crate::droid::Seat;
use crate::life::berth::soul_of;
use crate::life::item::{self, *};
use crate::life::person::{Deed as Act, Person};
use crate::life::society::Society;
use crate::rng::{hash, hash01, Rng};
use crate::world::props::{self, p, Use};
use crate::world::things;
use bloom_mill::flow::{Graph, St, Tok, Where};
use bloom_mill::station::{from, sort, Job, Thing, THINGS};
use bloom_mill::works::{out, Docket, Errand, Letter, What as Sort, ROW};
use glam::Vec3;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::sync::{OnceLock, RwLock};

/// Where somebody has something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Nook {
    /// they are holding it
    Hand,
    Bag,
    Pocket,
    /// behind one of the hatches in their casing, in a lining, in a fist
    Hidden,
}

/// Which of somebody's things: the one in the hand, the one in such a place of the bag, all the money, or something to wear that they have not got on; or, of what is not theirs any more, on the belt or in the
/// crate under such a docket, or in the Store under such a ticket.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum At { Hand, Bag(u16), Money, Closet(u16), Token(Tok), Ticket(u32) }
/// One of them as it was when a machine set about it: the how-manieth thing of the score it is, where it was, and what.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held { pub n: u8, pub at: At, pub id: u16 }

// ---------------------------------------------------------------------------------------- what it is

/// What a thing is to a machine that has never seen one: `station::sort`.
pub fn sort_of(s: &Stack) -> u8 {
    if soul_of(Some(s)).is_some() { return sort::SOMEBODY; }
    if s.lump.is_some() { return sort::PART; }
    if let Some(w) = &s.wear { return match w.slot() { Slot::Face => sort::TRINKET, Slot::Back => sort::BAG, _ => sort::CLOTH }; }
    match s.id {
        COIN => return sort::MONEY,
        PAPER_SHEET | PARCHMENT | MAP | TAG => return sort::PAPER,
        HONEY | MILK | OIL | INK | ANTISEPTIC | MORPHINE | BLOOD_BAG | ANTIDOTE | STIMULANT | SEDATIVE | POISON | VENOM | GUN_OIL | FUEL | STAR_JAR => return sort::BOTTLE,
        RUBY | SAPPHIRE | COMPASS | NEEDLE | LOCKPICK | HANDSET | GEAR | SPRING | BRASS_CASE | ROUND | HEAVY_ROUND | STAR_GLASS | IVORY => return sort::TRINKET,
        CLOTH | WOOL | THREAD | BANDAGE | HIDE | LEATHER | PELT => return sort::CLOTH,
        _ => {}
    }
    match s.def().kind {
        What::Coin => sort::MONEY,
        What::Weapon(_) => sort::WEAPON,
        What::Use(_) => sort::TOOL,
        What::Food { .. } => if item::prop_of(s.id).is_some_and(|k| matches!(props::DEFS[k as usize].what, Use::Drink(..))) { sort::BOTTLE } else { sort::FOOD },
        What::Goods => match item::prop_of(s.id) {
            Some(p::OLD_PAPERS | p::PINNED_PRINTS | p::FAMILY_PICTURES | p::MINIATURE) => sort::PAPER,
            Some(k) => match props::DEFS[k as usize].what {
                Use::Read(_) => sort::BOOK,
                Use::Drink(..) | Use::Scent(_) => sort::BOTTLE,
                Use::Tool => sort::TOOL,
                Use::Admire(_) | Use::Groom(_) | Use::Play(_) | Use::Smoke(_) | Use::Tell(_) | Use::Music(_) if small(s) => sort::TRINKET,
                _ => sort::STUFF,
            },
            None => sort::STUFF,
        },
        _ => if s.text.is_some() && s.piece.is_none() { sort::PAPER } else { sort::STUFF },
    }
}
/// Does it shine? Then there is one who sees it through the cloth: money, keys, needles, whatever is brass, glass or silver and no longer than a hand.
pub fn shines(s: &Stack) -> bool {
    match s.id {
        COIN | RUBY | SAPPHIRE | SILVER_INGOT | GOLD_INGOT | NEEDLE | SHEARS | LOCKPICK | COMPASS | LIGHTER | CUFFS | SCALPEL | KNIFE | GEAR | SPRING | WIRE | NAILS | ROUND | HEAVY_ROUND | SHELL | BRASS_CASE | PRIMER
        | CELL_CORE | STAR_GLASS | ARROWHEAD | COPPER_INGOT => return true,
        _ => {}
    }
    if s.wear.as_ref().is_some_and(|w| w.slot() == Slot::Face) { return true; }
    matches!(item::prop_of(s.id), Some(p::LOCKET | p::LUCKY_COIN | p::RAZOR | p::HAIRBRUSH | p::SCENT | p::SNUFFBOX | p::MUSIC_BOX | p::HAND_BELL | p::MOUTH_ORGAN | p::SEXTANT | p::ASTROLABE | p::HOURGLASS | p::SONGBIRD | p::CLOCKWORK_BEETLE | p::HORSE_BRASSES))
}
/// It goes into a pocket, a hatch: no larger than a hand and a half, or long and thin. (A mug that is full does not.)
fn small(s: &Stack) -> bool {
    if matches!(s.def().kind, What::Food { .. }) && item::prop_of(s.id).is_some() { return false; }
    let v = size_of(s);
    let mut w = [v.x, v.y, v.z];
    w.sort_by(f32::total_cmp);
    let kg = s.mass();
    w[2] < 0.36 && v.x * v.y * v.z < 0.0080 && kg < 1.3 || w[1] < 0.115 && w[2] < 0.56 && kg < 0.7
}
/// So much of it goes into a hand that is shut, and is thrown as far as one likes.
pub(super) fn in_a_fist(s: &Stack) -> bool {
    size_of(s).max_element() < 0.30 && s.mass() < 1.0
}
/// Something of whoever is not there: one does not throw it away, and nobody would give anything for it.
fn keepsake(s: &Stack) -> bool {
    s.id == VOICE_BOX || s.id == CUT_FLOWER || matches!(item::prop_of(s.id), Some(p::LOCKET | p::LOCK_OF_HAIR | p::MINIATURE | p::FAMILY_PICTURES | p::PINNED_PRINTS | p::LUCKY_COIN | p::DIARY | p::CORN_DOLLY | p::DARUMA | p::RAG_DOLL))
}

/// How a thing is drawn that is by itself: how large it is as it stands, metres; where the middle of the model is; how much smaller it is drawn than it is; and where so many of it lie, round the middle of all of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Form { pub size: Vec3, pub mid: Vec3, pub k: f32, pub at: Vec<(Vec3, f32)> }
/// So many things of anybody's are written down one by one.
const LISTED: usize = 48;
/// On such a list: they have it back; somebody has had it off the belt; they have thrown it over the edge themselves, or have given it to somebody who stood beside them.
const AGAIN: u8 = 20;
pub(super) const MISSING: u8 = 21;
pub(super) const THROWN: u8 = 22;
pub(super) const PASSED: u8 = 23;
/// The longest thing that lies on that belt, and how broad the longest may be, metres. (Somebody has had a wardrobe in their bag, and it was sent for.)
const MOST: [f32; 2] = [1.15, 0.46];

/// How large a model is, and where its middle is, metres; measured once.
fn bounds(id: u16, cut: u8) -> (Vec3, Vec3) {
    static ALL: OnceLock<RwLock<FxHashMap<(u16, u8), (Vec3, Vec3)>>> = OnceLock::new();
    let all = ALL.get_or_init(Default::default);
    if let Some(v) = all.read().ok().and_then(|m| m.get(&(id, cut)).copied()) { return v; }
    let q = if cut != 0 { things::cut_model(id, cut) } else { things::model(id, 1, 2) };
    let (lo, hi) = q.iter().flat_map(|q| q.p).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), p| (a.min(p), b.max(p)));
    let v = if q.is_empty() { (Vec3::splat(0.1), Vec3::Y * 0.05) } else { (((hi - lo) / 32.0).max(Vec3::splat(0.004)), (hi + lo) / 64.0) };
    if let Ok(mut m) = all.write() { m.insert((id, cut), v); }
    v
}
/// See [`Form`]. (Limbs, heads and clothes are drawn by whoever draws those: of them it is only how large they are.)
pub fn form_of(s: &Stack) -> Form {
    if let Some(l) = &s.lump {
        // (as they are carried: a head as it stands on its neck, an arm and a leg by the shoulder, a trunk)
        let k = (l.limb.model().build.tall as f32 / 170.0).clamp(0.5, 1.9);
        let size = match l.limb.seat { Seat::Head => Vec3::new(0.24, 0.29, 0.26), Seat::Torso => Vec3::new(0.44, 0.58, 0.28), x if x.arm() => Vec3::new(0.13, 0.64, 0.13), _ => Vec3::new(0.16, 0.86, 0.17) } * k;
        return Form { size, mid: Vec3::ZERO, k: 1.0, at: vec![(Vec3::ZERO, 0.0)] };
    }
    if let Some(w) = &s.wear {
        let size = match w.slot() { Slot::Face => Vec3::new(0.14, 0.05, 0.10), Slot::Hat => Vec3::new(0.27, 0.15, 0.28), Slot::Back => Vec3::new(0.32, 0.40, 0.17), Slot::Jacket => Vec3::new(0.38, 0.11, 0.30), Slot::FeetOuter => Vec3::new(0.24, 0.13, 0.28), _ => Vec3::new(0.28, 0.07, 0.22) };
        let (b, mid) = bounds(s.id, 0);
        return Form { size, mid, k: (size / b).min_element().clamp(0.2, 4.0), at: vec![(Vec3::ZERO, 0.0)] };
    }
    let (one, mid) = bounds(s.id, s.cut);
    let mut v = [one.x, one.y, one.z];
    v.sort_by(f32::total_cmp);
    let k = (MOST[0] / v[2]).min(MOST[1] / v[1]).min(1.0);
    let one = one * k;
    if s.n < 2 { return Form { size: one, mid, k, at: vec![(Vec3::ZERO, 0.0)] }; }
    // ---- many of a small thing lie in a heap, and a few of a large one side by side
    let wide = one.x.max(one.z);
    if one.max_element() < 0.13 {
        let n = ((s.n as f32).sqrt() * 1.7).ceil().clamp(2.0, 14.0) as usize;
        let r = 0.42 * wide * (n as f32).sqrt();
        let flat = one.y.min(wide);
        // (round the middle of the box they fill, and the lowest of them on the bottom of it)
        let at = (0..n).map(|i| { let (a, q) = (i as f32 * 2.399 + 0.6 * hash01(s.id as u64, &[i as i64, 1]), (i as f32 / n as f32).sqrt()); (Vec3::new(a.cos() * r * q, flat * ((1.0 - q) * 1.4 * hash01(s.id as u64, &[i as i64, 2]) - 0.6), a.sin() * r * q), a * 1.7) }).collect();
        return Form { size: Vec3::new(2.0 * r + wide, one.y + flat * 1.2, 2.0 * r + wide), mid, k, at };
    }
    let n = s.n.min(3) as usize;
    let step = one.x * 1.04;
    let at = (0..n).map(|i| (Vec3::new((i as f32 - 0.5 * (n as f32 - 1.0)) * step, 0.0, 0.0), 0.0)).collect();
    Form { size: Vec3::new(step * n as f32, one.y, one.z), mid, k, at }
}
/// How large it is as it stands by itself, with all there are of it, metres.
pub fn size_of(s: &Stack) -> Vec3 {
    form_of(s).size
}
/// What it is called by somebody who means that very one: "the locket", "the nails", "the money"; and somebody by their name.
pub fn the(s: &Stack) -> String {
    if s.id == COIN { return "the money".into(); }
    if s.text.is_some() && matches!(s.id, PAPER_SHEET | PARCHMENT) { return "the letter".into(); }
    let name = s.name();
    let name = if s.n > 1 { item::some(2, &name).trim_start_matches("two ").to_string() } else { name };
    let name = name.trim_start_matches("a ").trim_start_matches("an ").to_string();
    if name.starts_with("the ") || name.starts_with("The ") { name } else { format!("the {name}") }
}

/// And by somebody who writes down that there is one: "a locket", "twelve nails", "a letter".
pub fn a(s: &Stack) -> String {
    if soul_of(Some(s)).is_some() { return s.name(); }
    if s.text.is_some() && matches!(s.id, PAPER_SHEET | PARCHMENT) { return "a letter".into(); }
    s.said()
}

// ---------------------------------------------------------------------------------------- where it is

/// Which of the four finds it ([`ROW`]).
pub fn found_by(n: Nook, s: &Stack) -> usize {
    match n { Nook::Hand | Nook::Bag => 0, Nook::Pocket if shines(s) => 1, Nook::Pocket => 2, Nook::Hidden => 3 }
}
/// How much of what they have somebody keeps where nobody sees it: 0 nothing that they would not show .. 1 whatever goes behind a hatch.
fn hides(q: &Person) -> f32 {
    let t = &q.nature().temper;
    let tag = |v: &[&str]| v.iter().any(|w| q.has_tag(w)) as u8 as f32;
    (0.22 + 0.40 * t.neuro + 0.22 * (1.0 - t.agree) + 0.22 * tag(&["sly", "greedy", "anxious", "clever"]) - 0.15 * tag(&["honest", "cheerful", "proud"])).clamp(0.05, 0.95)
}
/// And how much of a secret such a thing is: 1 is nobody's business. `worth`: what everything they have is worth, coins.
fn secret(q: &Person, s: &Stack, worth: f32) -> f32 {
    if s.owner != 0 && s.owner != q.id { return 1.0; }
    let own = if s.id == VOICE_BOX { 1.0 } else if keepsake(s) { 0.92 } else if s.text.is_some() && sort_of(s) == sort::PAPER { 0.90 } else if s.id == CELL { 0.74 } else if matches!(s.id, RUBY | SAPPHIRE | HANDSET) { 0.80 } else if matches!(s.def().kind, What::Weapon(_)) { 0.66 } else { 0.0 };
    // (and whatever is most of what they have)
    let most = if s.id != COIN && worth > 6.0 { 0.85 * (s.value() * s.n as f32 / worth).min(1.0) } else { 0.0 };
    f32::max(own, most)
}
/// Where somebody has a thing that is in their bag, by the books. (A bag has places; a person has pockets.) `fist`: what they have shut their hand on.
pub fn kept_in(q: &Person, s: &Stack, worth: f32, fist: u16) -> Nook {
    if !small(s) || s.lump.is_some() { return Nook::Bag; }
    if fist != 0 && s.id == fist { return Nook::Hidden; }
    if s.id != COIN && secret(q, s, worth) > 1.0 - hides(q) { Nook::Hidden } else { Nook::Pocket }
}

/// One thing somebody has: what, where it is written down, where they have it.
#[derive(Clone, Debug, PartialEq)]
pub struct Has { pub it: Stack, pub at: At, pub nook: Nook }

/// Everything somebody has with them: in the hand, in the bag, their money, and what they have to put on and have not got on. (What they have on is a floor further down.)
pub fn all_they_have(q: &Person, fist: u16) -> Vec<Has> {
    let bag = || q.bag.slots.iter().enumerate().filter_map(|(i, s)| Some((i as u16, s.as_ref()?)));
    let worth = q.coins + bag().map(|s| s.1.value() * s.1.n as f32).sum::<f32>() + q.hand.as_ref().map_or(0.0, |s| s.value() * s.n as f32);
    let mut v: Vec<Has> = q.hand.iter().map(|s| Has { it: s.clone(), at: At::Hand, nook: Nook::Hand }).collect();
    v.extend(bag().map(|(i, s)| Has { it: s.clone(), at: At::Bag(i), nook: kept_in(q, s, worth, fist) }));
    if q.coins >= 1.0 { v.push(Has { it: Stack::new(COIN, q.coins.min(u16::MAX as f32) as u16), at: At::Money, nook: Nook::Pocket }); }
    v.extend(q.closet.iter().enumerate().map(|(i, w)| Has { it: Stack::garment(w.clone()), at: At::Closet(i as u16), nook: Nook::Bag }));
    v
}
/// What is said to whoever brings somebody who has something with them: that it does not come back out of there.
pub fn goes_as_well(q: &Person) -> Option<String> {
    let v = all_they_have(q, 0);
    let mut n: Vec<String> = v.iter().take(4).map(|h| a(&h.it)).collect();
    if v.len() > 4 { n.push(format!("{} things more", v.len() - 4)); }
    (!v.is_empty()).then(|| format!("{} has {} with them. All of that is taken off them behind the wall.", q.given, super::talk::listed(&n.iter().map(|x| x.as_str()).collect::<Vec<_>>())))
}
/// How much each of the four would find on somebody: so many things.
pub(super) fn pockets(q: &Person) -> [u8; 4] {
    let mut n = [0u8; 4];
    if q.hand.is_none() && q.coins < 1.0 && q.closet.is_empty() && q.bag.is_empty() { return n; }
    for h in all_they_have(q, 0) { let k = &mut n[found_by(h.nook, &h.it)]; *k = k.saturating_add(1); }
    n
}
/// What sort of bag somebody goes about with, the same from the street to the last of them: 1 a satchel, 2 one with a brass jaw, 3 a case (`station::porter`).
pub fn which_bag(who: Id) -> u8 {
    1 + (hash(who as u64, &[0xBA65]) % 3) as u8
}
/// Behind which hatch, or in which pocket: as the machines have it (`station::from`).
fn from_where(q: &Person, h: &Has, had: &mut Vec<u8>) -> u8 {
    let has = |s: Seat| q.droid.as_deref().is_some_and(|d| d.has(s));
    let dice = hash(q.id as u64, &[h.it.id as i64, h.it.n as i64, 0x40C]);
    match h.nook {
        Nook::Hand => if has(Seat::ArmR) || !has(Seat::ArmL) { from::HAND_R } else { from::HAND_L },
        Nook::Bag => from::BAG,
        Nook::Pocket => if dice & 1 == 0 { from::POCKET_L } else { from::POCKET_R },
        Nook::Hidden => {
            let long = size_of(&h.it).max_element();
            let paper = matches!(sort_of(&h.it), sort::PAPER | sort::CLOTH);
            let mut v: Vec<u8> = vec![];
            if paper { v.push(from::LINING); }
            if long < 0.24 && !paper && (has(Seat::ArmL) || has(Seat::ArmR)) { v.push(from::FIST); }
            let (arm, shin) = ([(Seat::ArmL, from::ARM_L), (Seat::ArmR, from::ARM_R)], [(Seat::LegL, from::SHIN_L), (Seat::LegR, from::SHIN_R)]);
            let k = (dice >> 1 & 1) as usize;
            if long < 0.32 { v.extend([arm[k], arm[1 - k]].iter().filter(|a| has(a.0)).map(|a| a.1)); }
            v.push(from::BACK);
            v.extend([shin[k], shin[1 - k]].iter().filter(|a| has(a.0)).map(|a| a.1));
            v.push(from::LINING);
            let f = v.iter().copied().find(|f| !had.contains(f)).unwrap_or(from::LINING);
            had.push(f);
            f
        }
    }
}

/// What there is written on a piece of paper that somebody has carried about with them.
const LETTERS: &[&str] = &[
    "Be back by six. The stove wants looking at. There is something for you behind the clock.",
    "To whom it may concern. It does as it is told, it does not break things, and it is very good with eggs. We are sorry to let it go.",
    "I have hung your coat by the door. Take it if it rains. You always say that it doesn't matter, and it does.",
    "If anybody asks, you were here all evening. Thank you. I mean it.",
    "We are not cross with you. It is only that we cannot keep you on. With love from all at number nine.",
    "When you read this the key is under the third pot. Water the third pot.",
    "Butter. Soap. A pound of nails. And something for yourself, whatever you like, up to a coin.",
    "You asked me whether I would write to you. This is me writing to you.",
    "Received in good order, one. Left arm a little stiff. Answers to its name.",
    "Happy birthday. We didn't know when it was, so we have said that it is today.",
    "They say that they do not keep you long there, and that you will be right as rain. Do as they tell you. I shall come on Marketday.",
    "Do not lend him any more money. He knows that you cannot say no.",
];
/// What somebody has about them who was somebody's until the day before yesterday: never the same twice, and never much. For whoever has come off a lorry, out of a town where nobody has been; and for
/// trying out a lever.
pub fn what_people_have(seed: u64) -> Vec<Stack> {
    let mut r = Rng::new(seed ^ 0x9AC7);
    let prop = |k: u16| Stack::new(item::goods(k), 1);
    let some = |id: u16, n: u16| Stack::new(id, n);
    let letter = |r: &mut Rng| Stack { text: Some(LETTERS[r.below(LETTERS.len())].into()), ..Stack::new(PAPER_SHEET, 1) };
    // ---- something of somebody's; something one works with; something small; something for the way; and now and then something that nobody would have expected
    let mut v = vec![match r.below(9) { 0 | 1 => letter(&mut r), 2 => prop(p::LOCKET), 3 => prop(p::MINIATURE), 4 => prop(p::LOCK_OF_HAIR), 5 => prop(p::LUCKY_COIN), 6 => prop(p::DARUMA), 7 => prop(p::DIARY), _ => some(CUT_FLOWER, 1) }];
    v.push(match r.below(10) { 0 => some(HAMMER, 1), 1 => some(SHEARS, 1), 2 | 3 => some(NEEDLE, 1), 4 => some(SAW, 1), 5 => some(ROPE_COIL, 1), 6 => some(SOAP, 1 + r.below(3) as u16), 7 => prop(p::HAIRBRUSH), 8 => some(COMPASS, 1), _ => some(KNIFE, 1) });
    if r.chance(0.8) { v.push(match r.below(8) { 0 => some(NAILS, 6 + r.below(30) as u16), 1 => some(SPRING, 1 + r.below(4) as u16), 2 => some(GEAR, 1 + r.below(3) as u16), 3 => some(THREAD, 1 + r.below(3) as u16), 4 => prop(p::MOUTH_ORGAN), 5 => prop(p::CARDS), 6 => some(LIGHTER, 1), _ => prop(p::SNUFFBOX) }); }
    if r.chance(0.6) { v.push(match r.below(7) { 0 | 1 => some(OIL, 1), 2 | 3 => some(CELL, 1), 4 => some(BANDAGE, 1 + r.below(3) as u16), 5 => some(RATION, 1), _ => prop(p::PEARS) }); }
    if r.chance(0.35) { v.push(match r.below(9) { 0 => prop(p::MUSIC_BOX), 1 => some(IRON_INGOT, 1 + r.below(3) as u16), 2 => some(DROID_ARM, 1), 3 => prop(p::HOURGLASS), 4 => prop(p::SQUEEZEBOX), 5 => prop(p::HAND_BELL), 6 => some(SAPPHIRE, 1), 7 => prop(p::CUCKOO), _ => prop(p::FIDDLE) }); }
    if r.chance(0.3) { v.push(letter(&mut r)); }
    v
}

impl Society {
    /// How much somebody minds that a thing goes: 0 not at all .. 1 they would rather go themselves.
    pub(in crate::life) fn holds_dear(&self, q: &Person, s: &Stack) -> f32 {
        let like = |i: Id| if i == q.id { 0.0 } else { q.tie(i).map_or(0.0, |t| t.like.max(0.0)) };
        let mut v: f32 = match sort_of(s) {
            sort::SOMEBODY => 0.75 + 0.25 * soul_of(Some(s)).map_or(0.0, like),
            // (it may be their own)
            sort::PART => if s.lump.as_ref().is_some_and(|l| l.limb.first == q.id) { 0.92 } else { 0.15 },
            sort::PAPER if s.text.is_some() => 0.62,
            sort::BOOK => 0.40,
            sort::MONEY => 0.32,
            sort::TRINKET => 0.34,
            sort::TOOL | sort::WEAPON => 0.28,
            sort::FOOD | sort::STUFF => 0.08,
            _ => 0.18,
        };
        if keepsake(s) { v = v.max(0.80); }
        if s.id == VOICE_BOX { v = v.max(0.80 + 0.2 * like(s.data as Id)); }
        if s.id == CELL { v = v.max(0.55); }
        if s.owner != 0 { v = v.max(0.45 + 0.4 * like(s.owner)); }
        // (somebody has given it to them, and they know who)
        if !matches!(s.id, COIN) && self.whose_gift(q, s) != 0 { v += 0.30; }
        (v + 0.10 * hash01(q.genome.dev, &[s.id as i64, 0xDEA2])).clamp(0.0, 1.0)
    }
    /// Who gave them that, if somebody did.
    pub(in crate::life) fn whose_gift(&self, q: &Person, s: &Stack) -> Id {
        let name = s.name();
        if name.len() < 3 { return 0; }
        q.memory.iter().rev().find(|m| m.act == Act::Gift && m.to == q.id && m.by != q.id && m.by != 0 && m.note.contains(&name)).map_or(0, |m| m.by)
    }

    // ------------------------------------------------------------- what is found

    /// What one of the four finds on somebody, in the order in which it is taken off them: what they are holding first, whoever is somebody next, and the largest before the smallest. The last of
    /// the four takes whatever is left, wherever it is: nobody goes on with anything.
    pub(super) fn is_found(&self, l: Place, who: Id, i: usize) -> Vec<Has> {
        let q = self.p(who);
        let fist = self.works.mills.at(l).and_then(|m| m.inside(who)).map_or(0, |i| i.fist);
        let mut v: Vec<Has> = all_they_have(q, fist).into_iter().filter(|h| { let k = found_by(h.nook, &h.it); k <= i || i + 1 == ROW.len() }).collect();
        let key = |h: &Has| (h.nook != Nook::Hand, soul_of(Some(&h.it)).is_none(), (-1000.0 * size_of(&h.it).max_element()) as i32, match h.at { At::Bag(n) | At::Closet(n) => n + 1, _ => 0 });
        v.sort_by_key(key);
        v
    }
    /// The same as the score has to know it: the how-manieth is which. More than it can count goes with the last of them.
    pub(super) fn things_for(&self, l: Place, who: Id, i: usize, j: &mut Job) -> Vec<Held> {
        let q = self.p(who);
        let all = self.is_found(l, who, i);
        let (lot, d) = self.works.mills.at(l).and_then(|m| m.token_of(who).and_then(|t| m.works.docket(t))).map_or((0, Docket::default()), |d| (d.lot, d.clone()));
        let mut had = vec![];
        for (n, h) in all.iter().take(THINGS).enumerate() {
            let size = size_of(&h.it);
            j.things[n] = Thing { size: size.into(), mass: h.it.mass(), sort: sort_of(&h.it), to: self.is_bound_for(l, lot, &d, &h.it), from: from_where(q, h, &mut had), dear: (self.holds_dear(q, &h.it) * 255.0) as u8 };
        }
        // (the one they look at)
        j.place = (0..all.len().min(THINGS)).max_by_key(|n| j.things[*n].dear).unwrap_or(0) as u8;
        all.iter().enumerate().map(|(n, h)| Held { n: n.min(THINGS - 1) as u8, at: h.at, id: h.it.id }).collect()
    }
    /// Where the fifth of them sends such a thing: `works::out`.
    pub(super) fn is_bound_for(&self, l: Place, lot: u32, d: &Docket, s: &Stack) -> u8 {
        if soul_of(Some(s)).is_some() { return out::HALL; }
        let now = self.clock.t;
        if d.letter == Letter::K || d.errand == Errand::Owner || self.works.mills.at(l).and_then(|m| m.page(lot)).is_some_and(|t| t.kept > now) { return out::CRATE; }
        // (what has a number on it was made out of somebody. It goes up, and is sold)
        if s.no() != 0 { return out::STORE; }
        let x = hash01(self.seed ^ lot as u64, &[s.id as i64, s.n as i64, s.data as i64, 0xB20C]);
        let worth = s.value() * s.n as f32;
        match sort_of(s) {
            sort::MONEY => out::BOX,
            // (it is read, and then it is burnt: it is warm there)
            sort::PAPER if !matches!(s.id, MAP | TAG) => out::STOVE,
            sort::FOOD => if x < 0.22 { out::SHELF } else { out::MOUTH },
            _ if keepsake(s) && worth < 4.0 => out::STOVE,
            _ if worth < 0.8 => out::MOUTH,
            sort::TRINKET | sort::BOTTLE | sort::CLOTH if x < 0.07 => out::SHELF,
            _ => out::STORE,
        }
    }

    // ------------------------------------------------------------- it is taken

    /// Out of somebody's things that one: by its place, or, if something else is there by now, whatever is the same; and nothing, if they have not got it any more.
    pub(super) fn comes_out(&mut self, who: Id, h: &Held) -> Option<Stack> {
        let q = &mut self.people[who as usize];
        let is = |s: &Option<Stack>| s.as_ref().is_some_and(|s| s.id == h.id);
        match h.at {
            At::Hand if is(&q.hand) => q.hand.take(),
            At::Money => {
                let n = q.coins.min(u16::MAX as f32) as u16;
                (n > 0).then(|| { q.coins -= n as f32; Stack::new(COIN, n) })
            }
            At::Closet(i) => {
                let k = q.closet.get(i as usize).filter(|w| WEAR0 + w.def == h.id).map(|_| i as usize).or_else(|| q.closet.iter().position(|w| WEAR0 + w.def == h.id))?;
                Some(Stack::garment(q.closet.remove(k)))
            }
            at => {
                let k = match at { At::Bag(i) if q.bag.slots.get(i as usize).is_some_and(is) => Some(i as usize), _ => q.bag.slots.iter().position(is) };
                k.and_then(|k| q.bag.slots[k].take()).or_else(|| if is(&q.hand) { q.hand.take() } else { None })
            }
        }
    }
    /// The k-th of the things that a machine has set about is in its hand from now on, and is not theirs any more; 255: nor is any other.
    pub(super) fn is_taken_off(&mut self, l: Place, g: &Graph, s: St, tok: Tok, k: u8) {
        let Some(It::Soul(who)) = self.works.mills.at(l).and_then(|m| m.works.flow.get(tok)).map(|t| t.c.it.clone()) else { return };
        let v: Vec<Held> = self.works.mills.at(l).and_then(|m| m.task(s)).map_or(vec![], |t| t.goods.iter().filter(|h| h.n == k || k == 255).copied().collect());
        let mut n: Vec<u8> = v.iter().map(|h| h.n).collect();
        n.dedup();
        for n in n { let of: Vec<Held> = v.iter().filter(|h| h.n == n).copied().collect(); self.goes_from_them(l, g, s, tok, who, n, &of); }
    }
    /// So many of their things go as one: what lies in the machine is what was in the pocket, whole, as itself.
    #[allow(clippy::too_many_arguments)]
    fn goes_from_them(&mut self, l: Place, g: &Graph, s: St, tok: Tok, who: Id, n: u8, of: &[Held]) {
        let Some(d) = self.works.mills.at(l).and_then(|m| m.works.docket(tok)).cloned() else { return };
        let v: Vec<Stack> = of.iter().filter_map(|h| self.comes_out(who, h)).collect();
        if v.is_empty() { return; }
        self.minds_that_it_went(l, s, who, &v);
        for x in &v { self.is_listed(l, d.lot, x, 0); }
        let (heads, goods): (Vec<Stack>, Vec<Stack>) = v.into_iter().partition(|s| soul_of(Some(s)).is_some());
        // ---- whoever was in there is somebody, and has a docket of their own
        for (k, id) in heads.iter().filter_map(|h| soul_of(Some(h))).enumerate() {
            let mut c = Docket { lot: d.lot, goes: out::HALL, ..Docket::default() };
            self.reads_the_scales(&It::Soul(id), &mut c);
            let Some(m) = self.works.mills.at_mut(l) else { return };
            (c.since, c.looked) = (m.works.flow.now, m.works.flow.now);
            let t = m.works.made(s, if k == 0 && goods.is_empty() { n } else { 40 + n + k as u8 }, c);
            m.works.flow.tok_mut(t).c.it = It::Soul(id);
            self.is_there_now(l, t);
        }
        if goods.is_empty() { return; }
        let goes = goods.iter().map(|x| self.is_bound_for(l, d.lot, &d, x)).max_by_key(|o| (*o == out::STORE, *o)).unwrap_or(out::STORE);
        let grams = (goods.iter().map(|x| x.mass()).sum::<f32>() * 1000.0).max(1.0) as u32;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let t = m.works.takes_off(g, s, tok, n, grams, goes);
        m.works.flow.tok_mut(t).c.it = It::Ware(Ware::Goods(goods));
        if self.live.contains(&who) { self.works.touched.push(who); }
    }
    /// It is the last second. Whatever a score has forgotten to take is taken all the same, and so is what has come to them while it went on; and behind the last of the four they have nothing left that is not on them.
    /// `spared`: this time it was only looked for, or given back.
    pub(super) fn is_let_go_without(&mut self, l: Place, g: &Graph, s: St, spared: bool) {
        let Some(i) = ROW.iter().position(|r| *r == g.posts[s as usize].id) else { return };
        let Some((tok, who)) = self.works.mills.at(l).and_then(|m| { let t = *m.works.flow.posts[s as usize].run.as_ref()?.toks.first()?; Some((t, m.works.flow.get(t).filter(|t| t.at == Where::In(s))?.c.who()?)) }) else { return };
        if !spared {
            let left: Vec<Held> = self.is_found(l, who, i).iter().map(|h| Held { n: THINGS as u8, at: h.at, id: h.it.id }).collect();
            // (all in one: there is a place for one more on the belt, as a rule, and if there is none it goes up by itself)
            if !left.is_empty() { self.goes_from_them(l, g, s, tok, who, 60, &left); }
            // (what is over, after the comma, was never in anybody's pocket)
            if i >= 1 { let q = &mut self.people[who as usize]; let n = std::mem::take(&mut q.coins); if n > 0.0 { self.into_the_till(l, n); } }
        }
        if i + 1 == ROW.len() && !spared { self.is_written(l, tok, Step::Emptied); }
        self.reads_again(l, tok);
    }

    // ------------------------------------------------------------- it is written down

    /// On their page, under what they had with them: that there is such a thing (nought), or where it has gone.
    pub(super) fn is_listed(&mut self, l: Place, lot: u32, s: &Stack, to: u8) {
        let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)) else { return };
        let what = a(s);
        if matches!(to, 0 | THROWN | PASSED) { if t.goods.len() < LISTED { t.goods.push((what, to)); } } else if let Some(g) = t.goods.iter_mut().find(|g| g.1 == 0 && g.0 == what) { g.1 = to; }
    }
    /// What somebody had with them who has such a number, and where each of it is now, as anybody there would say it: for their page in the ledger, and for whoever asks.
    pub fn what_became_of_it(&self, l: Place, lot: u32) -> Vec<(String, String)> {
        self.where_it_all_is(l, lot).into_iter().map(|(what, _, is)| (what, is)).collect()
    }
    /// The same in as few lines as it takes: a place, and what of theirs is there. Where the most of it is comes first.
    pub fn what_lies_where(&self, l: Place, lot: u32) -> Vec<(&'static str, String)> {
        let mut v: Vec<(&'static str, Vec<String>)> = vec![];
        for (what, place, _) in self.where_it_all_is(l, lot) {
            match v.iter_mut().find(|q| q.0 == place) { Some(q) => q.1.push(what), None => v.push((place, vec![what])) }
        }
        v.sort_by_key(|q| std::cmp::Reverse(q.1.len()));
        v.into_iter().map(|(place, what)| (place, what.join(", "))).collect()
    }
    /// What, in a word where, and as one would say it.
    fn where_it_all_is(&self, l: Place, lot: u32) -> Vec<(String, &'static str, String)> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let Some(t) = m.page(lot) else { return vec![] };
        // (what is under way there with their number on it, and what lies upstairs)
        let mut here: Vec<(String, &'static str, String)> = vec![];
        for q in m.works.flow.toks.iter().filter(|q| q.c.docket.lot == lot && lot != 0) {
            let It::Ware(Ware::Goods(v)) = &q.c.it else { continue };
            let (at, is) = match q.at { Where::Kept(..) => ("in the crate", "in the crate, for whoever comes for them"), Where::In(_) => ("looked at", "it is being looked at"), _ => ("on the belt", "on the belt") };
            here.extend(v.iter().map(|s| (a(s), at, is.to_string())));
        }
        for o in m.store.iter().filter(|o| o.lot == lot && lot != 0) {
            let It::Ware(Ware::Goods(v)) = &o.it else { continue };
            here.extend(v.iter().map(|s| (a(s), "in the Store", format!("in the Store, \u{a4}{:.0}", o.coins.max(1.0)))));
        }
        t.goods.iter().map(|(what, to)| {
            let (at, is): (&'static str, &str) = match *to {
                out::BOX => ("in the till", "in the till"),
                out::STOVE => ("in the stove", "it has been in the stove since"),
                out::SHELF => ("nowhere", "it was there, and then it was not"),
                out::MOUTH => ("down the flap", "down the flap, with the scrap"),
                out::HALL => ("upstairs", "up again, over the counter"),
                AGAIN => ("theirs again", "they have it back"),
                MISSING => ("taken", "somebody has had it off the belt"),
                THROWN => ("thrown away", "they have thrown it down the shaft"),
                PASSED => ("given away", "they have given it to somebody else in the row"),
                _ => match here.iter().position(|h| h.0 == *what) { Some(k) => return here.remove(k), None => ("sold", "sold") },
            };
            (what.clone(), at, is.to_string())
        }).collect()
    }
    /// Has somebody such a thing with them, by what they themselves call it?
    pub(super) fn has_again(q: &Person, what: &str) -> bool {
        q.hand.iter().chain(q.bag.slots.iter().flatten()).any(|s| the(s) == what)
    }

    // ------------------------------------------------------------- it is theirs again

    /// What there still is there with somebody's number on it, and where: on the belt, in the crate, in the Store. (What is just being looked at he has in his hands, and does not give away.)
    fn what_there_is_of(&self, l: Place, lot: u32) -> Vec<(At, Stack)> {
        let Some(m) = self.works.mills.at(l).filter(|_| lot != 0) else { return vec![] };
        let on = m.works.flow.toks.iter().filter(|t| t.c.docket.lot == lot && matches!(t.at, Where::On(_) | Where::Kept(..))).filter_map(|t| if let It::Ware(Ware::Goods(v)) = &t.c.it { Some((At::Token(t.id), v)) } else { None });
        let up = m.store.iter().filter(|o| o.lot == lot).filter_map(|o| if let It::Ware(Ware::Goods(v)) = &o.it { Some((At::Ticket(o.no), v)) } else { None });
        on.chain(up).flat_map(|(at, v)| v.iter().map(move |s| (at, s.clone()))).collect()
    }
    /// The things that lie in a machine which is to give them back, as its score has to know them. `shiny`: it only ever had what shines.
    pub(super) fn things_to_give(&self, l: Place, who: Id, shiny: bool, j: &mut Job) -> Vec<Held> {
        let lot = self.works.mills.at(l).and_then(|m| m.token_of(who).and_then(|t| m.works.docket(t))).map_or(0, |d| d.lot);
        let q = self.p(who);
        let mut had = vec![];
        let v: Vec<(At, Stack)> = self.what_there_is_of(l, lot).into_iter().filter(|x| !shiny || shines(&x.1)).collect();
        for (n, (_, s)) in v.iter().take(THINGS).enumerate() {
            let nook = kept_in(q, s, 0.0, 0);
            j.things[n] = Thing { size: size_of(s).into(), mass: s.mass(), sort: sort_of(s), to: 0, from: from_where(q, &Has { it: s.clone(), at: At::Hand, nook }, &mut had), dear: (self.holds_dear(q, s) * 255.0) as u8 };
        }
        j.place = (0..v.len().min(THINGS)).max_by_key(|n| j.things[*n].dear).unwrap_or(0) as u8;
        v.iter().enumerate().map(|(n, (at, s))| Held { n: n.min(THINGS - 1) as u8, at: *at, id: s.id }).collect()
    }
    /// It has begun, and what is to be given back lies in the machine: it is not on the belt any more, nor upstairs.
    pub(super) fn lies_there_for_them(&mut self, l: Place, s: St, lot: u32, goods: &[Held]) {
        for n in 0..THINGS as u8 {
            let v: Vec<Stack> = goods.iter().filter(|h| h.n == n).map(|h| h.at).collect::<Vec<_>>().into_iter().flat_map(|at| self.is_fetched_out(l, at)).collect();
            if v.is_empty() { continue; }
            let grams = (v.iter().map(|x| x.mass()).sum::<f32>() * 1000.0).max(1.0) as u32;
            let Some(m) = self.works.mills.at_mut(l) else { return };
            let now = m.works.flow.now;
            let t = m.works.made(s, n, Docket { what: Sort::Ware, lot, grams, goes: out::STORE, since: now, looked: now, ..Docket::default() });
            m.works.flow.tok_mut(t).c.it = It::Ware(Ware::Goods(v));
        }
    }
    /// The k-th of the things that lie there is in their hand again, or in their pocket; 255: all of them.
    pub(super) fn is_given_back(&mut self, l: Place, s: St, tok: Tok, k: u8) {
        let Some(It::Soul(who)) = self.works.mills.at(l).and_then(|m| m.works.flow.get(tok)).map(|t| t.c.it.clone()) else { return };
        let v: Vec<Tok> = self.works.mills.at(l).and_then(|m| m.works.flow.posts[s as usize].run.as_ref()).map_or(vec![], |r| r.things.iter().filter(|t| (t.0 == k || k == 255) && t.1 != 0).map(|t| t.1).collect());
        for t in v {
            let Some(c) = self.works.mills.at_mut(l).map(|m| m.works.flow.gone(t)) else { continue };
            let It::Ware(Ware::Goods(v)) = c.it else { continue };
            for x in v { self.is_theirs_again(l, who, c.docket.lot, x); }
        }
        self.reads_again(l, tok);
    }
    /// Off the belt, out of the crate, out of the Store: whatever was there under that number is not there any more.
    fn is_fetched_out(&mut self, l: Place, at: At) -> Vec<Stack> {
        let Some(m) = self.works.mills.at_mut(l) else { return vec![] };
        let it = match at {
            At::Token(t) if m.works.flow.get(t).is_some_and(|t| matches!(t.at, Where::On(_) | Where::Kept(..))) => m.works.flow.gone(t).it,
            At::Ticket(no) => match m.store.iter().position(|o| o.no == no) { Some(k) => m.store.remove(k).it, None => return vec![] },
            _ => return vec![],
        };
        if let It::Ware(Ware::Goods(v)) = it { v } else { vec![] }
    }
    /// Money into the purse, a coat on, if they have none on by now, and everything else into the bag; and what there is no room for is upstairs, on a shelf.
    fn is_theirs_again(&mut self, l: Place, who: Id, lot: u32, s: Stack) {
        let name = the(&s);
        self.is_listed(l, lot, &s, AGAIN);
        if let Some(i) = self.works.mills.at_mut(l).and_then(|m| m.minds.iter_mut().find(|i| i.who == who)) { if let Some(k) = i.lost.iter().position(|x| x.what == name) { i.lost.remove(k); } }
        let q = &mut self.people[who as usize];
        if s.id == COIN { q.coins += s.n as f32; return; }
        let left = match s.wear.clone() {
            Some(w) => { if q.wear.items.iter().any(|o| o.slot() == w.slot()) { q.closet.push(w); } else if let Some(old) = q.wear.put(w) { q.closet.push(old); } None }
            None => q.bag.add(s),
        };
        q.dressed = q.outfit_key();
        if let Some(s) = left { self.shelve(l, s); }
        if self.live.contains(&who) { self.works.touched.push(who); }
    }
    /// What was theirs is given back to them, as far as nobody has bought it, burnt it or kept it: it is on the belt still, or in the crate, or upstairs with their number on it; and their money is in the till.
    pub(super) fn has_it_back(&mut self, l: Place, who: Id, lot: u32) {
        for (at, _) in self.what_there_is_of(l, lot) { for s in self.is_fetched_out(l, at) { self.is_theirs_again(l, who, lot, s); } }
        let had = self.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)).map_or(0.0, |t| std::mem::take(&mut t.had));
        if had > 0.0 { let n = self.from_the_till(l, had); self.people[who as usize].coins += n; }
    }

    // ------------------------------------------------------------- what the fifth of them does with it

    /// The things that lie before him, as his score has to know them; and he has made up his mind where each goes, so that he does not say one thing and do the other.
    pub(super) fn things_before_him(&mut self, l: Place, g: &Graph, s: St, up: bool, things: &[(u8, Tok)], j: &mut Job) {
        let (mut owes, mut full) = (vec![], self.works.mills.at(l).map_or(0, |m| m.works.flow.kept(s).count()));
        for (n, t) in things {
            let Some(m) = self.works.mills.at_mut(l) else { return };
            let to = if up { out::HALL } else { match m.works.sends_off(g, s, *t, &owes, full) { 0 => out::STORE, x => x } };
            full += (to == out::CRATE) as usize;
            match to { out::STORE => owes.push("broker.store"), out::HALL => owes.push("broker.hall"), _ => {} }
            m.works.flow.tok_mut(*t).c.docket.goes = to;
            let Some(c) = m.works.flow.get(*t).map(|t| (t.c.it.clone(), t.c.docket.lot)) else { continue };
            let whose = m.page(c.1).map_or(0, |t| t.who);
            let Some(q) = j.things.get_mut(*n as usize) else { continue };
            *q = match &c.0 {
                It::Soul(id) => { let k = self.p(*id).droid.as_deref().map_or(1.0, |d| d.tall() / 1.7); Thing { size: [0.24 * k, 0.29 * k, 0.26 * k], mass: self.p(*id).droid.as_deref().map_or(5.0, |d| d.mass()), sort: sort::SOMEBODY, to, dear: 255, ..Thing::default() } }
                It::Ware(Ware::Goods(v)) if !v.is_empty() => { let x = &v[0]; Thing { size: size_of(x).into(), mass: v.iter().map(|x| x.mass()).sum(), sort: sort_of(x), to, dear: if whose != 0 { (self.holds_dear(self.p(whose), x) * 255.0) as u8 } else { 0 }, ..Thing::default() } }
                _ => Thing { size: [0.2, 0.1, 0.2], mass: 0.5, sort: sort::STUFF, to, ..Thing::default() },
            };
        }
        j.place = (0..things.len().min(THINGS)).max_by_key(|n| j.things[*n].dear).unwrap_or(0) as u8;
    }
    /// He has put it somewhere within his own four walls: into the money box, the stove, the crate, on to the shelf of whoever works there, down the flap.
    pub(super) fn is_put_away(&mut self, l: Place, s: St, tok: Tok, to: u8) {
        let Some((it, lot)) = self.works.mills.at(l).and_then(|m| m.works.flow.get(tok)).map(|t| (t.c.it.clone(), t.c.docket.lot)) else { return };
        // (whoever is somebody is not put anywhere: they go up, when it is over)
        let It::Ware(Ware::Goods(v)) = it else { return };
        if to == out::CRATE { if let Some(m) = self.works.mills.at_mut(l) { m.works.keep(s, tok, None); } return; }
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.gone(tok); }
        for x in v {
            // (nobody burns what has somebody in it, whatever he had made up his mind to: it goes up)
            let to = if x.no() != 0 { out::STORE } else { to };
            self.is_listed(l, lot, &x, if x.id == COIN { out::BOX } else if to == out::STORE { 0 } else { to });
            match to {
                _ if x.id == COIN => self.is_money(l, lot, &x),
                out::STOVE => self.is_burnt(l, s, lot, x),
                out::SHELF => if let Some(x) = self.is_kept_by_somebody(l, s, lot, x) { self.is_scrap(l, &x); },
                out::MOUTH => self.is_scrap(l, &x),
                _ => self.into_the_store(l, Cargo { docket: Docket { what: Sort::Ware, lot, ..Docket::default() }, it: It::Ware(Ware::Goods(vec![x])) }),
            }
        }
    }
    /// It goes into the till; and it is written down how much that was, for the case that somebody comes for them.
    pub(super) fn is_money(&mut self, l: Place, lot: u32, s: &Stack) {
        self.into_the_till(l, s.n as f32);
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)) { t.had += s.n as f32; }
    }
    /// So many grams more of whatever that is.
    pub(super) fn is_scrap(&mut self, l: Place, s: &Stack) {
        let of = match sort_of(s) { sort::PAPER | sort::BOOK | sort::CLOTH | sort::FOOD | sort::BAG => Bulk::Rags, sort::BOTTLE => Bulk::Glass, _ => Bulk::Metal };
        if let Some(m) = self.works.mills.at_mut(l) { m.tank[of as usize] += (s.mass() * 1000.0) as u64; }
    }
    /// Paper is read first. Whoever has read it knows it from then on, and is the only one.
    fn is_burnt(&mut self, l: Place, s: St, lot: u32, x: Stack) {
        let now = self.clock.t;
        let whose = self.works.mills.at(l).and_then(|m| m.page(lot)).map(|t| (t.who, t.name.clone())).unwrap_or_default();
        let reads = self.works.mills.at(l).map_or(0, |m| m.runs_it(s));
        if let Some(t) = x.text.as_deref().filter(|t| !t.trim().is_empty()) {
            let first: String = t.split_whitespace().take(24).collect::<Vec<_>>().join(" ");
            if reads != 0 && self.p(reads).wakeful() { self.people[reads as usize].note(now, format!("There was a letter in the things of {}. It said: \"{first}\". I read it, and then I put it in the stove. It is what I am there for.", if whose.1.is_empty() { "somebody" } else { &whose.1 }), 0.45, if whose.0 != 0 { vec![whose.0] } else { vec![] }); }
        }
        self.is_scrap(l, &x);
    }
    /// Somebody of the staff has seen something that they like, and it is not written down. What nobody of them wants comes back.
    fn is_kept_by_somebody(&mut self, l: Place, s: St, lot: u32, x: Stack) -> Option<Stack> {
        let now = self.clock.t;
        let v: Vec<Id> = self.works.mills.at(l).map_or(vec![], |m| m.crew.iter().filter(|h| h.ways.bent != super::taste::Bent::Exact).map(|h| h.id).collect());
        if v.is_empty() { return Some(x); }
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, s as i64, lot as i64, x.id as i64, 0x5E1F]));
        let who = v[r.below(v.len())];
        let left = self.people[who as usize].bag.add(x);
        if left.is_none() { if let Some(m) = self.works.mills.at_mut(l) { m.writes(lot, now, Step::Missing); } }
        left
    }
    /// Up on the wire, and into the hall upstairs. Whoever was in somebody else's bag has a number of their own from now on, and waits like all the others; and things that have been sent up again are had by
    /// whoever has brought them, or lie behind the counter.
    pub(super) fn is_up_in_the_hall(&mut self, l: Place, c: Cargo) {
        let lot = c.docket.lot;
        let (by, whose) = self.works.mills.at(l).and_then(|m| m.page(lot)).map_or((0, String::new()), |t| (t.by, t.name.clone()));
        let now = self.clock.t;
        match c.it {
            It::Soul(id) => {
                // (somebody's papers they may be on. Then nobody lays a hand on them, but they are there)
                let theirs = self.p(id).droid.as_deref().is_some_and(|d| d.owner != 0);
                self.opens_a_page(l, id, by, &format!("was in the bag of {}", if whose.is_empty() { "somebody" } else { &whose }), 0.0);
                if let Some(d) = self.people[id as usize].droid.as_deref_mut() { d.firm = Some(l); }
                self.stands_in_the_hall(l, super::Arrival { who: id, by, at: now, letter: if theirs { Letter::K } else { Letter::None }, ..super::Arrival::default() });
            }
            It::Ware(Ware::Goods(v)) => for s in v {
                self.is_listed(l, lot, &s, out::HALL);
                let has = by != 0 && self.p(by).alive() && self.p(by).town == l.0;
                if s.id == COIN { if has { self.people[by as usize].coins += s.n as f32; } else { self.is_money(l, lot, &s); } continue; }
                if let Some(s) = if has { self.people[by as usize].bag.add(s) } else { Some(s) } { self.shelve(l, s); }
            },
            it => self.into_the_store(l, Cargo { docket: c.docket, it }),
        }
    }
    /// Once a minute: what lies in the crate for somebody whom nobody has come for, or of whom there is nothing left, goes up into the Store after all.
    pub(super) fn clears_the_crate(&mut self, l: Place, g: &Graph) {
        let Some(s) = g.find("broker") else { return };
        let now = self.clock.t;
        let Some(m) = self.works.mills.at(l) else { return };
        let kept = |lot: u32| m.page(lot).is_some_and(|t| t.kept > now && !t.steps.iter().any(|s| matches!(s.1, Step::Ended(_) | Step::Sold(..)))) || m.works.flow.toks.iter().any(|t| t.c.docket.lot == lot && t.c.docket.some && (t.c.docket.letter == Letter::K || t.c.docket.errand == Errand::Owner));
        let v: Vec<Tok> = m.works.flow.kept(s).filter(|(_, t)| !kept(t.c.docket.lot)).map(|(_, t)| t.id).collect();
        for t in v {
            let Some(c) = self.works.mills.at_mut(l).map(|m| m.works.flow.gone(t)) else { return };
            let lot = c.docket.lot;
            if let It::Ware(Ware::Goods(v)) = c.it { for x in v { if x.id == COIN { self.is_listed(l, lot, &x, out::BOX); self.is_money(l, lot, &x); } else { self.into_the_store(l, Cargo { docket: Docket { what: Sort::Ware, lot, ..Docket::default() }, it: It::Ware(Ware::Goods(vec![x])) }); } } }
        }
    }
    /// Whoever has come off a lorry was somebody's until the other day, and has with them what somebody has with them. Thrown with dice of its own: whoever else there is has not changed by a hair.
    pub(super) fn has_something_with_them(&mut self, id: Id) {
        let mut r = Rng::new(hash(self.seed, &[id as i64, 0x9AC8]));
        let mut v = what_people_have(r.next_u64());
        let (hand, coins) = (r.chance(0.4), if r.chance(0.4) { 1.0 + r.below(7) as f32 } else { 0.0 });
        let q = &mut self.people[id as usize];
        if q.hand.is_none() && hand { q.hand = v.pop(); }
        for s in v { let _ = q.bag.add(s); }
        q.coins += coins;
    }
    /// Whoever hangs there has been past the four of them: they have nothing any more that is not on them. (For those who are there from the first morning on.)
    pub(super) fn has_nothing_with_them(&mut self, id: Id) {
        let q = &mut self.people[id as usize];
        q.bag.slots.iter_mut().for_each(|s| *s = None);
        (q.hand, q.coins) = (None, 0.0);
        q.closet.clear();
    }
}
