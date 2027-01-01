//! Weapons in the world: who deals in them, who goes and buys one, who is given one for as long as they stand at
//! the gate, who is left one, and where there are some that nobody has been back for.
//!
//! A weapon is one in particular from the day it is made, and goes on being that one. What the smith made on
//! Tuesday hangs at the dealer's on Thursday, goes home with somebody who had been frightened, over their chair and
//! to their daughter, who never liked it, and stands in the pawnbroker's window by the spring. So nothing here
//! counts weapons: it moves them. And whoever is out of sight does what they would do in sight (`haggle` is the same
//! bargain, watched).

use super::arms::{self, by_whom, calling, off_the_rack, rough_worth, same, Lack, Why, Wish, RACK};
use super::folk::{self, Firm};
use super::item::*;
use super::market::Market;
use super::med::{Hit, Part};
use super::mind::Goal;
use super::person::{Id, *};
use super::recall::{About, Haunt};
use super::society::{serves, Society};
use super::trade::civic;
use super::wield::worth;
use crate::civ::arch::{self, Cat, *};
use crate::civ::fallen;
use crate::civ::history::Kind as Size;
use crate::civ::plan;
use crate::rng::{hash, hash01};
use crate::time::{Clock, DAY};
use crate::world::block::{self, *};
use crate::world::wonders::Sight;
use bloom_arms::dice::Dice;
use bloom_arms::story::STORIES;
use serde::{Deserialize, Serialize};

type Kinds = &'static [(Class, f32)];
type Place = (u16, u16);

// ----------------------------------------------------------------------- shops

/// What sort of weapons a trade has about the place, and how many.
struct Rack {
    kinds: Kinds,
    /// in the poorest of such places, and in the richest
    many: (u8, u8),
    /// how likely each of them is to have been somebody's before
    used: f32,
    /// how much of it nobody would put their name to
    rough: f32,
}
impl Rack {
    fn due(&self, tier: u8) -> usize {
        let (a, b) = (self.many.0 as f32, self.many.1 as f32);
        (a + (b - a) * tier.min(4) as f32 / 4.0).round() as usize
    }
    fn takes(&self, c: Class) -> bool {
        self.kinds.iter().any(|k| k.0 == c)
    }
}

fn rack(a: u16) -> Option<Rack> {
    use Class::*;
    const SMITH: Kinds = &[(Knife, 1.0), (Cleaver, 0.5), (Hatchet, 0.8), (Sword, 0.6), (Mace, 0.4), (Spear, 0.6), (Bill, 0.6), (Sledge, 0.4), (Curved, 0.5), (Great, 0.15), (Crossbow, 0.2)];
    const IRON: Kinds = &[(Knife, 1.0), (Hatchet, 0.9), (Cleaver, 0.4), (Bill, 0.6), (Sledge, 0.5)];
    const SUNDRY: Kinds = &[(Knife, 1.0), (Hatchet, 0.5), (Cudgel, 0.3), (Bill, 0.3), (Stick, 0.4), (Whip, 0.2), (Scatter, 0.1)];
    const STALL: Kinds = &[(Knife, 1.0), (Cleaver, 0.6), (Hatchet, 0.5), (Bill, 0.4), (Whip, 0.3), (Bow, 0.4), (Pistol, 0.2), (Revolver, 0.15), (Scatter, 0.3), (Sword, 0.2)];
    const GATE: Kinds = &[(Spear, 1.0), (Crossbow, 0.8), (Bow, 0.6), (Rifle, 0.7), (Carbine, 0.3), (Shotgun, 0.4), (Scatter, 0.2), (Cudgel, 0.3), (Baton, 0.4)];
    const WIRED: Kinds = &[(Baton, 1.0), (Stick, 0.5)];
    const BRIGADE: Kinds = &[(Hatchet, 1.0), (Bill, 0.7), (Sledge, 0.5)];
    const BRUNT: Kinds = &[(Knife, 1.0), (Hatchet, 0.7), (Pistol, 0.7), (Shotgun, 0.5), (Rifle, 0.5), (Scatter, 0.4), (Cudgel, 0.4), (Spear, 0.4), (Revolver, 0.4), (Bow, 0.3)];
    let of = |kinds, many, used, rough| Some(Rack { kinds, many, used, rough });
    match arch::kin(a) {
        ARMS => of(RACK, (6, 12), 0.06, 0.02),
        PAWN => of(RACK, (2, 4), 1.0, 0.45),
        SMITHY => of(SMITH, (2, 4), 0.0, 0.0),
        TOOLSHOP => of(IRON, (2, 3), 0.0, 0.03),
        GENERAL => of(SUNDRY, (1, 2), 0.1, 0.05),
        MARKET_HALL => of(STALL, (2, 3), 0.4, 0.15),
        ELECTRONICS => of(WIRED, (1, 2), 0.0, 0.0),
        // what the town keeps by it, for whoever stands at its gates
        WATCH_HOUSE => of(calling(Role::Guard), (2, 5), 0.5, 0.0),
        PRISON => of(calling(Role::Guard), (3, 5), 0.6, 0.0),
        BARRACKS => of(calling(Role::Soldier), (6, 10), 0.4, 0.0),
        MEGA_KEEP => of(calling(Role::Soldier), (8, 8), 0.4, 0.0),
        // (there is a guardroom in most of what they are proudest of)
        MEGA_PIT | MEGA_HULK => of(calling(Role::Soldier), (8, 8), 0.6, 0.0),
        // and what gets one through a door with a fire behind it
        FIRE_STATION => of(BRIGADE, (1, 3), 0.4, 0.0),
        GATEHOUSE => of(GATE, (2, 3), 0.7, 0.0),
        WATCHTOWER => of(GATE, (1, 2), 0.7, 0.05),
        ARENA => of(calling(Role::Gladiator), (3, 5), 0.8, 0.05),
        CAMP => of(BRUNT, (1, 2), 1.0, 0.6),
        RUIN => of(BRUNT, (0, 2), 1.0, 0.5),
        _ => None,
    }
}
/// What only one people builds passes for something that everybody knows (`arch::kin`), and its firm says only for what.
/// In some of them there is a guardroom or a forge all the same, with racks on the walls: in a station that passes for a
/// hall, and a minster for a cathedral. What hangs there.
fn besides(a: u16) -> Option<Rack> {
    use crate::civ::own::{grau, metro, ossu, yuki};
    rack(match a {
        metro::INTERCHANGE | grau::GIBBET_COURT => WATCH_HOUSE,
        grau::BLACK_MINSTER => BARRACKS,
        yuki::SEATED_GIANT | ossu::CARVED_CLIFF => SMITHY,
        // (what is as large as a street has a guardroom in it if there are guards, and something to break a door down with if there are none)
        a if crate::civ::guild::marks::is_mark(a) => match ARCHES[a as usize].staff {
            s if s.contains("soldier") || s.contains("guard*1") => BARRACKS,
            s if s.contains("guard") || s.contains("captain") => WATCH_HOUSE,
            s if s.contains("smith") => SMITHY,
            _ => FIRE_STATION,
        },
        _ => return None,
    })
}
/// Does the town keep its own weapons there?
pub(super) fn is_armoury(a: u16) -> bool {
    matches!(arch::kin(a), WATCH_HOUSE | BARRACKS | PRISON | MEGA_KEEP)
}

/// What somebody writes on a ticket who has been brought a thing he does not know, and has to sell it.
fn passes_for(c: Class, d: &mut Dice) -> &'static str {
    d.pick::<&str>(match c {
        Class::Ray => &["hair curler, foreign", "soldering iron, hardly used", "lamp for a bicycle, no bicycle", "thing off a boat"],
        Class::Rail => &["length of drain with jars", "surveyor's instrument", "still, copper, incomplete"],
        Class::Long | Class::Spear => &["curtain pole, heavy", "telescope, wants a lens", "part of a loom"],
        Class::Emitter => &["gramophone, no horn", "church heater", "box with a grille"],
        Class::Arc => &["butter churn, electric", "medical apparatus, as seen"],
        Class::Prod => &["boat hook, hums", "back scratcher, for a tall person", "wand, from a theatre"],
        _ => &["ornament, heavy", "umbrella handle, foreign", "candlestick, one only"],
    })
}
/// Once in a blue moon somebody brings in a thing that they found in a field.
fn foundling(d: &mut Dice) -> Stack {
    let (m, kinds): (Maker, Kinds) = if d.chance(0.65) { (Maker::Visitor, &[(Class::Ray, 1.0), (Class::Rail, 0.25), (Class::Long, 0.35), (Class::Emitter, 0.15)]) } else { (Maker::Husbandry, &[(Class::Prod, 1.0), (Class::Arc, 0.2), (Class::Emitter, 0.2)]) };
    let kinds: Vec<(Class, f32)> = kinds.iter().copied().filter(|k| m.can_make(k.0)).collect();
    let c = kinds[d.weighted(&kinds.iter().map(|k| k.1).collect::<Vec<_>>())].0;
    let mut q = Piece::forge(m, c, 1 + d.weighted(&[1.0, 0.7, 0.3]) as u8, d);
    q.worn = d.range(20.0, 60.0) as u8;
    let mut s = Stack::armed(q);
    s.data = (s.data as f32 * d.range(0.2, 1.0)).ceil() as u32;
    s.text = Some(passes_for(c, d).to_string());
    s
}

/// The next weapon to come into a place, whatever has become of the ones before it. The same one every time in the
/// same world, and nobody's dice are touched.
fn next_in(seed: u64, l: Place, f: &mut Firm, r: &Rack, culture: u8, tier: u8) -> Stack {
    f.had += 1;
    let mut d = Dice::new(hash(seed, &[l.0 as i64, l.1 as i64, f.had as i64, 0x4152_4D53]));
    if f.trade == PAWN && d.chance(0.012) {
        return foundling(&mut d);
    }
    let used = d.chance(r.used);
    let mut s = Stack::armed(off_the_rack(r.kinds, culture, tier, used, r.rough, &mut d));
    if used {
        // whatever was left in it when it was brought in
        s.data = (s.data as f32 * d.f()).round() as u32;
    }
    s
}

/// What goes into the weapons that stand there, and how much of each such a place likes to have in the drawer.
pub(super) fn rounds(f: &Firm) -> Vec<(u16, u16)> {
    if f.trade == MUSEUM {
        // (behind glass, and empty)
        return vec![];
    }
    let dealer = f.trade == ARMS || is_armoury(f.trade);
    let mut v: Vec<(u16, u16)> = vec![];
    for q in f.stock.iter().filter_map(|s| s.piece) {
        let id = feed(q.class);
        // (nobody makes jars for what fell with the star. There is the one that came with it, or there is none)
        if id == 0 || id == STAR_JAR || v.iter().any(|x| x.0 == id) {
            continue;
        }
        let n = match id { ROUND => 48, HEAVY_ROUND => 30, SHELL => 24, POWDER_SHOT => 14, ARROW => 40, CELL | BOMB => 6, _ => 2 };
        v.push((id, if dealer { n } else { (n / 4).max(2) }));
    }
    v
}
/// How many weapons there are on the shelves.
fn stands(f: &Firm) -> usize {
    f.stock.iter().filter(|s| s.piece.is_some()).count()
}

/// Everything of the kind that a place has on the first morning.
pub fn lay_out(seed: u64, l: Place, f: &mut Firm, culture: u8, tier: u8) {
    if f.trade == MUSEUM {
        curiosities(seed, l, f, culture);
        return;
    }
    let Some(r) = rack(f.trade) else { return };
    for _ in 0..r.due(tier) {
        let s = next_in(seed, l, f, &r, culture, tier);
        if matches!(s.id, RAY_PISTOL | RAIL_GUN) {
            f.stock.give(STAR_JAR, 1);
        }
        let _ = f.stock.add(s);
    }
    load_up(f);
}
/// And something to put in every one of them.
fn load_up(f: &mut Firm) {
    for (id, n) in rounds(f) {
        let have = f.stock.count(id) as u16;
        if have < n {
            f.stock.give(id, n - have);
        }
    }
}
/// Under glass, with a card that says what the curator thinks it is.
fn curiosities(seed: u64, l: Place, f: &mut Firm, culture: u8) {
    let mut d = Dice::new(hash(seed, &[l.0 as i64, l.1 as i64, 0xC0_410]));
    let mut show = vec![(Maker::of_people(culture)[0].0, 3 + d.below(2) as u8)];
    show.push((Maker::of_people(((culture as usize + 1 + d.below(8)) % 9) as u8)[0].0, 2 + d.below(2) as u8));
    if d.chance(0.6) {
        show.push((*d.pick(&[Maker::Elder, Maker::Elder, Maker::Visitor, Maker::Husbandry]), 2));
    }
    for (m, good) in show {
        let kinds = m.makes();
        let c = kinds[d.weighted(&kinds.iter().map(|k| k.1).collect::<Vec<_>>())].0;
        let mut q = Piece::forge(m, c, good, &mut d);
        q.worn = d.range(50.0, 85.0) as u8;
        f.had += 1;
        let _ = f.stock.add(Stack { data: 0, ..Stack::armed(q) });
    }
}

/// Weapons a workshop has made and has no room for go on the cart, the finest first: whose they are, and what for.
pub(super) fn to_spare(li: u16, f: &mut Firm, tier: u8, cart: &mut Vec<(u16, Stack)>) {
    if ARCHES[f.trade as usize].cat != Cat::Craft {
        return;
    }
    let keep = rack(f.trade).map_or(1, |r| r.due(tier));
    let mut v: Vec<(f32, usize)> = f.stock.slots.iter().enumerate().filter_map(|(k, s)| Some((rough_worth(s.as_ref()?.piece.as_ref()?), k))).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, k) in v.into_iter().take(stands(f).saturating_sub(keep)) {
        cart.extend(f.stock.slots[k].take().map(|s| (li, s)));
    }
}
/// How many the carters will have about them, all of them together, before they buy no more.
const PACK: usize = 160;
/// What nobody in the town had room for the carters take off a smith's hands, one or two a day; it will hang in some
/// other town by the end of the week. What they do not take goes back on the wall.
pub(super) fn off_their_hands(f: &mut Firm, m: &mut Market, s: Stack, pack: &mut Vec<Stack>, took: &mut u8) {
    let s = if pack.len() >= PACK || *took >= 2 { f.stock.add(s) } else { Some(s) };
    // (somebody has put a sack of coal where it hung: then it goes along after all)
    let Some(s) = s else { return };
    let n = s.value() * 0.5 * (m.price(s.id) / s.def().value.max(0.01)).clamp(0.5, 1.6);
    m.good(s.id).stock += 0.5;
    f.coins += n;
    f.took += n;
    *took += 1;
    pack.push(s);
}
/// A place that is short of weapons takes what there is: from the smiths of the town if they have one to spare, then
/// what the carters have with them that people here would buy, and otherwise from wherever things come from. A town pays
/// out of its chest. Who is owed what for it comes back.
#[allow(clippy::too_many_arguments)]
pub(super) fn restock(seed: u64, l: Place, f: &mut Firm, m: &mut Market, purse: &mut f32, cart: &mut Vec<(u16, Stack)>, pack: &mut Vec<Stack>, culture: u8, tier: u8) -> Vec<(u16, f32)> {
    let mut owed = vec![];
    let Some(r) = rack(f.trade) else { return owed };
    // (a smith makes his own, and nobody calls at a camp fire)
    if matches!(f.trade, CAMP | RUIN) || ARCHES[f.trade as usize].cat == Cat::Craft {
        return owed;
    }
    let new = f.trade != PAWN;
    let town = civic(f.trade);
    // (one or two a day; and nobody puts the whole till into the window)
    for _ in 0..2 {
        if stands(f) >= r.due(tier) || !f.stock.slots.iter().any(|s| s.is_none()) {
            break;
        }
        let till = if town { *purse * 0.08 } else { f.coins * 0.45 };
        let price = |m: &Market, s: &Stack| s.value() * 0.62 * (m.price(s.id) / s.def().value.max(0.01)).clamp(0.5, 2.5);
        let near = (f.trade == ARMS || town).then(|| cart.iter().enumerate().filter(|(_, s)| r.takes(class_of(s.1.id).unwrap_or(Class::Board)) && price(m, &s.1) <= till).max_by(|a, b| a.1 .1.value().total_cmp(&b.1 .1.value())).map(|x| x.0)).flatten();
        let (s, bill) = match near {
            Some(k) => {
                let (li, s) = cart.swap_remove(k);
                let bill = price(m, &s);
                owed.push((li, bill));
                (s, bill)
            }
            None => {
                // (the one that has been longest on the road)
                let home = |q: &Piece| Maker::of_people(culture).iter().any(|m| m.0 == q.maker);
                let old = pack.iter().position(|s| new && s.piece.is_some_and(|q| r.takes(q.class) && home(&q)) && price(m, s) <= till);
                let s = match old { Some(k) => pack.remove(k), None => next_in(seed, l, f, &r, culture, tier) };
                let bill = price(m, &s);
                let g = m.good(s.id);
                g.want += 0.4;
                if bill > till {
                    // not today. The carter will have something else tomorrow
                    continue;
                }
                g.stock = (g.stock - 1.0).max(0.0);
                (s, bill)
            }
        };
        if town {
            *purse -= bill;
        } else {
            f.coins -= bill;
            f.paid += bill;
        }
        let _ = f.stock.add(s);
    }
    owed
}

/// What has just come off the anvil is given its maker's mark, and is as good as the hands that made it: whose people
/// they are, and how much they know.
pub(super) fn sign(seed: u64, l: Place, f: &mut Firm, culture: u8, skill: f32) {
    for k in 0..f.stock.slots.len() {
        let Some(c) = f.stock.slots[k].as_ref().filter(|s| s.piece.is_none()).and_then(|s| class_of(s.id)) else { continue };
        f.had += 1;
        let mut d = Dice::new(hash(seed, &[l.0 as i64, l.1 as i64, f.had as i64, 0x516E]));
        let q = wrought(culture, c, skill, f.grade, &mut d);
        let owner = f.stock.slots[k].as_ref().map_or(0, |s| s.owner);
        f.stock.slots[k] = Some(Stack { owner, ..Stack::armed(q) });
    }
}
impl Society {
    /// Somebody makes one with their own hands, where they work. What it is called.
    pub fn forge_one(&mut self, who: Id, l: Place, id: u16) -> String {
        let (Some(c), f) = (class_of(id), self.lots.entry(l).or_default()) else { return String::new() };
        f.had += 1;
        let mut d = Dice::new(hash(self.seed, &[l.0 as i64, l.1 as i64, f.had as i64, 0x516E]));
        let p = &mut self.people[who as usize];
        let s = Stack { data: 0, ..Stack::armed(wrought(p.culture, c, p.skill(Skill::Craft), f.grade, &mut d)) };
        let name = s.name();
        if let Some(s) = p.bag.add(s) {
            let _ = f.stock.add(s);
        }
        name
    }
}
/// A new one, by somebody of these people who is so good at it, on a bench that is so good.
pub fn wrought(culture: u8, c: Class, skill: f32, bench: u8, d: &mut Dice) -> Piece {
    let x = skill * 0.95 + bench as f32 * 0.14 + d.near(0.0, 0.2);
    let good = if x < 0.26 { 0 } else if x < 0.62 { 1 } else if x < 0.92 { 2 } else if x < 1.18 { 3 } else { 4 };
    Piece::forge(by_whom(culture, c, d), c, good, d)
}

// ----------------------------------------------------------------------- who starts out with what

/// What goes with the place somebody works at, and not with what they are: a stick for whoever walks behind cattle,
/// and for a trader the two or three things he has not got rid of yet.
pub fn of_the_trade(p: &mut Person, works_at: u16, clock: &Clock) {
    if !p.adult(clock) {
        return;
    }
    let mut d = Dice::new(hash(p.genome.dev, &[0x0F7A]));
    let empty = !p.bag.iter().any(|s| s.piece.is_some());
    if empty && matches!(works_at, BARN | PASTURE | STABLE) && matches!(p.role, Role::Farmer | Role::Herder) && d.chance(0.55) {
        const DROVER: Kinds = &[(Class::Stick, 1.2), (Class::Cudgel, 0.8), (Class::Whip, 0.7)];
        let mut q = off_the_rack(DROVER, p.culture, 1, true, 0.05, &mut d);
        q.worn = q.worn.min(55);
        let s = Stack::armed(q);
        if feed(q.class) != 0 {
            p.bag.give(feed(q.class), 1);
        }
        let _ = p.bag.add(s);
    }
    // (into a city that nobody knows of nobody has ever brought anything)
    if p.role == Role::Trader && !p.elder {
        for _ in 0..1 + d.below(3) {
            // (nobody walks for three days to sell people what they have at home)
            let from = ((p.culture as usize + 1 + d.below(8)) % 9) as u8;
            const PACK: Kinds = &[(Class::Pistol, 1.0), (Class::Revolver, 0.9), (Class::Knife, 1.2), (Class::Curved, 0.5), (Class::Sword, 0.6), (Class::Baton, 0.4), (Class::Whip, 0.3), (Class::Hatchet, 0.4), (Class::Bow, 0.3), (Class::Smg, 0.2)];
            let q = off_the_rack(PACK, from, 2, d.chance(0.3), 0.05, &mut d);
            if feed(q.class) != 0 {
                p.bag.give(feed(q.class), (q.facts().load as u16).clamp(2, 30));
            }
            let _ = p.bag.add(Stack { data: 0, ..Stack::armed(q) });
        }
    }
}

// ----------------------------------------------------------------------- buying and selling

/// What came of going to see about a weapon.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bargain {
    /// what they had, and have no longer
    pub sold: Option<Stack>,
    pub bought: Option<Stack>,
    /// and something to put in it
    pub rounds: Option<Stack>,
    /// coins out of their purse, all told; under nought, into it
    pub bill: f32,
    pub keeper: Id,
}

/// How many shots somebody would like to have about them for a weapon, and how many items that is.
fn enough(q: &Piece, armed: bool) -> u16 {
    let load = q.facts().load;
    if load == 0 || feed(q.class) == 0 {
        return 0;
    }
    if worth(q.class, load) > 1 { if armed { 2 } else { 1 } } else { (load as u16 * if armed { 3 } else { 1 }).clamp(4, 90) }
}
/// What they have to put into it, in items.
fn have(p: &Person, q: &Piece) -> u16 {
    p.bag.count(feed(q.class)).min(9999) as u16
}
/// Is it theirs to work with, and not to fight with? A cook does not sell her cleaver.
fn of_use(p: &Person, c: Class) -> bool {
    matches!((p.role, c), (Role::Butcher | Role::Cook, Class::Cleaver) | (Role::Medic, Class::Scalpel) | (Role::Woodcutter | Role::Builder, Class::Hatchet) | (Role::Miner | Role::Mason, Class::Sledge) | (Role::Herder, Class::Stick | Class::Whip | Class::Cudgel))
}

impl Society {
    /// What it goes for here, for one that costs so much elsewhere.
    fn dear(&self, town: u16, s: &Stack) -> f32 {
        self.towns[town as usize].market.price(s.id) / s.def().value.max(0.01)
    }

    /// How much somebody standing in a shop, with so much to spend, wants this one at that price: by what it is to be
    /// used for, by whether they like it, by whether they would know what to do with it, and by what it costs. Under a
    /// third they put it back. `mine` is what the best of their own is worth to them in a fight.
    pub(super) fn tempts(&mut self, id: Id, s: &Stack, price: f32, purse: f32, why: Why, mine: f32) -> f32 {
        let now = self.clock.t;
        let p = &mut self.people[id as usize];
        let (Some(w), Some(a)) = (s.facts(), s.arm()) else { return -1.0 };
        if price > purse {
            return -1.0;
        }
        let know = p.know(&w);
        if s.ticket().is_some() && know < 0.5 {
            // nobody wants a second-hand hair curler
            return -1.0;
        }
        let taste = p.fancy(&w, now);
        let c = w.piece.class;
        let better = (((p.trusts(&a, &w, 8.0, false) + 6.0) / (mine + 6.0)).ln() * 0.55).clamp(-0.8, 1.1);
        let (use_, like) = match why { Why::Trade => (1.0, 0.35), Why::Fright => (0.9, 0.5), Why::Fancy => (0.25, 1.35), Why::Rounds | Why::Rid => (0.5, 0.6) };
        // does it go with the work? A hunter wants to hit something at the edge of a wood; nobody takes a rifle to
        // the bank
        let fits = match calling(p.role).iter().find(|k| k.0 == c).map(|k| k.1) {
            Some(v) if p.role.armed() => (v.min(1.2) - 0.7) * 0.4,
            Some(_) => 0.12,
            None if p.role.armed() => -0.45,
            None if c.is_long() || w.weight > 6.0 => -0.55,
            None => -0.05,
        };
        // (and one of the sort that they have carried all along always goes with it)
        let fits = if p.bag.iter().any(|s| s.piece.is_some_and(|q| q.class == c && !c.is_tool())) { fits.max(0.08) } else { fits };
        let wish = p.lore.wish.map_or(0.0, |q| {
            let k = if q.piece.is_some_and(|x| same(&x, &w.piece)) { 0.7 } else if q.class == c { 0.22 + if q.maker == Some(w.piece.maker) { 0.2 } else { 0.0 } } else { 0.0 };
            k * q.want
        });
        // what one cannot make head or tail of is no use in the dark. For the wall it will do
        let odd = (0.5 - know).max(0.0) * if why == Why::Fancy { 1.0 } else { 2.0 };
        let dear = (price / purse.max(1.0)).powf(1.4) * 0.55 * if p.has_tag("thrifty") { 1.5 } else { 1.0 } * if why == Why::Fancy && p.has_tag("vain") { 0.6 } else { 1.0 };
        use_ * better + like * taste + fits + wish - odd - dear - w.piece.worn as f32 / 330.0
    }

    /// Somebody is in a shop about a weapon: they look at what there is, and take one, or not; leave the old one on the
    /// counter; and do not forget what goes in it. Nobody under age is served. Nothing at all came of it if it says
    /// nothing.
    pub fn deal_in_arms(&mut self, id: Id, l: Place) -> Option<Bargain> {
        let clock = self.clock;
        let i = id as usize;
        if id <= PLAYER || !self.people[i].alive() || !self.people[i].adult(&clock) || self.people[i].role == Role::Stock {
            return None;
        }
        let why = self.people[i].lore.lack.map(|k| k.why).or(self.people[i].lore.wish.map(|_| Why::Fancy))?;
        if !self.lots.get(&l).is_some_and(|f| folk::sells(f.trade)) {
            self.came_home_with_nothing(id);
            return None;
        }
        let armed = self.people[i].role.armed();
        let mut out = Bargain::default();
        out.keeper = self.present(l).find(|x| *x != id && self.lots[&l].staff.contains(x)).unwrap_or(0);

        // ---- what they have, and what they would give for the best of it
        let value = |p: &Person, s: &Stack| p.leans_on(s);
        let p = &self.people[i];
        let mine: Vec<(usize, f32)> = p.bag.slots.iter().enumerate().filter_map(|(k, s)| s.as_ref().filter(|s| s.piece.is_some()).map(|s| (k, value(p, s)))).collect();
        let best = mine.iter().map(|m| m.1).fold(6.0, f32::max);
        // the one they could do without: not the town's, nor what they work with, nor what they are fond of
        let old = {
            let v: Vec<(usize, f32, Stack)> = mine.iter().filter_map(|(k, v)| Some((*k, *v, p.bag.slots[*k].clone()?))).filter(|(_, _, s)| !p.on_loan(s) && s.piece.is_some_and(|q| !of_use(p, q.class) && rough_worth(&q) > 3.0)).collect();
            let now = clock.t;
            let p = &mut self.people[i];
            v.into_iter().map(|(k, v, s)| (p.fancy(&s.facts().expect("it has a piece"), now), v, k, s)).filter(|o| o.0 < 0.45 || why == Why::Rid).min_by(|a, b| (a.0 + a.1 / 200.0).total_cmp(&(b.0 + b.1 / 200.0)))
        };
        let fetches = |s: &Society, o: &Stack| (o.value() * s.dear(l.0, o).clamp(0.4, 2.0) * 0.5).min(s.lots[&l].coins * 0.8);

        // ---- one thing at a time: they came to be rid of it, or to have one
        if why == Why::Rid {
            if let Some((_, _, k, s)) = old {
                let n = fetches(self, &s);
                if n >= 1.0 && self.over_the_counter(id, l, k, n) {
                    out.sold = Some(s);
                    out.bill = -n;
                }
            }
        } else if why != Why::Rounds {
            let purse = (self.people[i].coins - 5.0).max(0.0) * match why { Why::Trade => 0.9, Why::Fright => 0.75, _ => if self.people[i].class() >= 3 { 0.7 } else { 0.55 } };
            let back = old.as_ref().map_or(0.0, |o| fetches(self, &o.3));
            // (the old one goes over the counter, unless there is still something it is better at)
            let changes = |p: &Person, s: &Stack| old.as_ref().is_some_and(|(like, was, _, o)| (!armed || o.piece.map(|q| q.class.is_long()) == s.piece.map(|q| q.class.is_long())) && (*was < value(p, s) || *like < -0.1));
            let there: Vec<(usize, Stack, f32)> = self.lots[&l].stock.slots.iter().enumerate().filter_map(|(k, s)| s.as_ref().filter(|s| s.piece.is_some()).map(|s| (k, s.clone(), s.value() * self.dear(l.0, s).clamp(0.5, 3.0) * 1.2))).collect();
            // (whoever really wants one is not so particular)
            let least = 0.33 - 0.2 * (self.people[i].lore.lack.map_or(0.0, |k| k.want) - 0.5).max(0.0);
            let mut pick: Option<(f32, usize, f32)> = None;
            for (k, s, price) in &there {
                let back = if back >= 1.0 && changes(&self.people[i], s) { back } else { 0.0 };
                if *price > self.people[i].coins + back - 1.0 {
                    continue;
                }
                let v = self.tempts(id, s, *price, purse + back * 0.8, why, best);
                if v > least && pick.is_none_or(|b| v > b.0) {
                    pick = Some((v, *k, *price));
                }
            }
            if let Some((_, k, price)) = pick {
                let f = self.lots.get_mut(&l).expect("looked at above");
                let mut s = f.stock.slots[k].take().expect("chosen from it");
                f.coins += price;
                f.took += price;
                s.trade();
                s.owner = 0;
                let q = s.piece.expect("only those were looked at");
                let g = self.towns[l.0 as usize].market.good(s.id);
                g.want += 1.0;
                if self.towns[l.0 as usize].treasury < 4000.0 {
                    self.towns[l.0 as usize].treasury += price * 0.08;
                }
                let p = &mut self.people[i];
                p.coins -= price;
                out.bill += price;
                p.lore.learn(&q, 0.03);
                p.mood.joy = (p.mood.joy + 0.12).min(1.0);
                p.need.safety = (p.need.safety + 0.15).min(1.0);
                let changes = changes(&self.people[i], &s);
                if let Some((_, _, k, o)) = old.filter(|_| changes && back >= 1.0) {
                    if self.over_the_counter(id, l, k, back) {
                        out.sold = Some(o);
                        out.bill -= back;
                    }
                }
                self.hand_to(id, s.clone());
                out.bought = Some(s);
            }
        }
        // ---- and what goes into it
        let p = &self.people[i];
        let want: Vec<(u16, u16)> = p.bag.iter().filter_map(|s| s.piece.filter(|_| why != Why::Rid && !p.on_loan(s))).map(|q| (feed(q.class), enough(&q, armed).saturating_sub(have(p, &q)))).filter(|w| w.0 != 0 && w.1 > 0).collect();
        for (it, n) in want {
            let one = def(it).value * (self.towns[l.0 as usize].market.price(it) / def(it).value.max(0.01)).clamp(0.5, 3.0) * 1.2;
            let f = self.lots.get_mut(&l).expect("looked at above");
            let p = &mut self.people[i];
            let n = n.min(f.stock.count(it) as u16).min(((p.coins * 0.6) / one.max(0.01)) as u16);
            if n == 0 {
                continue;
            }
            f.stock.take(it, n);
            f.coins += one * n as f32;
            f.took += one * n as f32;
            p.coins -= one * n as f32;
            p.bag.give(it, n);
            self.towns[l.0 as usize].market.good(it).want += n as f32 * 0.5;
            out.bill += one * n as f32;
            out.rounds = Some(Stack::new(it, n));
        }
        let done = out.sold.is_some() || out.bought.is_some() || out.rounds.is_some();
        if done {
            let lore = &mut self.people[i].lore;
            lore.lack = None;
            if out.bought.is_some() {
                lore.wish = None;
            }
        } else {
            self.came_home_with_nothing(id);
        }
        // a word with whoever keeps the shop
        if out.keeper != 0 {
            self.meet(id, out.keeper, 0.15);
        }
        done.then_some(out)
    }
    /// One of their own, left at a shop for so much.
    fn over_the_counter(&mut self, id: Id, l: Place, slot: usize, n: f32) -> bool {
        let Some(f) = self.lots.get_mut(&l).filter(|f| f.coins >= n && f.stock.slots.iter().any(|s| s.is_none())) else { return false };
        let p = &mut self.people[id as usize];
        let Some(mut s) = p.bag.slots.get_mut(slot).and_then(|s| s.take()) else { return false };
        s.trade();
        s.owner = 0;
        self.towns[l.0 as usize].market.good(s.id).stock += 1.0;
        let _ = f.stock.add(s);
        f.coins -= n;
        f.paid += n;
        p.coins += n;
        true
    }
    /// There was nothing there for them, or nothing they could pay for. Three times, and it can wait.
    fn came_home_with_nothing(&mut self, id: Id) {
        let lore = &mut self.people[id as usize].lore;
        match &mut lore.lack {
            Some(k) => {
                k.tried += 1;
                k.want = if k.tried >= 3 { 0.0 } else { k.want * 0.75 };
            }
            None => {
                if let Some(w) = &mut lore.wish {
                    w.want *= 0.6;
                    if w.want < 0.12 {
                        lore.wish = None;
                    }
                }
            }
        }
    }
    /// Which sort of shop somebody would rather go to about what they are after.
    pub(super) fn deals_in(&self, id: Id, l: Place) -> f32 {
        let p = &self.people[id as usize];
        let poor = p.class() <= 1;
        match (self.arch(l), p.lore.lack.map(|k| k.why)) {
            (ARMS, Some(Why::Rounds)) => 0.9,
            (ARMS, _) => 0.55,
            (PAWN, Some(Why::Rid)) => 0.7,
            (PAWN, Some(Why::Rounds)) => -0.6,
            (PAWN, _) => if poor { 0.4 } else { 0.0 },
            (SMITHY, Some(Why::Rounds)) => -0.4,
            _ => 0.1,
        }
    }
    /// Whoever has lived somewhere for years, and is grown, knows where a blade or a gun is to be had: the two nearest, more
    /// or less. There is only so much room in a head: in a full one that takes the place of somewhere they can do
    /// without, because they know another that is good for the same, and if there is none they have to ask. (With dice of
    /// its own: whatever else they know is what they would know if nobody sold anything of the kind.)
    pub(super) fn know_the_armourer(&mut self, id: Id) {
        let (i, clock, now) = (id as usize, self.clock, self.clock.t);
        let p = &self.people[i];
        let (town, age, post, home) = (p.town, p.age(&clock), p.post.map(|h| (h.town, h.lot)), p.home.map(|h| (h.town, h.lot)));
        if age < 18.0 {
            return;
        }
        let at = home.map_or(p.at, |h| self.entry(h));
        let far = |s: &Society, l: Place| { let e = s.entry(l); (e[0] - at[0]).hypot(e[2] - at[2]) };
        let mut v: Vec<(f32, Place)> = self.towns[town as usize].uses[Goal::Arm as usize].iter().map(|l| (town, *l)).map(|l| (far(self, l) * (0.7 + 0.6 * hash01(id as u64, &[l.1 as i64, 7])), l)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, l) in v.into_iter().take(2) {
            if !self.land.stands(l) || self.people[i].place(l).is_some() {
                continue;
            }
            let near = (1.0 - far(self, l) / 260.0).clamp(0.1, 1.0);
            let r = [11, 12, 13].map(|k| hash01(id as u64, &[l.1 as i64, k]));
            let hours = |open: bool| (0..24).filter(|h| self.lots.get(&l).is_some_and(|f| f.is_open(*h as f32 + 0.5) == open)).fold(0u32, |a, h| a | 1 << h);
            let times = ((4.0 + age.min(60.0) * 0.8) * near * (0.5 + r[0])) as u16 + 1;
            let h = Haunt { worth: 0.12 + (r[1] - 0.4) * 0.6, when: now - r[2] as f64 * DAY * (1.0 + 3.0 * (1.0 - near) as f64), times, open: hours(true), shut: hours(false), heads: 1.0, ..Haunt::new(About::Place, Some(l), self.entry(l), now) };
            let known: Vec<(usize, Place, f32)> = self.people[i].haunts.iter().enumerate().filter(|o| o.1.what == About::Place).filter_map(|(k, o)| Some((k, o.lot?, o.firm(now)))).collect();
            if known.len() >= h.most() {
                let good = |l: Place| serves(self.arch(l));
                let less = known.iter().filter(|k| Some(k.1) != post && Some(k.1) != home && good(k.1).iter().all(|g| known.iter().any(|o| o.0 != k.0 && good(o.1).contains(g))));
                let Some(k) = less.min_by(|a, b| a.2.total_cmp(&b.2)).map(|k| k.0) else { return };
                self.people[i].haunts.swap_remove(k);
            }
            self.people[i].impress(h, if Some(l) == post { 1.0 } else { 0.55 + 0.45 * near });
        }
    }

    // ------------------------------------------------------------- in the town's service, and out of it

    /// Where a town keeps its own.
    pub(super) fn armouries(&self, ti: usize) -> Vec<Place> {
        (0..self.land.towns[ti].lots.len() as u16).map(|li| (ti as u16, li)).filter(|l| self.lots.get(l).is_some_and(|f| is_armoury(f.trade))).collect()
    }
    /// Overnight: whoever has begun to stand watch is given something to do it with, whoever has stopped hands it back,
    /// and everybody else finds out in their own time whether there is something they lack.
    pub(super) fn see_to_arms(&mut self, ti: usize) {
        let day = self.clock.day();
        let places = self.armouries(ti);
        let folk = self.towns[ti].folk.clone();
        for id in folk {
            let p = &self.people[id as usize];
            if id <= PLAYER || p.role == Role::Stock || !p.alive() {
                continue;
            }
            let served = matches!(p.role, Role::Guard | Role::Soldier | Role::Captain | Role::Gladiator);
            if p.lore.lent.is_some() && !served && !self.live.contains(&id) {
                self.hand_back(id, places.first().copied());
            }
            if self.people[id as usize].role.armed() {
                self.fit_out(id, &places, served);
            } else if (id as i64 + day) % 5 == 0 && !self.people[id as usize].made() {
                self.think_of_arms(id);
            }
        }
    }

    /// What was lent goes back where it came from, and what goes into it as well.
    pub(super) fn hand_back(&mut self, id: Id, to: Option<Place>) {
        let p = &mut self.people[id as usize];
        let k = p.bag.slots.iter().position(|s| s.as_ref().is_some_and(|s| p.on_loan(s)));
        // (where there is nobody to give it to, it is theirs now)
        let (Some(k), Some(f)) = (k, to.and_then(|l| self.lots.get_mut(&l))) else {
            p.lore.lent = None;
            return;
        };
        p.lore.lent = None;
        let s = p.bag.slots[k].take().expect("found it there");
        let it = s.piece.map_or(0, |q| feed(q.class));
        if it != 0 && !p.bag.iter().any(|s| s.piece.is_some_and(|q| feed(q.class) == it)) {
            for r in p.bag.pull(it, 9999) {
                let _ = f.stock.add(r);
            }
        }
        if let Some(s) = f.stock.add(s) {
            let _ = p.bag.add(s);
        }
    }

    /// Somebody whose work wants a weapon: have they one, do they know their way about it, is there anything in it?
    fn fit_out(&mut self, id: Id, places: &[Place], served: bool) {
        let i = id as usize;
        let (clock, day) = (self.clock, self.clock.day());
        if !self.people[i].adult(&clock) || !self.people[i].could_hold_one() {
            return;
        }
        let role = self.people[i].role;
        let suits = |c: Class| !c.is_tool() || calling(role).iter().any(|k| k.0 == c);
        let theirs = self.people[i].bag.iter().filter_map(|s| s.piece).find(|q| suits(q.class));
        let q = match theirs {
            Some(q) => q,
            None if served => {
                self.issue(id, places);
                // (and what goes into it, there and then)
                let p = &self.people[i];
                let Some(q) = p.bag.iter().find(|s| p.on_loan(s)).and_then(|s| s.piece) else { return };
                q
            }
            None => return self.lacks(id, Why::Trade, 0.8, day),
        };
        // a day with it is a day with it
        let p = &mut self.people[i];
        p.lore.learn(&q, 0.012);
        p.practise(if q.class.flies() { Skill::Aim } else { Skill::Fight }, 0.35);
        let it = feed(q.class);
        if it == 0 {
            return;
        }
        let (has, want) = (have(p, &q), enough(&q, true));
        if has * 2 >= want {
            return;
        }
        if !served {
            self.lacks(id, Why::Rounds, 0.45, day);
            return;
        }
        // the town sees to it that its watch has something to put in them
        let mut n = want - has;
        for l in places {
            let Some(f) = self.lots.get_mut(l) else { continue };
            // (a shop keeps a few back for whoever comes in for one)
            let spare = if is_armoury(f.trade) { n } else { n.min((f.stock.count(it) as u16).saturating_sub(2)) };
            for r in f.stock.pull(it, spare) {
                n -= r.n;
                let _ = self.people[i].bag.add(r);
            }
            if n == 0 {
                return;
            }
        }
        let t = &mut self.towns[self.people[i].town as usize];
        n = n.min((t.treasury * 0.05 / t.market.price(it).max(0.01)) as u16).min(t.market.good(it).stock as u16);
        if n > 0 {
            if let Some(bill) = t.market.buy(it, n as f32) {
                t.treasury -= bill;
                self.people[i].bag.give(it, n);
            }
        } else {
            t.market.good(it).want += 2.0;
        }
    }

    /// Out of the armoury, and not for good; or, where the armoury is empty, bought by the town.
    fn issue(&mut self, id: Id, places: &[Place]) {
        let i = id as usize;
        let role = self.people[i].role;
        let mut best: Option<(f32, Place, usize)> = None;
        for l in places {
            for (k, s) in self.lots[l].stock.slots.iter().enumerate() {
                let Some((s, w, a)) = s.as_ref().filter(|s| s.piece.is_some()).and_then(|s| Some((s, s.facts()?, s.arm()?))) else { continue };
                let fit = calling(role).iter().find(|k| k.0 == s.piece.expect("looked").class).map_or(0.15, |k| k.1);
                let v = self.people[i].trusts(&a, &w, 8.0, false) * (0.4 + fit);
                if best.is_none_or(|b| v > b.0) {
                    best = Some((v, *l, k));
                }
            }
        }
        let got = match best {
            Some((_, l, k)) => self.lots.get_mut(&l).and_then(|f| f.stock.slots[k].take()),
            None => {
                let town = self.people[i].town;
                let mut d = Dice::new(hash(self.seed, &[id as i64, self.clock.day(), 0x1553]));
                let whose = if self.people[i].elder { arms::BEFORE } else { self.land.towns[town as usize].culture };
                let q = off_the_rack(calling(role), whose, 1, d.chance(0.5), 0.0, &mut d);
                let s = Stack::armed(q);
                let bill = s.value() * 0.7;
                let t = &mut self.towns[town as usize];
                (bill < t.treasury * 0.2).then(|| {
                    t.treasury -= bill;
                    s
                })
            }
        };
        let day = self.clock.day();
        let Some(s) = got else { return self.lacks(id, Why::Trade, 0.8, day) };
        let p = &mut self.people[i];
        p.lore.lent = s.piece.map(|q| (q.class, q.seed));
        p.lore.lack = None;
        if let Some(s) = p.bag.add(Stack { owner: 0, ..s }) {
            // (pockets full of bread: then the armoury keeps it)
            p.lore.lent = None;
            if let Some(f) = places.first().and_then(|l| self.lots.get_mut(l)) {
                let _ = f.stock.add(s);
            }
        }
    }

    /// There is something they will have to go and see about, unless they have been, and it was no use.
    fn lacks(&mut self, id: Id, why: Why, want: f32, day: i64) {
        let k = &mut self.people[id as usize].lore.lack;
        match k {
            Some(q) if q.want > 0.05 || (id as i64 + day) % 10 != 0 => {}
            _ => *k = Some(Lack { why, want, tried: 0 }),
        }
    }

    /// Somebody who is not armed by trade lies awake. Is there anything they would sleep better with, or without?
    fn think_of_arms(&mut self, id: Id) {
        let i = id as usize;
        let (clock, now, day) = (self.clock, self.clock.t, self.clock.day());
        let alarm = self.towns[self.people[i].town as usize].alarm;
        let p = &mut self.people[i];
        if !p.adult(&clock) {
            return;
        }
        // seen, and thought about, and in the end forgotten
        if p.lore.wish.is_some_and(|w| now - w.since > 18.0 * DAY) {
            p.lore.wish = None;
        }
        if let Some(k) = p.lore.lack {
            if k.want <= 0.05 && (id as i64 + day) % 15 == 0 {
                p.lore.lack = None;
            }
            return;
        }
        let worth_most = p.bag.iter().filter(|s| !p.on_loan(s)).filter_map(|s| s.piece).filter(|q| !of_use(p, q.class)).map(|q| rough_worth(&q)).fold(0.0, f32::max);
        if p.coins < 7.0 && worth_most > 10.0 {
            self.lacks(id, Why::Rid, 0.7, day);
            return;
        }
        if p.goes_armed() {
            let dry = p.bag.iter().filter_map(|s| s.piece.map(|q| (s, q))).any(|(s, q)| q.class.flies() && feed(q.class) != STAR_JAR && s.data == 0 && have(p, &q) == 0);
            if dry && p.coins > 6.0 {
                self.lacks(id, Why::Rounds, 0.3, day);
                return;
            }
            // (it was dear once, and now it is only heavy; or somebody else has a finer one)
            let tired = hash01(id as u64, &[day, 0x71D]);
            if tired < 0.12 && alarm < 0.3 {
                let q = p.bag.iter().filter(|s| !p.on_loan(s)).filter_map(|s| s.piece).find(|q| !q.class.is_tool() && !of_use(p, q.class) && rough_worth(q) > 6.0);
                if q.is_some_and(|q| p.fancy(&q.facts(), now) < 0.02) {
                    self.lacks(id, Why::Rid, 0.4, day);
                }
            } else if tired > 0.94 {
                self.take_a_fancy(id, day);
            }
            return;
        }
        // what has been done to them, and what they have heard at night
        let t = p.pheno().temper;
        let hurt = p.memory.iter().filter(|m| m.to == id && now - m.when < 16.0 * DAY).map(|m| match m.act { Deed::Shot | Deed::Seized | Deed::Robbed => 0.8, Deed::Menaced | Deed::Shocked => 0.6, Deed::Hit => 0.45, Deed::Stole | Deed::Trespass => 0.2, _ => 0.0 } * m.sure).sum::<f32>().min(1.2);
        let fear = 0.55 * hurt + 0.6 * (1.0 - p.need.safety) + 0.4 * alarm + 0.25 * p.mood.fear + 0.15 * (t.neuro - 0.5) + 0.2 * (t.aggro - 0.5) - 0.18 * p.has_tag("gentle") as u8 as f32 - if matches!(p.role, Role::Priest | Role::Monk) { 0.25 } else { 0.0 };
        if fear > 0.42 && p.coins > 9.0 {
            self.lacks(id, Why::Fright, fear.min(0.95), day);
        } else if hash01(id as u64, &[day, 0x5EE]) < 0.25 && p.coins > 18.0 {
            self.take_a_fancy(id, day);
        }
    }
    /// What they have seen lately, on the hip of somebody they know or in a window, and cannot get out of their head. (In
    /// sight it is `awe` that sees to that.)
    fn take_a_fancy(&mut self, id: Id, day: i64) {
        let i = id as usize;
        let (now, town) = (self.clock.t, self.people[i].town);
        if self.people[i].lore.wish.is_some() {
            return;
        }
        let k = hash(id as u64, &[day, 0xE1E]) as usize;
        let seen = if k % 2 == 0 {
            let p = &self.people[i];
            let who = p.ties.get(k / 2 % p.ties.len().max(1)).map_or(0, |t| t.who);
            let q = self.people.get(who as usize).filter(|q| who > PLAYER && q.alive() && q.town == town).and_then(|q| q.bag.iter().filter_map(|s| s.piece).find(|q| !q.class.is_tool()));
            q.map(|q| (q, who))
        } else {
            let n = self.land.towns[town as usize].lots.len();
            let shop = (0..n).map(|j| (town, ((j + k) % n) as u16)).find(|l| self.lots.get(l).is_some_and(|f| matches!(f.trade, ARMS | PAWN) && !f.staff.is_empty()));
            let v: Vec<Piece> = shop.map_or(vec![], |l| self.lots[&l].stock.iter().filter(|s| s.ticket().is_none()).filter_map(|s| s.piece).collect());
            (!v.is_empty()).then(|| (v[k / 7 % v.len()], 0))
        };
        let Some((q, whose)) = seen else { return };
        let v = self.people[i].fancy(&q.facts(), now);
        if v > 0.40 {
            self.people[i].lore.wish = Some(Wish { class: q.class, maker: Some(q.maker), want: v.min(0.9), since: now, piece: Some(q), whose });
        }
    }

    // ------------------------------------------------------------- what it is good for, out of sight

    /// What somebody is worth in a fight that nobody is there to see: their hands, and what is in them, as far as they
    /// know what to do with it and there is anything in it.
    pub fn strength(&self, id: Id) -> f32 {
        let p = self.p(id);
        let arm = p
            .bag
            .slots
            .iter()
            .flatten()
            .filter(|s| s.piece.is_some_and(|q| !q.class.flies() || s.data > 0 || have(p, &q) > 0))
            .filter_map(|s| Some((s.arm()?, s.facts()?)))
            .map(|(a, w)| p.trusts(&a, &w, 8.0, false) / 62.0 * (0.45 + p.skill(if a.flies { Skill::Aim } else { Skill::Fight })))
            .fold(0.0, f32::max);
        0.35 + 1.0 * p.skill(Skill::Fight) + arm.min(2.4) + if p.role.law() { 0.3 } else { 0.0 }
    }
    /// So much was let off.
    pub(super) fn spend_rounds(&mut self, id: Id, most: u16) {
        let p = &self.people[id as usize];
        let Some(q) = p.bag.iter().filter_map(|s| s.piece).find(|q| q.class.flies() && have(p, q) > 0) else { return };
        let per = worth(q.class, q.facts().load);
        let n = if per > 1 { self.rng.chance(most as f32 / per as f32) as u16 } else { self.rng.int(1, most.max(1) as i32) as u16 };
        let p = &mut self.people[id as usize];
        p.bag.take(feed(q.class), n);
        p.lore.learn(&q, 0.02);
        p.practise(Skill::Aim, 0.4);
    }

    /// It has come to blows, and one of them has something in their coat. Most leave it there. What is in the hand of
    /// whoever does not, and what it is called.
    pub(super) fn drawn_in_anger(&mut self, id: Id) -> Option<(Arm, Piece)> {
        let p = &mut self.people[id as usize];
        let t = p.pheno().temper;
        let k = arms::best_slot(p, 1.5, false)?;
        let s = p.bag.slots[k].as_ref()?;
        let (q, a) = (s.piece?, s.arm()?);
        if a.load > 0 && s.data == 0 && a.flies || p.know(&q.facts()) < 0.2 {
            return None;
        }
        // (a knife is quicker out than a rifle, and nobody is asked what they meant by it)
        let odds = 0.03 + 0.20 * (t.aggro - 0.4) + 0.12 * p.body.drunk + 0.10 * p.mood.anger - 0.15 * (t.self_control - 0.4) - if q.class.is_long() { 0.06 } else { 0.0 } - if p.role.law() { 0.08 } else { 0.0 };
        self.rng.chance(odds.clamp(0.0, 0.3)).then_some((a, q))
    }
    /// And lands where it lands. Says whether they are dead of it, and of what.
    pub(super) fn cut_down(&mut self, a: Id, b: Id, arm: &Arm, q: &Piece, part: Part) -> Option<&'static str> {
        let (m, skill) = (self.p(a).muscle, self.p(a).skill(if arm.flies { Skill::Aim } else { Skill::Fight }));
        let cover = super::fight::armour(self.p(b), part);
        let hit = Hit { part, how: arm.how, power: arm.damage * if arm.flies { 0.8 } else { 0.55 + 0.4 * m + 0.2 * skill }, cover, place: None, touch: !arm.flies };
        let now = self.clock.t;
        let blow = self.people[b as usize].suffer(&hit, &mut self.rng);
        self.people[b as usize].brand(arm.how, Some(q), part, a, blow.depth, now);
        if arm.flies {
            self.spend_rounds(a, 2);
        }
        if blow.killed && self.p(b).made() {
            return Some(super::spark::ended(arm.how));
        }
        blow.killed.then_some(match arm.how { How::Gun | How::Heavy | How::Shot => "a gunshot", How::Edge | How::Point => "a blade", How::Bow => "an arrow", How::Shock => "the current", How::Whip => "a whipping", _ => "a beating" })
    }

    // ------------------------------------------------------------- what the dead leave

    /// Put a weapon where the town keeps its own; or, if it keeps none, in the first shop that would have it, or in
    /// any house with a cupboard.
    fn to_armoury(&mut self, town: u16, s: Stack) {
        let n = self.land.towns[town as usize].lots.len() as u16;
        let first = |ok: &dyn Fn(u16) -> bool| (0..n).map(|li| (town, li)).find(|l| self.lots.get(l).is_some_and(|f| ok(f.trade) && f.stock.slots.iter().any(|s| s.is_none())));
        let l = first(&is_armoury).or_else(|| first(&|a| matches!(a, ARMS | PAWN | SMITHY))).or_else(|| first(&|_| true));
        if let Some(f) = l.and_then(|l| self.lots.get_mut(&l)) {
            let _ = f.stock.add(Stack { owner: 0, ..s });
        }
    }
    /// Into somebody's bag; into a cupboard at home, if that is full. Nothing is dropped on the way.
    fn hand_to(&mut self, id: Id, s: Stack) {
        let p = &mut self.people[id as usize];
        let (home, town) = (p.home, p.town);
        let Some(s) = p.bag.add(s) else { return };
        let s = match home.and_then(|h| self.lots.get_mut(&(h.town, h.lot))) { Some(f) => f.stock.add(s), None => Some(s) };
        if let Some(s) = s {
            self.to_armoury(town, s);
        }
    }
    /// Somebody has fallen among people who have a use for what they carried. The one who wants it most has the best of
    /// it; the rest goes to the town that is left standing.
    pub(super) fn spoils(&mut self, dead: Id, among: &[Id], town: u16) {
        let clock = self.clock;
        let mut left: Vec<Stack> = self.people[dead as usize].bag.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.piece.is_some())).filter_map(|s| s.take()).collect();
        left.sort_by(|a, b| b.value().total_cmp(&a.value()));
        self.people[dead as usize].lore.lent = None;
        let among: Vec<Id> = among.iter().copied().filter(|w| *w != dead && self.p(*w).alive() && self.p(*w).adult(&clock)).take(12).collect();
        for (n, s) in left.into_iter().enumerate() {
            let s = Stack { owner: 0, ..s };
            let who = if n > 0 { None } else { among.iter().map(|w| (arms::worth_taking(&mut self.people[*w as usize], &s, &clock, 0.5), *w)).filter(|w| w.0 > 0.2).max_by(|a, b| a.0.total_cmp(&b.0)) };
            match who {
                Some((_, w)) => self.hand_to(w, s),
                None => self.to_armoury(town, s),
            }
        }
    }

    /// Whoever has the run of a place for an hour helps themselves to what hangs on the walls there: one each, and no
    /// more than three of them think of it.
    pub(super) fn plunder(&mut self, who: &[Id], town: u16) {
        let clock = self.clock;
        let racks: Vec<Place> = (0..self.land.towns[town as usize].lots.len() as u16).map(|li| (town, li)).filter(|l| self.lots.get(l).is_some_and(|f| matches!(f.trade, ARMS | SMITHY) || is_armoury(f.trade))).collect();
        let who: Vec<Id> = who.iter().copied().filter(|w| self.p(*w).alive() && self.p(*w).adult(&clock)).take(3).collect();
        for w in who {
            let mut best: Option<(f32, Place, usize)> = None;
            for l in &racks {
                for (k, s) in self.lots[l].stock.slots.iter().enumerate() {
                    let Some(s) = s.as_ref().filter(|s| s.piece.is_some()) else { continue };
                    let v = arms::worth_taking(&mut self.people[w as usize], s, &clock, 0.6);
                    if v > 0.3 && best.is_none_or(|b| v > b.0) {
                        best = Some((v, *l, k));
                    }
                }
            }
            if let Some(s) = best.and_then(|(_, l, k)| self.lots.get_mut(&l)?.stock.slots[k].take()) {
                self.hand_to(w, s);
            }
        }
    }

    /// Whoever has died, and by whose hand. What was on them is seen to when the body is out of sight.
    pub(super) fn settle_estates(&mut self) {
        let you = self.people[PLAYER as usize].at;
        let far = |s: &Society, id: Id| { let at = s.people[id as usize].at; (at[0] - you[0]).hypot(at[2] - you[2]) > 330.0 };
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.unsettled).into_iter().partition(|(id, _)| far(self, *id));
        self.unsettled = later;
        for (id, by) in now {
            self.settle_estate(id, by);
        }
    }
    fn settle_estate(&mut self, id: Id, by: Id) {
        let clock = self.clock;
        let i = id as usize;
        let town = self.people[i].town;
        let (mut left, mut rounds): (Vec<Stack>, Vec<Stack>) = (vec![], vec![]);
        for s in &mut self.people[i].bag.slots {
            match s {
                Some(q) if q.piece.is_some() => left.extend(s.take()),
                Some(q) if matches!(q.def().kind, What::Ammo) => rounds.extend(s.take()),
                _ => {}
            }
        }
        left.extend(self.people[i].hand.take().filter(|s| s.piece.is_some()));
        if left.is_empty() && rounds.is_empty() {
            return;
        }
        // the town's own first
        if let Some(k) = left.iter().position(|s| self.people[i].on_loan(s)) {
            let s = left.swap_remove(k);
            self.to_armoury(town, s);
        }
        self.people[i].lore.lent = None;
        // whoever did it helps himself; if it was the watch, it is written down and locked away
        if by > PLAYER && self.p(by).alive() && self.p(by).adult(&clock) {
            if self.p(by).role.law() {
                for s in std::mem::take(&mut left) {
                    self.to_armoury(town, s);
                }
            } else {
                let v: Vec<f32> = left.iter().map(|s| arms::worth_taking(&mut self.people[by as usize], &Stack { owner: id, ..s.clone() }, &clock, 0.6)).collect();
                if let Some(k) = (0..v.len()).max_by(|a, b| v[*a].total_cmp(&v[*b])).filter(|k| v[*k] > 0.3) {
                    let s = left.swap_remove(k);
                    self.hand_to(by, Stack { owner: 0, ..s });
                }
            }
        }
        // then those who are left, if any of them would have it in the house
        let p = &self.people[i];
        let kin: Vec<Id> = std::iter::once(p.partner).chain(p.children.iter().copied()).chain(p.ties.iter().filter(|t| matches!(t.kin, Kin::Parent | Kin::Sibling)).map(|t| t.who)).filter(|k| *k > PLAYER && self.p(*k).alive() && self.p(*k).adult(&clock) && self.p(*k).role != Role::Stock).take(10).collect();
        let home = self.people[i].home.map(|h| (h.town, h.lot));
        for s in left {
            let s = Stack { owner: 0, ..s };
            // (it was his. That counts for something, however ugly it is)
            let who = kin.iter().map(|k| (arms::worth_taking(&mut self.people[*k as usize], &s, &clock, 0.3) + self.p(*k).tie(id).map_or(0.0, |t| t.like * 0.12), *k)).filter(|w| w.0 > 0.26).max_by(|a, b| a.0.total_cmp(&b.0)).map(|w| w.1);
            if let Some(k) = who {
                let it = s.piece.map_or(0, |q| feed(q.class));
                for r in rounds.extract_if(.., |r| r.id == it) {
                    let _ = self.people[k as usize].bag.add(r);
                }
                self.hand_to(k, s);
                continue;
            }
            let heir = kin.first().copied();
            self.let_go(town, home, heir, s);
        }
        // a handful of cartridges in a drawer
        if let Some(f) = home.and_then(|h| self.lots.get_mut(&h)) {
            for r in rounds {
                let _ = f.stock.add(r);
            }
        }
    }
    /// Nobody in the family would touch it. A kitchen knife stays in the kitchen; the rest goes where such things go.
    fn let_go(&mut self, town: u16, home: Option<Place>, heir: Option<Id>, s: Stack) {
        let tool = s.piece.is_none_or(|q| q.class.is_tool() || rough_worth(&q) < 6.0);
        if !tool {
            let n = s.value() * 0.42;
            let l = (0..self.land.towns[town as usize].lots.len() as u16).map(|li| (town, li)).filter(|l| self.lots.get(l).is_some_and(|f| matches!(f.trade, PAWN | ARMS) && !f.staff.is_empty() && f.coins > n && f.stock.slots.iter().filter(|s| s.is_none()).count() > 3)).min_by_key(|l| (self.lots[l].trade != PAWN, l.1));
            if let Some(l) = l {
                let mut s = s;
                s.trade();
                let f = self.lots.get_mut(&l).expect("just seen");
                f.coins -= n;
                f.paid += n;
                let _ = f.stock.add(s);
                match heir { Some(h) => self.people[h as usize].coins += n, None => self.towns[town as usize].treasury += n }
                return;
            }
        }
        match home.and_then(|h| self.lots.get_mut(&h)).filter(|f| f.stock.slots.iter().any(|s| s.is_none())) {
            Some(f) => { let _ = f.stock.add(s); }
            None => self.to_armoury(town, s),
        }
    }

    // ------------------------------------------------------------- on the road

    /// A trader opens his pack in another town: one thing out of it, if anybody will have it, and one thing into it
    /// that nobody has seen at home.
    pub(super) fn peddle(&mut self, id: Id, there: u16) {
        let i = id as usize;
        let shops: Vec<Place> = (0..self.land.towns[there as usize].lots.len() as u16).map(|li| (there, li)).filter(|l| self.lots.get(l).is_some_and(|f| matches!(f.trade, ARMS | PAWN | SMITHY | MARKET_HALL) && !f.staff.is_empty())).collect();
        if shops.is_empty() {
            return;
        }
        let own = arms::best_slot(&self.people[i], 8.0, false);
        let l = *self.rng.pick(&shops);
        let pack: Vec<usize> = self.people[i].bag.slots.iter().enumerate().filter(|(k, s)| Some(*k) != own && s.as_ref().is_some_and(|s| s.piece.is_some_and(|q| !q.class.is_tool() || q.class == Class::Knife))).map(|x| x.0).collect();
        if let Some(k) = (!pack.is_empty()).then(|| *self.rng.pick(&pack)) {
            let n = self.people[i].bag.slots[k].as_ref().map_or(0.0, |s| s.value() * self.dear(there, s).clamp(0.6, 2.5) * 0.72);
            if self.lots[&l].coins * 0.6 > n {
                self.over_the_counter(id, l, k, n);
            }
        }
        let l = *self.rng.pick(&shops);
        if pack.len() < 4 {
            let purse = self.people[i].coins * 0.4;
            let v: Vec<(usize, f32)> = self.lots[&l].stock.slots.iter().enumerate().filter_map(|(k, s)| s.as_ref().filter(|s| s.piece.is_some_and(|q| !q.class.is_tool() && !q.class.is_long()) && s.ticket().is_none()).map(|s| (k, s.value() * 0.95))).filter(|v| v.1 < purse).collect();
            if let Some((k, n)) = (!v.is_empty()).then(|| *self.rng.pick(&v)) {
                let f = self.lots.get_mut(&l).expect("picked from them");
                if let Some(s) = f.stock.slots[k].take() {
                    f.coins += n;
                    f.took += n;
                    self.people[i].coins -= n;
                    self.hand_to(id, s);
                }
            }
        }
    }
}

// ----------------------------------------------------------------------- where nobody has been back for them

/// Where one of the weapons that stories are told about lies, until somebody finds it. (There is one of each. Where it
/// is was settled when the world began.)
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tale {
    /// its place in `STORIES`, for good
    pub story: u16,
    pub at: Lies,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lies {
    /// in a place where nobody lives
    Lot(u16, u16),
    /// out in the country, at one of the sights: which one
    Sight(u32),
    /// in somebody's hands, or found, or not in this world at all
    Abroad,
}

/// So many of some kinds, somebody's work, and what the years have done to it.
fn left(v: &mut Vec<Stack>, m: Maker, kinds: Kinds, good: (u8, u8), worn: (f32, f32), d: &mut Dice) {
    let kinds: Vec<(Class, f32)> = (if kinds.is_empty() { m.makes() } else { kinds }).iter().copied().filter(|k| m.can_make(k.0)).collect();
    if kinds.is_empty() {
        return;
    }
    let c = kinds[d.weighted(&kinds.iter().map(|k| k.1).collect::<Vec<_>>())].0;
    let mut q = Piece::forge(m, c, d.int(good.0 as i32, good.1 as i32) as u8, d);
    q.worn = d.range(worn.0, worn.1) as u8;
    let mut s = Stack::armed(q);
    s.data = (s.data as f32 * d.f() * (1.0 - worn.0 / 140.0)).round() as u32;
    v.push(s);
}

/// What has been lying in a place for a few years, or a few hundred: what these people carried, and what whoever came
/// after them left behind.
fn old_iron(culture: u8, much: f32, d: &mut Dice) -> Vec<Stack> {
    let mut v = vec![];
    let whose = |d: &mut Dice| if d.chance(0.22) { *d.pick(&[Maker::Gutter, Maker::Gutter, Maker::Tarnish, Maker::Nobody]) } else { Maker::of_people(culture)[0].0 };
    if d.chance(0.75 * much) {
        let m = whose(d);
        left(&mut v, m, &[], (0, 2), (48.0, 92.0), d);
    }
    if d.chance(0.35 * much) {
        let m = whose(d);
        left(&mut v, m, &[], (0, 3), (40.0, 88.0), d);
    }
    // the damp has got into most of it
    for q in v.clone().iter().filter_map(|s| s.piece) {
        let (id, most) = (feed(q.class), enough(&q, true));
        if id != 0 && d.chance(0.7) {
            v.push(Stack::new(id, d.int(1, most.max(2) as i32) as u16));
        }
    }
    if v.is_empty() && d.chance(0.4) {
        let (id, n) = *d.pick(&[(ROUND, 14), (SHELL, 8), (ARROW, 11), (HEAVY_ROUND, 9), (POWDER_SHOT, 6), (GUN_FLINT, 3)]);
        v.push(Stack::new(id, d.int(2, n) as u16));
    }
    for (id, n, odds) in [(COIN, 14, 0.35), (GUN_OIL, 1, 0.2), (SCRAP, 4, 0.3), (CLOTH, 2, 0.2), (goods(crate::world::props::p::LETTER), 1, 0.15)] {
        if d.chance(odds) {
            v.push(Stack::new(id, d.int(1, n) as u16));
        }
    }
    v
}

impl Society {
    /// A place where nobody lives, and nobody has a key to.
    pub fn deserted(&self, town: u16) -> bool {
        self.land.history.places.get(town as usize).is_some_and(|s| s.ended.is_some() || matches!(s.kind, Size::Ruin | Size::Works | Size::Nest))
    }
    /// What there is in such a place before anybody has been through it: the same, whoever asks and whenever.
    pub fn left_behind(&self, l: Place) -> Vec<Stack> {
        let (s, t) = (&self.land.history.places[l.0 as usize], &self.land.towns[l.0 as usize]);
        let Some(lot) = t.lots.get(l.1 as usize).filter(|_| self.deserted(l.0)) else { return vec![] };
        let mut d = Dice::new(hash(self.seed, &[l.0 as i64, l.1 as i64, 0xF12D]));
        let mut v = vec![];
        if s.kind == Size::Works {
            let husk = Maker::Husbandry;
            match lot.order.arch {
                HUSK_PEN | HUSK_LINE => {
                    for _ in 0..d.int(2, 4) {
                        left(&mut v, husk, &[(Class::Prod, 1.0), (Class::Baton, 0.12), (Class::Whip, 0.1)], (1, 3), (5.0, 45.0), &mut d);
                    }
                    v.push(Stack::new(CELL, d.int(1, 4) as u16));
                }
                HUSK_RENDER | HUSK_VATS => {
                    left(&mut v, husk, &[(Class::Bill, 1.0), (Class::Knife, 1.0), (Class::Whip, 0.4), (Class::Prod, 0.4)], (1, 3), (10.0, 60.0), &mut d);
                    v.push(Stack::new(MARROW, d.int(1, 3) as u16));
                }
                HUSK_HEART => {
                    left(&mut v, husk, &[(Class::Emitter, 1.0)], (3, 4), (0.0, 12.0), &mut d);
                    left(&mut v, husk, &[(Class::Prod, 1.0), (Class::Arc, 0.7)], (2, 4), (0.0, 30.0), &mut d);
                    v.push(Stack::new(CELL, d.int(3, 8) as u16));
                    v.push(Stack::new(NERVE, d.int(1, 3) as u16));
                }
                // what the stock had on them when they were brought in
                HUSK_SCRAP | HUSK_ARCHIVE => {
                    for _ in 0..d.int(2, 5) {
                        let whose = Maker::of_people(d.below(11) as u8);
                        let m = whose[d.weighted(&whose.iter().map(|w| w.1).collect::<Vec<_>>())].0;
                        left(&mut v, m, &[], (0, 2), (30.0, 90.0), &mut d);
                    }
                    v.push(Stack::new(SCRAP, d.int(2, 9) as u16));
                    v.push(Stack::new(TAG, d.int(1, 6) as u16));
                }
                _ => {}
            }
        } else if fallen::elder(s) {
            if plan::bier(&lot.order) {
                let great = lot.stand.w >= 40;
                left(&mut v, Maker::Elder, &[], if great { (3, 4) } else { (2, 3) }, (10.0, 55.0), &mut d);
                if d.chance(if great { 0.5 } else { 0.2 }) {
                    v.push(Stack::new(if d.chance(0.5) { GOLD_INGOT } else { SILVER_INGOT }, d.int(1, 3) as u16));
                }
            }
        } else {
            let much = match arch::kin(lot.order.arch) { ARMS | BARRACKS | WATCH_HOUSE | GATEHOUSE => 1.3, SMITHY | WATCHTOWER | PAWN | TOWN_HALL => 0.9, a if ARCHES[a as usize].cat == Cat::Home => 0.45, _ => 0.3 };
            v = old_iron(s.culture, much, &mut d);
        }
        v.extend(self.told_of(Lies::Lot(l.0, l.1)));
        v
    }
    /// Whichever of the famous ones lie there.
    fn told_of(&self, at: Lies) -> Vec<Stack> {
        self.tales.iter().filter(|t| t.at == at).filter_map(|t| self.famous(t.story)).collect()
    }
    pub(super) fn famous(&self, k: u16) -> Option<Stack> {
        STORIES.get(k as usize)?;
        Some(Stack::armed(Piece::storied(k as usize, &mut Dice::new(hash(self.seed, &[k as i64, 0x7A1E])))))
    }
    /// Somebody has opened the lid. What is in there now is what is in there, and it will not be found twice.
    pub fn lift_the_lid(&mut self, l: Place) -> &mut Firm {
        if !self.lots.contains_key(&l) {
            let v = self.left_behind(l);
            for t in self.tales.iter_mut().filter(|t| t.at == Lies::Lot(l.0, l.1)) {
                t.at = Lies::Abroad;
            }
            let here = self.deserted(l.0);
            let f = self.lots.entry(l).or_default();
            if here {
                f.name = if self.land.history.places[l.0 as usize].kind == Size::Works { "What the Husbandry keeps" } else { "What was left behind" }.into();
                f.trade = arch::kin(self.land.towns[l.0 as usize].lots[l.1 as usize].order.arch);
            }
            f.stock = Bag::sized(18.max(v.len()));
            for s in v {
                let _ = f.stock.add(s);
            }
        }
        self.lots.entry(l).or_default()
    }
    /// What lies out in the country at one of the sights, in the `k`th thing that could be opened there.
    pub fn out_there(&self, w: usize, k: usize) -> Vec<Stack> {
        let Some(q) = self.land.map.wonders.get(w) else { return vec![] };
        let mut d = Dice::new(hash(q.seed, &[k as i64, 0xF12D]));
        let mut v = vec![];
        match q.kind {
            Sight::Crater => {
                // the big one has something in it for certain; the ones that came down round it, perhaps
                if k == 0 || d.chance(0.4) {
                    left(&mut v, Maker::Visitor, &[], if k == 0 { (2, 4) } else { (1, 3) }, (0.0, 30.0), &mut d);
                }
                if d.chance(0.6) {
                    v.push(Stack::new(STAR_JAR, d.int(1, 2) as u16));
                }
                v.push(Stack::new(STAR_GLASS, d.int(1, 3) as u16));
            }
            Sight::Carcass => {
                if d.chance(0.6) {
                    left(&mut v, Maker::Husbandry, &[(Class::Prod, 1.0), (Class::Arc, 0.2), (Class::Emitter, 0.12), (Class::Baton, 0.3)], (0, 2), (40.0, 90.0), &mut d);
                }
                // whoever came to see what could be had out of it did not all go home
                left(&mut v, *d.pick(&[Maker::Gutter, Maker::Tarnish, Maker::Nobody, Maker::Union]), &[], (0, 2), (50.0, 95.0), &mut d);
                v.push(Stack::new(CELL, d.int(1, 3) as u16));
                if d.chance(0.4) {
                    v.push(Stack::new(NERVE, 1));
                }
            }
            _ => return v,
        }
        if k == 0 {
            v.extend(self.told_of(Lies::Sight(w as u32)));
        }
        v
    }
    /// And in the back of one of the wrecks that rust in the fields.
    pub fn in_a_wreck(&self, c: (i32, i32, i32)) -> Vec<Stack> {
        let mut d = Dice::new(hash(self.seed, &[c.0 as i64, c.2 as i64, 0x33EC]));
        let mut v = vec![];
        if d.chance(0.7) {
            left(&mut v, *d.pick(&[Maker::Gutter, Maker::Tarnish, Maker::Union, Maker::Union, Maker::Nobody]), &[], (0, 2), (45.0, 95.0), &mut d);
            if let Some(q) = v[..].first().and_then(|s: &Stack| s.piece).filter(|q| feed(q.class) != 0) {
                v.push(Stack::new(feed(q.class), d.int(2, 12) as u16));
            }
        }
        for (id, n, odds) in [(SCRAP, 6, 0.8), (OIL, 1, 0.4), (GEAR, 2, 0.4), (FUEL, 1, 0.12), (BOARD, 1, 0.15), (RATION, 2, 0.3)] {
            if d.chance(odds) {
                v.push(Stack::new(id, d.int(1, n) as u16));
            }
        }
        v
    }

    /// What somebody had on them when the machines brought them in is thrown on a heap with the rest of it.
    pub(super) fn disarmed_by(&mut self, id: Id, works: u16) {
        self.people[id as usize].lore.lent = None;
        let v: Vec<Stack> = self.people[id as usize].bag.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.piece.is_some())).filter_map(|s| s.take()).collect();
        if v.is_empty() {
            return;
        }
        let lots = &self.land.towns[works as usize].lots;
        let li = lots.iter().position(|l| l.order.arch == HUSK_SCRAP).or_else(|| lots.iter().position(|l| matches!(l.order.arch, HUSK_ARCHIVE | HUSK_PEN))).unwrap_or(0);
        let f = self.lift_the_lid((works, li as u16));
        for s in v {
            // (there is always room on a heap)
            if let Some(s) = f.stock.add(Stack { owner: 0, ..s }) {
                f.stock.slots.push(Some(s));
            }
        }
    }

    // ------------------------------------------------------------- the famous ones

    /// Settle where each of the weapons with a story is, if that has not been settled yet: one of each, somewhere, or
    /// in some other world. The old ones lie where their makers are gone from; the rest are on somebody's hip, or in a
    /// window, or were on the hip of somebody who did not come home.
    pub(super) fn spread_tales(&mut self) {
        self.fill_the_racks();
        for k in 0..STORIES.len() as u16 {
            if self.tales.iter().any(|t| t.story == k) {
                continue;
            }
            let at = self.settle_tale(k);
            self.tales.push(Tale { story: k, at });
        }
    }
    /// Racks that nothing has been laid out for, because of what the house passes for, do not stay bare: not on the first
    /// morning, and not in a world that was put away before anybody thought of it. (With dice of their own.)
    fn fill_the_racks(&mut self) {
        let (land, first) = (self.land.clone(), self.tales.is_empty());
        for t in land.towns.iter() {
            let dead = self.deserted(t.place);
            for (li, lot) in t.lots.iter().enumerate() {
                let l = (t.place, li as u16);
                if dead {
                    if first && self.lots.contains_key(&l) {
                        self.as_it_was(l, &lot.order);
                    }
                    continue;
                }
                let Some(r) = besides(lot.order.arch) else { continue };
                let Some(f) = self.lots.get_mut(&l).filter(|f| f.had == 0) else { continue };
                for _ in 0..r.due(lot.order.tier) {
                    let s = next_in(self.seed, l, f, &r, t.culture, lot.order.tier);
                    let _ = f.stock.add(s);
                }
                load_up(f);
            }
        }
    }
    /// A house that is lived in, in a city that everybody has down as dead. Nobody has ever come in there with anything: what
    /// hangs in it was made by those who were here before, and on a bier lies what was laid on it.
    fn as_it_was(&mut self, l: Place, o: &plan::Order) {
        let mut v = if plan::bier(o) { self.left_behind(l) } else { vec![] };
        let Some(f) = self.lots.get_mut(&l) else { return };
        let n = stands(f);
        f.stock.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.piece.is_some() || matches!(s.def().kind, What::Ammo))).for_each(|s| *s = None);
        if let Some(r) = rack(f.trade).filter(|r| r.kinds.iter().any(|k| Maker::Elder.can_make(k.0))) {
            let r = Rack { used: 1.0, rough: 0.0, ..r };
            v.extend((0..n).map(|_| next_in(self.seed, l, f, &r, arms::BEFORE, o.tier)));
        }
        for s in v {
            let _ = f.stock.add(s);
        }
        load_up(f);
    }
    fn settle_tale(&mut self, k: u16) -> Lies {
        let s = &STORIES[k as usize];
        // (that one is the player's, from the first morning)
        if arms::shock_stick().story == k + 1 {
            return Lies::Abroad;
        }
        let mut d = Dice::new(hash(self.seed, &[k as i64, 0x7A1D]));
        let land = self.land.clone();
        let of = |v: Vec<Lies>, d: &mut Dice| if v.is_empty() { Lies::Abroad } else { *d.pick(&v) };
        let deserted = |ok: &dyn Fn(&crate::civ::history::Settlement, &crate::civ::town::Lot) -> bool| -> Vec<Lies> {
            land.history.places.iter().filter(|p| (p.kind == Size::Ruin || p.kind == Size::Works || p.ended.is_some()) && p.founded < crate::civ::history::NOW).flat_map(|p| land.towns[p.id as usize].lots.iter().enumerate().filter(|(_, l)| ok(p, l)).map(|(i, _)| Lies::Lot(p.id, i as u16)).collect::<Vec<_>>()).collect()
        };
        let lies = match s.maker {
            Maker::Elder => of(deserted(&|p, l| fallen::elder(p) && plan::bier(&l.order)), &mut d),
            Maker::Husbandry => of(deserted(&|p, l| p.kind == Size::Works && matches!(l.order.arch, HUSK_HEART | HUSK_LINE | HUSK_PEN)), &mut d),
            Maker::Visitor => of(land.map.wonders.iter().enumerate().filter(|w| w.1.kind == Sight::Crater).map(|w| Lies::Sight(w.0 as u32)).collect(), &mut d),
            _ => {
                let x = d.f();
                if x < 0.20 {
                    of(deserted(&|p, l| p.kind != Size::Works && !fallen::elder(p) && plan::strongbox(&l.order)), &mut d)
                } else if x < 0.25 {
                    of(land.map.wonders.iter().enumerate().filter(|w| w.1.kind == Sight::Carcass).map(|w| Lies::Sight(w.0 as u32)).collect(), &mut d)
                } else if x < 0.70 {
                    if x < 0.57 { self.on_somebody(k, &mut d) } else { self.in_a_window(k, &mut d) }
                    Lies::Abroad
                } else {
                    // people tell of it here as well, but nobody has it
                    Lies::Abroad
                }
            }
        };
        // a box that somebody has been through already does not fill up by itself
        match lies {
            Lies::Lot(t, l) if self.lots.contains_key(&(t, l)) => {
                if let (Some(s), Some(f)) = (self.famous(k), self.lots.get_mut(&(t, l))) {
                    let _ = f.stock.add(s);
                }
                Lies::Abroad
            }
            q => q,
        }
    }
    /// Somebody of its maker's people, in the sort of life that comes by such a thing.
    fn on_somebody(&mut self, k: u16, d: &mut Dice) {
        let (maker, class) = (STORIES[k as usize].maker, STORIES[k as usize].class);
        let clock = self.clock;
        let suits = |p: &Person| calling(p.role).iter().any(|c| c.0 == class && c.1 > 0.25) && matches!(p.role, Role::Captain | Role::Explorer | Role::Hunter | Role::Soldier | Role::Gladiator | Role::Raider | Role::Sailor | Role::Trader | Role::Banker | Role::Mayor | Role::Ruler | Role::Wanderer | Role::Judge);
        // (and not somebody who has never been out, and to whom nobody has ever come in)
        let v: Vec<Id> = self.people.iter().skip(2).filter(|p| p.alive() && p.adult(&clock) && !p.elder && maker.people().is_none_or(|c| c == p.culture) && suits(p) && !p.bag.iter().any(|s| s.piece.is_some_and(|q| q.story != 0))).map(|p| p.id).collect();
        let Some(s) = self.famous(k).filter(|_| !v.is_empty()) else { return };
        let p = &mut self.people[*d.pick(&v) as usize];
        // it hangs where the other one hung
        if let Some(q) = p.bag.slots.iter_mut().find(|s| s.as_ref().is_some_and(|s| s.piece.is_some_and(|q| !q.class.is_tool()))) {
            *q = None;
        }
        p.lore.lent = None;
        let q = s.piece.expect("they all have one");
        p.lore.learn(&q, 0.5);
        if feed(q.class) != 0 {
            p.bag.give(feed(q.class), enough(&q, true));
        }
        let _ = p.bag.add(s);
    }
    /// Or behind glass, with no price on it.
    fn in_a_window(&mut self, k: u16, d: &mut Dice) {
        let maker = STORIES[k as usize].maker;
        let mut v: Vec<Place> = self.lots.iter().filter(|(l, f)| matches!(f.trade, ARMS) && !f.staff.is_empty() && !self.deserted(l.0) && maker.people().is_none_or(|c| self.land.towns[l.0 as usize].culture == c)).map(|x| *x.0).collect();
        v.sort_unstable();
        let Some(s) = self.famous(k).filter(|_| !v.is_empty()) else { return };
        let f = self.lots.get_mut(d.pick(&v)).expect("one of them");
        let _ = f.stock.add(s);
        load_up(f);
    }

    /// An expedition has been all day in a dead town. Sometimes one of them comes out with something under his arm.
    /// It comes out of the same boxes that anybody else would have found it in.
    pub(super) fn dig_up(&mut self, who: Id, town: u16) -> Option<String> {
        let clock = self.clock;
        if !self.deserted(town) || !self.p(who).adult(&clock) {
            return None;
        }
        let n = self.land.towns[town as usize].lots.len();
        for _ in 0..3 {
            let l = (town, self.rng.below(n.max(1)) as u16);
            let f = self.lift_the_lid(l);
            let Some(k) = f.stock.find(|s| s.piece.is_some()) else { continue };
            let s = f.stock.slots[k].take()?;
            let q = s.piece?;
            let name = if q.story != 0 { s.name() } else { super::item::some(1, &s.name()) };
            let p = &mut self.people[who as usize];
            if let Some(s) = p.bag.add(s) {
                let _ = self.lots.get_mut(&l)?.stock.add(s);
                return None;
            }
            // whether it stays with them is another matter
            let now = clock.t;
            if p.fancy(&q.facts(), now) < 0.15 && p.lore.lack.is_none() {
                p.lore.lack = Some(Lack { why: Why::Rid, want: 0.6, tried: 0 });
            }
            return Some(name);
        }
        None
    }

    // ------------------------------------------------------------- worlds from before

    /// A world put away before weapons were anything in particular: everybody finds that the one they have had all
    /// along is one of a kind, by somebody of their own people. The same ones every time it is opened.
    pub fn name_the_arms(&mut self) {
        for p in self.people.iter_mut().skip(1) {
            let (dev, culture, good) = (p.genome.dev, p.culture, p.class());
            let lent = matches!(p.role, Role::Guard | Role::Soldier);
            let mut n = 0;
            for s in p.bag.slots.iter_mut().flatten().chain(p.hand.iter_mut()) {
                n += 1;
                if let Some(q) = christen(s, culture, good, hash(dev, &[n, 0x01D])) {
                    if lent && p.lore.lent.is_none() && !q.class.is_tool() {
                        p.lore.lent = Some((q.class, q.seed));
                    }
                }
            }
            recast(&mut p.bag);
        }
        let mut v: Vec<(&Place, &mut Firm)> = self.lots.iter_mut().collect();
        v.sort_unstable_by_key(|x| *x.0);
        for (l, f) in v {
            let Some(t) = self.land.towns.get(l.0 as usize) else { continue };
            let tier = t.lots.get(l.1 as usize).map_or(1, |q| q.order.tier);
            christen_all(&mut f.stock, t.culture, tier, hash(self.seed, &[l.0 as i64, l.1 as i64, 0x01D]));
            f.had += stands(f) as u32;
        }
        for q in &mut self.premises {
            let culture = self.land.map_at(q.lo.0, q.lo.2).map_or(0, |t| t.culture);
            christen_all(&mut q.firm.stock, culture, 1, hash(self.seed, &[q.id as i64, 0x5201D]));
        }
    }
}

/// One that was as plain as they come turns out to be this one.
pub(super) fn christen(s: &mut Stack, culture: u8, good: u8, n: u64) -> Option<Piece> {
    let c = class_of(s.id).filter(|_| s.piece.is_none())?;
    let mut d = Dice::new(n);
    // (what it had been through, it has been through)
    let worn = (s.q.clamp(1, 5) - 1) as f32 * 21.0 + d.range(0.0, 18.0);
    let q = Piece { worn: worn as u8, ..Piece::of_number(c, by_whom(culture, c, &mut d), arms::grade(good.min(4), 0.0, &mut d), n) };
    let full = q.facts().load as u32;
    let was = def(s.id);
    let (loaded, held) = (s.data, if let What::Weapon(a) = was.kind { a.load.max(1) as u32 } else { 1 });
    *s = Stack { data: (full * loaded).div_ceil(held).min(full), owner: s.owner, ..Stack::armed(q) };
    Some(q)
}
/// The same for everything in a box, whoever's it is.
pub fn christen_all(b: &mut Bag, culture: u8, good: u8, n: u64) {
    for (k, s) in b.slots.iter_mut().enumerate() {
        if let Some(s) = s {
            christen(s, culture, good, hash(n, &[k as i64]));
        }
    }
    recast(b);
}
/// There used to be one sort of cartridge. Whoever has something that takes the heavy sort finds some among theirs.
fn recast(b: &mut Bag) {
    let takes = |it: u16| b.iter().any(|s| s.piece.is_some_and(|q| feed(q.class) == it));
    let (heavy, light) = (takes(HEAVY_ROUND), takes(ROUND));
    let n = b.count(ROUND) as u16;
    if heavy && b.count(HEAVY_ROUND) == 0 && n > 1 {
        let k = if light { n / 2 } else { n - n / 6 };
        b.take(ROUND, k);
        b.give(HEAVY_ROUND, k);
    }
}

/// Somebody who has never held one of these might still know what a barrel is for: what the odds are that a stranger
/// in the player's own shop takes a weapon off the shelf at all.
pub(super) fn would_have(s: &mut Society, id: Id, q: &Stack, price: f32) -> bool {
    let clock = s.clock;
    if !s.p(id).adult(&clock) {
        return false;
    }
    let why = s.p(id).lore.lack.map_or(Why::Fancy, |k| k.why);
    let purse = s.p(id).coins * 0.6;
    let mine = arms::best_slot(s.p(id), 8.0, false).and_then(|k| s.p(id).bag.slots[k].as_ref()).map_or(6.0, |q| s.p(id).leans_on(q));
    s.tempts(id, q, price, purse, why, mine) > 0.33
}
impl Person {
    /// What one of their own is worth to them in a fight, worn as it is.
    fn leans_on(&self, s: &Stack) -> f32 {
        s.arm().zip(s.facts()).map_or(0.0, |(a, w)| self.trusts(&a, &w, 8.0, false) * (1.0 - w.piece.worn as f32 / 170.0).max(0.4))
    }
}
/// Is a thing of this kind one in particular, and not so many of its kind?
pub fn is_arm(id: u16) -> bool {
    class_of(id).is_some()
}
/// Benches at which weapons are made.
pub(super) fn makes_arms(bench: block::Id) -> bool {
    matches!(bench, ST_ANVIL | ST_WORKBENCH | ST_TERMINAL | ST_GRAFTER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::style::*;
    use crate::life::society::tests::world;
    use rustc_hash::{FxHashMap, FxHashSet};

    type Key = (Maker, Class, u8, u32);
    fn key(q: &Piece) -> Key {
        (q.maker, q.class, q.grade, q.seed)
    }
    /// Every weapon there is, wherever it is, and how many there are of it.
    fn census(s: &Society) -> FxHashMap<Key, u32> {
        let mut n = FxHashMap::default();
        let worn = s.people.iter().skip(1).flat_map(|p| p.bag.iter().chain(&p.hand));
        let kept = s.lots.values().map(|f| &f.stock).chain(s.premises.iter().map(|q| &q.firm.stock)).chain(s.fleet.all.values().map(|v| &v.cargo)).flat_map(|b| b.iter()).chain(&s.pack);
        for q in worn.chain(kept).filter_map(|s| s.piece) {
            *n.entry(key(&q)).or_insert(0) += 1;
        }
        n
    }
    /// Somebody grown, in the middle of life, who has nothing of the kind.
    fn somebody(s: &Society, ok: impl Fn(&Person) -> bool) -> Id {
        s.people.iter().skip(2).find(|p| p.alive() && !p.made() && (25.0..50.0).contains(&p.age(&s.clock)) && p.role != Role::Stock && !p.bag.iter().any(|s| s.piece.is_some()) && ok(p)).expect("somebody like that").id
    }
    fn a_shop(s: &Society, trade: u16) -> Place {
        let mut v: Vec<Place> = s.lots.iter().filter(|(_, f)| f.trade == trade && !f.staff.is_empty()).map(|x| *x.0).collect();
        v.sort_unstable();
        v[0]
    }
    fn put(s: &mut Society, l: Place, v: &[Piece]) {
        let f = s.lots.get_mut(&l).expect("a shop");
        f.stock.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.piece.is_some())).for_each(|s| *s = None);
        v.iter().for_each(|q| { let _ = f.stock.add(Stack::armed(*q)); });
    }

    /// (A world is not made in a moment: one of them has to do for whatever only looks, and another for all that changes
    /// something.)
    #[test]
    fn what_there_is() {
        let mut s = world(5);
        the_first_morning(&s);
        where_nobody_has_been_back(&mut s);
        an_old_world_finds_names_for_them(&mut s);
    }
    #[test]
    fn what_becomes_of_it() {
        let mut s = world(5);
        a_week_of_trade(&mut s);
        at_the_counter(&mut s);
        who_stands_at_the_gate(&mut s);
        what_the_dead_leave(&mut s);
    }
    #[test]
    fn what_comes_down_out_of_the_hills() {
        over_the_hill(&mut world(5));
    }

    /// Where there is a rack on the wall something hangs on it, whoever has built the house since, and whatever it passes
    /// for. (Whoever draws one with a rack in it says in `rack`, or in `besides`, what that is.)
    #[test]
    fn no_rack_is_bare() {
        use crate::civ::plan::{build, Order};
        use crate::world::props::p;
        let next = std::sync::atomic::AtomicUsize::new(0);
        let found = std::sync::Mutex::new((0, vec![]));
        std::thread::scope(|s| for _ in 0..3 {
            s.spawn(|| loop {
                let a = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(q) = ARCHES.get(a) else { break };
                let Some(culture) = (0..9u8).find(|c| arch::builds(*c, a as u16)) else { continue };
                let racks = [q.tier.0, q.tier.1].into_iter().map(|tier| build(&Order { arch: a as u16, culture, tier, seed: 91, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 }).c.props.iter().filter(|q| q.kind == p::WEAPON_RACK).count()).max().unwrap_or(0);
                if racks > 0 {
                    let mut v = found.lock().expect("nobody has fallen over");
                    v.0 += 1;
                    if !rack(a as u16).or_else(|| besides(a as u16)).is_some_and(|r| r.due(q.tier.1) > 0) {
                        v.1.push((q.name, racks));
                    }
                }
            });
        });
        let (n, bare) = found.into_inner().expect("nobody has fallen over");
        eprintln!("{n} kinds of house have racks in them");
        assert!(n > 15 && bare.is_empty(), "nothing hangs there: {bare:?}");
    }

    /// Whoever is armed by trade has something, by a maker their people buy from, and no two on the same gate have the
    /// same; most people have nothing, and no child has. Every shop that deals in such things has some, with what goes
    /// into them, and there is only one of each in the world.
    fn the_first_morning(s: &Society) {
        let clock = s.clock;
        let (mut by, mut armed, mut all, mut own, mut kinds) = (FxHashMap::<Role, (u32, u32)>::default(), 0, 0, (0, 0), FxHashMap::<Class, u32>::default());
        // (whoever was made to stand guard is given no weapon, and some of those have not a hand to hold it in)
        for p in s.people.iter().skip(2).filter(|p| p.alive() && !p.made()) {
            let v: Vec<Piece> = p.bag.iter().filter_map(|s| s.piece).collect();
            assert!(p.bag.iter().all(|s| s.piece.is_some() == class_of(s.id).is_some()), "{} has one that is nothing in particular", p.name());
            assert!(v.is_empty() || p.adult(&clock) && p.role != Role::Stock, "{}, {:?}", p.name(), p.role);
            let has = p.goes_armed() || p.role.armed() && !v.is_empty();
            let e = by.entry(p.role).or_insert((0, 0));
            (e.0, e.1) = (e.0 + 1, e.1 + has as u32);
            (all, armed) = (all + 1, armed + has as u32);
            for q in v.iter().filter(|q| !q.class.is_tool()) {
                *kinds.entry(q.class).or_insert(0) += 1;
                own = (own.0 + Maker::of_people(p.arms_of()).iter().any(|m| m.0 == q.maker) as u32, own.1 + 1);
                let it = feed(q.class);
                assert!(it == 0 || !p.role.armed() || p.bag.count(it) > 0 || p.bag.iter().any(|s| s.piece == Some(*q) && s.data > 0), "{} has a {} and nothing to put in it", p.name(), q.class.name());
            }
            // (out of the town's armoury, unless they had one of their own already)
            assert!(!matches!(p.role, Role::Guard | Role::Soldier) || if p.lore.lent.is_some() { p.bag.iter().any(|s| p.on_loan(s)) } else { v.iter().any(|q| !q.class.is_tool()) }, "{}'s belongs to the town: {:?}, {:?}, {:?}, {:?}", p.name(), p.role, p.lore.lent, p.bag.iter().filter_map(|s| s.piece).map(|q| (q.maker, q.class, q.seed)).collect::<Vec<_>>(), p.age(&clock));
        }
        let mut v: Vec<_> = by.iter().filter(|q| q.1 .1 > 0).collect();
        v.sort_by_key(|q| std::cmp::Reverse(q.1 .1));
        eprintln!("{armed} of {all} go armed: {v:?}\n{kinds:?}\n{} of {} by a maker of their own people", own.0, own.1);
        assert!((900..2600).contains(&armed), "{armed} of {all}");
        for r in [Role::Guard, Role::Captain, Role::Soldier, Role::Hunter, Role::Explorer] {
            let q = by.get(&r).copied().unwrap_or_default();
            assert!(q.1 * 100 >= q.0 * 97, "{r:?}: {q:?}");
        }
        for r in [Role::Priest, Role::Baker, Role::Clerk, Role::Teacher, Role::Keeper] {
            let q = by.get(&r).copied().unwrap_or_default();
            assert!(q.1 * 12 <= q.0, "{r:?}: {q:?}");
        }
        assert!(own.0 * 10 > own.1 * 8 && kinds.len() > 16);
        // no two guards of a town with the same one, and not all of them with the same sort
        let (mut twice, mut sorts, mut guards) = (0, 0, 0);
        for t in &s.towns {
            let v: Vec<Piece> = t.folk.iter().filter(|i| s.p(**i).role == Role::Guard).filter_map(|i| s.p(*i).bag.iter().find_map(|s| s.piece)).collect();
            let looks: FxHashSet<_> = v.iter().map(|q| (q.maker, q.class, q.part, q.finish)).collect();
            twice += v.len() - looks.len();
            if v.len() >= 5 {
                guards += v.len();
                sorts += v.iter().map(|q| (q.maker, q.class)).collect::<FxHashSet<_>>().len();
            }
        }
        eprintln!("{twice} guards have what another of the same town has; {sorts} sorts among {guards}");
        assert!(twice <= 3 && sorts * 2 > guards);
        // where people have been all along to whom nobody ever came, there is nothing but what was made there (and a kitchen's
        // knives), and on every bier in a house lies what was laid on it
        let theirs = |q: &Piece| q.maker == Maker::Elder;
        let (mut there, mut biers) = (0, 0);
        for p in s.people.iter().filter(|p| p.elder) {
            for q in p.bag.iter().filter_map(|s| s.piece) {
                assert!(theirs(&q) || q.class.is_tool(), "{} ({:?}, {:?}) in the bag of {}, {:?}, in {:?}", q.facts().name, q.maker, q.class, p.name(), p.role, s.land.history.places[p.town as usize]);
                there += theirs(&q) as u32;
            }
        }
        for (l, f) in s.lots.iter().filter(|x| s.deserted(x.0 .0)) {
            assert!(f.stock.iter().filter_map(|s| s.piece).all(|q| theirs(&q)), "{}", f.name);
            if plan::bier(&s.land.towns[l.0 as usize].lots[l.1 as usize].order) {
                assert!(stands(f) > 0, "nothing lies on it in the {}", f.name);
                biers += 1;
            }
        }
        let kept = s.land.history.places.iter().filter(|p| p.kept()).count();
        eprintln!("{kept} cities that were never empty: {there} weapons carried there, {biers} biers in houses that are lived in");
        assert!(kept == 0 || there > 5);
        // ---- the shops
        let mut shops = FxHashMap::<u16, (u32, u32, u32)>::default();
        for f in s.lots.values() {
            let n = stands(f);
            let e = shops.entry(f.trade).or_default();
            (e.0, e.1) = (e.0 + 1, e.1 + n as u32);
            assert!(f.stock.iter().all(|s| s.piece.is_some() == class_of(s.id).is_some()));
            assert!(n == 0 || f.stock.slots.iter().filter(|s| s.is_none()).count() >= 4, "{} is full to the ceiling", f.name);
            e.2 += f.stock.iter().filter(|s| s.ticket().is_some()).count() as u32;
            for (it, _) in rounds(f) {
                assert!(f.stock.count(it) > 0, "{} has no {}, and these: {:?}", f.name, def(it).name, f.stock.iter().map(|s| (s.name(), s.n)).collect::<Vec<_>>());
            }
        }
        let of = |a: u16| shops.get(&a).copied().unwrap_or_default();
        eprintln!("dealers {:?}, pawnbrokers {:?}, smiths {:?}, watch houses {:?}, barracks {:?}, general stores {:?}", of(ARMS), of(PAWN), of(SMITHY), of(WATCH_HOUSE), of(BARRACKS), of(GENERAL));
        assert!(of(ARMS).1 >= of(ARMS).0 * 6 && of(PAWN).1 >= of(PAWN).0 * 2 && of(SMITHY).1 >= of(SMITHY).0 * 2 && of(BARRACKS).1 >= of(BARRACKS).0 * 6);
        let n = census(s);
        assert!(n.values().all(|k| *k == 1), "one of each: {:?}", n.iter().find(|q| *q.1 > 1));
    }

    /// A week goes by. Whatever there was is still somewhere, and what has been sold is not in the window any more; new
    /// ones come in, a few at a time; and still no child has one.
    fn a_week_of_trade(s: &mut Society) {
        let before = census(s);
        let l = a_shop(s, ARMS);
        let gone: Vec<Piece> = s.lots.get_mut(&l).expect("a dealer's").stock.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.piece.is_some())).filter_map(|s| s.take()).filter_map(|s| s.piece).collect();
        s.lots.get_mut(&l).expect("a dealer's").coins += 400.0;
        let who: FxHashMap<Key, Id> = s.people.iter().skip(1).flat_map(|p| p.bag.iter().filter_map(|s| s.piece).map(|q| (key(&q), p.id)).collect::<Vec<_>>()).collect();
        let days = 7.0;
        s.advance(s.clock.t + days * DAY);
        let after = census(s);
        let (mut new, mut children) = (0, 0);
        for p in s.people.iter().skip(2).filter(|p| p.alive()) {
            for q in p.bag.iter().filter_map(|s| s.piece) {
                new += (who.get(&key(&q)) != Some(&p.id)) as u32;
                children += !p.adult(&s.clock) as u32;
            }
        }
        let lacks: Vec<Why> = s.people.iter().filter_map(|p| p.lore.lack.map(|k| k.why)).collect();
        let n = |w: Why| lacks.iter().filter(|x| **x == w).count();
        let armed = s.people.iter().skip(2).filter(|p| p.alive() && p.goes_armed()).count();
        let going = s.errands.iter().flatten().filter(|e| e.goal == Goal::Arm).count();
        let took: f32 = s.lots.values().filter(|f| f.trade == ARMS).map(|f| f.took - f.paid).sum();
        eprintln!("{} weapons, {} after {days} days, {} of them with the carters; {new} in other hands than at first, {armed} people armed; {going} on their way to see about one, {} have their eye on one; want one for their work {}, out of fright {}, short of rounds {}, have one too many {}; the dealers are {took:.0} coins to the good", before.len(), after.len(), s.pack.len(), s.people.iter().filter(|p| p.lore.wish.is_some()).count(), n(Why::Trade), n(Why::Fright), n(Why::Rounds), n(Why::Rid));
        let lost: Vec<&Key> = before.keys().filter(|k| !after.contains_key(k) && !gone.iter().any(|g| key(g) == **k)).collect();
        let had: Vec<_> = lost.iter().take(6).map(|k| (**k, who.get(*k).map(|i| { let p = s.p(*i); (p.name(), p.role, p.died.is_some(), p.town) }))).collect();
        assert!(lost.is_empty(), "{} of {} are nowhere: {had:?}", lost.len(), before.len());
        assert!(after.values().all(|k| *k == 1), "one of each, still: {:?}", after.iter().find(|q| *q.1 > 1));
        let there = stands(&s.lots[&l]);
        assert!(there >= 4 && gone.iter().all(|g| !after.contains_key(&key(g))), "{there} in the shop after {days} days");
        assert_eq!(children, 0);
        // (a dog of boiler plate that guards a gate goes on doing it with its teeth)
        let teeth: Vec<_> = s.people.iter().skip(2).filter(|p| p.alive() && !p.could_hold_one()).collect();
        assert!(!teeth.is_empty() && teeth.iter().all(|p| p.lore.lent.is_none()), "issued with what they cannot hold: {:?}", teeth.iter().filter(|p| p.lore.lent.is_some()).map(|p| p.name()).collect::<Vec<_>>());
        assert!(new > 25 && new < 900, "{new}");
        assert!((900..2800).contains(&armed));
        for f in s.lots.values() {
            assert!(f.stock.iter().all(|s| s.piece.is_some() == class_of(s.id).is_some()), "{} makes them by the dozen", f.name);
            assert!(stands(f) <= 18, "{} has {}", f.name, stands(f));
        }
    }

    /// Two people at the same counter are not after the same thing, and one of them is ten.
    fn at_the_counter(s: &mut Society) {
        let now = s.clock.t;
        let l = a_shop(s, ARMS);
        s.lots.get_mut(&l).expect("a dealer's").coins = 500.0;
        let of = |m, c, g, n| Piece::of_number(c, m, g, n);
        // ---- what fell with a star, to somebody from a farm
        let farm = somebody(s, |p| p.culture == HEARTH && p.role == Role::Farmer);
        let star: Vec<Piece> = (0..6).map(|n| of(Maker::Visitor, [Class::Ray, Class::Rail][n % 2], 1, 40 + n as u64)).collect();
        put(s, l, &star);
        s.people[farm as usize].coins = 2000.0;
        s.people[farm as usize].lore.lack = Some(Lack { why: Why::Fright, want: 0.9, tried: 0 });
        assert_eq!(s.deal_in_arms(farm, l), None, "what would she do with that?");
        assert!(s.p(farm).lore.lack.is_some_and(|k| k.tried == 1 && k.want < 0.9) && s.p(farm).coins == 2000.0);
        // ---- something she can use, and pays for, and has something to put in it
        let fowler = of(Maker::Hob, Class::Shotgun, 1, 7);
        put(s, l, &[star[0], fowler, star[1]]);
        s.people[farm as usize].lore.lack = Some(Lack { why: Why::Fright, want: 0.9, tried: 0 });
        let coins = |s: &Society| s.p(farm).coins + s.lots[&l].coins;
        let was = coins(s);
        let b = s.deal_in_arms(farm, l).expect("a shotgun, at least");
        assert_eq!(b.bought.as_ref().and_then(|s| s.piece).map(|q| key(&q)), Some(key(&fowler)));
        assert!(b.rounds.is_some_and(|r| r.id == SHELL) && s.p(farm).bag.count(SHELL) > 0 && s.p(farm).lore.lack.is_none());
        assert!((coins(s) - was).abs() < 0.5 && b.bill > 5.0 && stands(&s.lots[&l]) == 2);
        // ---- a banker who looks in every mirror, and a guard who has to stand at the gate with it
        let bank = somebody(s, |p| p.has_tag("vain") && p.culture != HEARTH);
        {
            let p = s.p_mut(bank);
            (p.role, p.coins) = (Role::Banker, 3000.0);
            p.lore.wish = Some(Wish { class: Class::Pistol, maker: None, want: 0.8, since: now, piece: None, whose: 0 });
        }
        let maker = Maker::of_people(s.p(bank).culture)[0].0;
        let window: Vec<Piece> = (0..9).map(|n| of(maker, maker.makes()[n % maker.makes().len()].0, (n % 5) as u8, 90 + n as u64)).collect();
        put(s, l, &window);
        let like: Vec<f32> = window.iter().map(|q| s.p_mut(bank).fancy(&q.facts(), now)).collect();
        let b = s.deal_in_arms(bank, l);
        if let Some(q) = b.and_then(|b| b.bought).and_then(|s| s.piece) {
            let k = window.iter().position(|w| key(w) == key(&q)).expect("out of the window");
            // (however much he likes the rifle, nobody takes one to the bank)
            let better = like.iter().zip(&window).filter(|(v, w)| **v > like[k] + 0.15 && !w.class.is_long()).count();
            eprintln!("he took {} ({:.2}) of {like:.2?}", q.facts().name, like[k]);
            assert!(better <= 1, "he would rather have had another: {like:.2?}, {}", like[k]);
        } else {
            assert!(like.iter().all(|v| *v < 0.35), "{like:.2?}");
        }
        let guard = somebody(s, |p| p.culture == METRO && p.role != Role::Farmer);
        {
            let p = s.p_mut(guard);
            (p.role, p.coins) = (Role::Guard, 900.0);
            // (who has stood at a gate before)
            p.lore.learn(&Piece::plain(Class::Carbine), 0.6);
            p.lore.lack = Some(Lack { why: Why::Trade, want: 0.8, tried: 0 });
        }
        let window = [of(Maker::Union, Class::Knife, 4, 3), of(Maker::Union, Class::Carbine, 2, 4), of(Maker::Union, Class::Stick, 1, 5)];
        put(s, l, &window);
        assert_eq!(s.deal_in_arms(guard, l).and_then(|b| b.bought).and_then(|s| s.piece).map(|q| q.class), Some(Class::Carbine));
        // ---- one that is worse than the new one goes over the counter
        let old = Piece { worn: 60, ..of(Maker::Union, Class::Carbine, 1, 6) };
        let out = s.p(guard).bag.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.piece.is_some())).expect("the carbine");
        s.p_mut(guard).lore.lent = None;
        s.p_mut(guard).bag.slots[out] = Some(Stack::armed(old));
        s.p_mut(guard).coins = 1500.0;
        s.p_mut(guard).lore.lack = Some(Lack { why: Why::Trade, want: 0.8, tried: 0 });
        put(s, l, &[of(Maker::Union, Class::Carbine, 2, 14)]);
        let b = s.deal_in_arms(guard, l).expect("something");
        assert!(b.bought.is_some() && b.sold.as_ref().and_then(|s| s.piece).map(|q| key(&q)) == Some(key(&old)), "{b:?}");
        assert!(s.lots[&l].stock.iter().any(|s| s.piece.is_some_and(|q| key(&q) == key(&old))));
        // ---- nobody serves a child
        let child = s.people.iter().skip(2).find(|p| p.alive() && (8.0..16.0).contains(&p.age(&s.clock)) && p.role != Role::Stock).expect("a child").id;
        put(s, l, &[of(Maker::Hob, Class::Knife, 1, 9)]);
        s.p_mut(child).coins = 500.0;
        s.p_mut(child).lore.lack = Some(Lack { why: Why::Fright, want: 1.0, tried: 0 });
        assert_eq!(s.deal_in_arms(child, l), None);
        assert!(stands(&s.lots[&l]) == 1 && s.p(child).coins == 500.0);
        // ---- what has a wrong ticket on it is left where it is by whoever does not know better
        let mut t = Stack::armed(star[0]);
        t.text = Some("hair curler, foreign".into());
        assert!(t.name().contains("hair") && t.value() < 50.0 && Stack::armed(star[0]).value() > 100.0);
        s.people[farm as usize].lore.wish = Some(Wish { class: Class::Ray, maker: Some(Maker::Visitor), want: 1.0, since: now, piece: Some(star[0]), whose: 0 });
        assert!(s.tempts(farm, &t, 20.0, 2000.0, Why::Fancy, 6.0) < 0.0);
    }

    /// Whoever begins to stand at the gate is given one out of the armoury, and gives it back. What was theirs before
    /// stays theirs.
    fn who_stands_at_the_gate(s: &mut Society) {
        let l = a_shop(s, WATCH_HOUSE);
        // (everybody else who is due something has it by then)
        s.see_to_arms(l.0 as usize);
        let id = somebody(s, |p| p.town == l.0 && !p.role.armed());
        // (a town may have more than one place where it keeps them)
        let left = |s: &Society| s.armouries(l.0 as usize).iter().map(|a| stands(&s.lots[a])).sum::<usize>();
        let n = left(s);
        assert!(n > 0);
        s.p_mut(id).role = Role::Guard;
        s.see_to_arms(l.0 as usize);
        let p = s.p(id);
        let got = p.bag.iter().find(|s| p.on_loan(s)).and_then(|s| s.piece).expect("something to stand there with");
        assert_eq!(left(s), n - 1);
        let it = feed(got.class);
        assert!(it == 0 || p.bag.count(it) > 0 || s.armouries(l.0 as usize).iter().all(|a| s.lots[a].stock.count(it) == 0), "and something to put in it");
        let own = Piece::of_number(Class::Knife, Maker::Hob, 2, 77);
        let _ = s.p_mut(id).bag.add(Stack::armed(own));
        s.p_mut(id).role = Role::None;
        s.see_to_arms(l.0 as usize);
        let p = s.p(id);
        assert!(p.lore.lent.is_none() && p.bag.iter().filter_map(|s| s.piece).map(|q| key(&q)).eq([key(&own)]));
        assert!(s.armouries(l.0 as usize).iter().any(|a| s.lots[a].stock.iter().any(|s| s.piece.is_some_and(|q| key(&q) == key(&got)))), "back where it came from");
        // and nobody takes the town's weapons with them when they move away
        s.p_mut(id).role = Role::Guard;
        s.see_to_arms(l.0 as usize);
        assert!(s.p(id).lore.lent.is_some());
        let to = s.land.history.places.iter().find(|q| q.id != l.0 && q.ended.is_none() && !s.towns[q.id as usize].folk.is_empty()).expect("another town").id;
        s.remove_to(&[id], to, "for a change");
        assert!(s.p(id).lore.lent.is_none() && s.p(id).bag.iter().filter(|s| s.piece.is_some()).count() == 1);
    }

    /// What somebody had on them goes to whoever killed them, or to whoever is left and would have it, or into the
    /// pawnbroker's window; and what was only lent goes home.
    fn what_the_dead_leave(s: &mut Society) {
        s.people[PLAYER as usize].at = [-9000.0, 0.0, -9000.0];
        let fine = |n| Piece::of_number(Class::Rifle, Maker::Union, 3, n);
        let has = |s: &Society, id: Id, q: &Piece| s.p(id).bag.iter().any(|s| s.piece.is_some_and(|x| key(&x) == key(q)));
        let clock = s.clock;
        // ---- a father, and a daughter who hunts
        let (dad, girl) = s.people.iter().skip(2).filter(|p| p.alive() && p.role != Role::Stock && !p.bag.iter().any(|s| s.piece.is_some())).find_map(|p| p.children.iter().find(|c| s.p(**c).alive() && s.p(**c).adult(&clock)).map(|c| (p.id, *c))).expect("a grown child");
        s.p_mut(girl).role = Role::Hunter;
        s.p_mut(girl).bag.slots.iter_mut().filter(|s| s.as_ref().is_some_and(|s| s.piece.is_some())).for_each(|s| *s = None);
        for c in [s.p(dad).partner].into_iter().chain(s.p(dad).children.clone()).filter(|c| *c != girl && *c > PLAYER).collect::<Vec<_>>() {
            s.p_mut(c).died = Some(0.0);
        }
        let _ = s.p_mut(dad).bag.add(Stack::armed(fine(1)));
        s.p_mut(dad).bag.give(feed(Class::Rifle), 11);
        s.die(dad, "old age", 0);
        assert!(has(s, girl, &fine(1)) && s.p(girl).bag.count(feed(Class::Rifle)) == 11 && !has(s, dad, &fine(1)));
        // ---- a guard, whose rifle was not his; and the man who shot him, who has nothing
        let l = a_shop(s, WATCH_HOUSE);
        let (guard, thug) = (somebody(s, |p| p.town == l.0), 0);
        let thug = somebody(s, |p| p.id != guard && p.id != thug && !p.has_tag("honest"));
        s.p_mut(guard).role = Role::Guard;
        let _ = s.p_mut(guard).bag.add(Stack::armed(fine(2)));
        let _ = s.p_mut(guard).bag.add(Stack::armed(fine(3)));
        s.p_mut(guard).lore.lent = Some((Class::Rifle, fine(2).seed));
        s.p_mut(thug).role = Role::Raider;
        s.die(guard, "a gunshot", thug);
        assert!(has(s, thug, &fine(3)), "he took what he could use");
        assert!(s.armouries(l.0 as usize).iter().any(|a| s.lots[a].stock.iter().any(|s| s.piece.is_some_and(|x| key(&x) == key(&fine(2))))));
        // ---- nobody lifts a hand to what is on a body the player is standing beside
        let near = somebody(s, |p| p.id != guard && p.id != thug);
        s.people[PLAYER as usize].at = s.p(near).at;
        let _ = s.p_mut(near).bag.add(Stack::armed(fine(4)));
        s.die(near, "a fall", 0);
        assert!(has(s, near, &fine(4)) && s.unsettled.iter().any(|u| u.0 == near));
        s.people[PLAYER as usize].at = [-9000.0, 0.0, -9000.0];
        s.settle_estates();
        assert!(!has(s, near, &fine(4)) && s.unsettled.is_empty() && census(s).get(&key(&fine(4))) == Some(&1));
        // ---- and hands count for something, but not as much as what is in them
        let a = somebody(s, |p| p.culture == METRO);
        let b = somebody(s, |p| p.id != a && p.culture == METRO && p.muscle > 0.5);
        let bare = s.strength(a);
        let _ = s.p_mut(a).bag.add(Stack::armed(fine(5)));
        assert!(s.strength(a) > bare + 0.4 && s.strength(a) > s.strength(b), "{bare} {} {}", s.strength(a), s.strength(b));
        let k = s.p(a).bag.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.piece.is_some())).expect("just put there");
        s.p_mut(a).bag.slots[k].as_mut().expect("there").data = 0;
        assert!((s.strength(a) - bare).abs() < 0.01, "an empty rifle and nothing to put in it");
    }

    /// People round a fire, with nothing in their pockets and gutter work under their coats: one night they come down.
    /// It goes the way it goes, and whatever they carry off is somewhere afterwards.
    fn over_the_hill(s: &mut Society) {
        use crate::life::trek::Aim;
        let clock = s.clock;
        let band = |s: &Society, t: usize| s.towns[t].folk.iter().copied().filter(|i| s.p(*i).role == Role::Raider && s.p(*i).adult(&clock) && s.p(*i).alive()).collect::<Vec<Id>>();
        let camps: Vec<usize> = (0..s.towns.len()).filter(|t| band(s, *t).len() > 1).collect();
        let all: Vec<Piece> = camps.iter().flat_map(|t| band(s, *t)).flat_map(|i| s.p(i).bag.iter().filter_map(|s| s.piece).collect::<Vec<_>>()).collect();
        let rough = all.iter().filter(|q| Maker::of_people(10).iter().any(|m| m.0 == q.maker)).count();
        eprintln!("{} camps of people one would not care to meet, {rough} of their {} weapons by nobody who would put a name to them", camps.len(), all.len());
        assert!(!camps.is_empty() && rough * 2 > all.len());
        let before = census(s);
        for t in &camps {
            for i in band(s, *t) {
                s.p_mut(i).coins = 0.0;
            }
        }
        // (it is a day's walk to the one place and three to another, and not everybody who camps on the way is there in
        // the morning)
        let mut news: Vec<String> = vec![];
        let mut out = 0;
        for _ in 0..10 {
            for t in &camps {
                for _ in 0..200 {
                    s.prowl(*t);
                }
            }
            out = out.max(s.treks.iter().filter(|k| matches!(k.aim, Aim::Raid(_))).count());
            s.advance(s.clock.t + 0.5 * DAY);
            news = s.notable.iter().map(|n| n.text.clone()).filter(|t| t.starts_with("people from") && (t.contains("in the night") || t.contains("in broad daylight"))).collect();
            if !news.is_empty() {
                break;
            }
        }
        assert!(out > 0, "somewhere to go");
        eprintln!("{news:?}");
        assert!(!news.is_empty(), "they never got there");
        let after = census(s);
        assert!(before.keys().all(|k| after.contains_key(k)) && after.values().all(|n| *n == 1));
    }

    /// Where nobody lives there is something to be found, the same whoever comes first; and once it has been found it is
    /// gone. There is one of each of the famous ones, or none.
    fn where_nobody_has_been_back(s: &mut Society) {
        let mut n = FxHashMap::<&str, (u32, u32, u32)>::default();
        let mut first: Option<Place> = None;
        for t in s.land.history.places.iter().cloned().collect::<Vec<_>>() {
            for li in 0..s.land.towns[t.id as usize].lots.len() as u16 {
                let l = (t.id, li);
                if !s.deserted(t.id) {
                    assert!(s.left_behind(l).is_empty(), "somebody lives there");
                    continue;
                }
                let v = s.left_behind(l);
                assert_eq!(v, s.left_behind(l));
                let q: Vec<Piece> = v.iter().filter_map(|s| s.piece).collect();
                let e = n.entry(if t.kind == Size::Works { "works" } else if fallen::elder(&t) { "lost cities" } else { "villages" }).or_default();
                (e.0, e.1) = (e.0 + 1, e.1 + q.len() as u32);
                let o = &s.land.towns[t.id as usize].lots[li as usize].order;
                e.2 += (plan::bier(o) || plan::strongbox(o)) as u32;
                if fallen::elder(&t) {
                    assert!(q.iter().all(|q| q.maker == Maker::Elder) && !(plan::bier(o) && q.is_empty()), "{:?}", v);
                    // (where somebody lives the cupboards have something in them already)
                    first = first.or((!q.is_empty() && !s.lots.contains_key(&l)).then_some(l));
                }
                assert!(q.iter().all(|q| q.grade < 5 || q.story != 0));
            }
        }
        let lost = s.land.history.places.iter().filter(|q| fallen::elder(q)).count();
        eprintln!("{lost} lost cities; lots, weapons, and lots with something made for them: {n:?}");
        assert!(n["works"].1 > 20 && first.is_some() && (lost == 0 || n["lost cities"].2 >= lost as u32));
        if let Some(l) = first {
            let v = s.left_behind(l);
            let f = s.lift_the_lid(l);
            // (two handfuls of the same thing lie there as one)
            let sum = |v: Vec<Stack>| { let mut n: std::collections::BTreeMap<u16, u32> = Default::default(); let mut q: Vec<Piece> = vec![]; for s in v { *n.entry(s.id).or_default() += s.n as u32; q.extend(s.piece); } (n, q) };
            assert!(sum(f.stock.iter().cloned().collect()) == sum(v.clone()) && f.owner == 0, "{:?} and {v:?}", f.stock);
            f.stock.slots.iter_mut().for_each(|s| *s = None);
            assert!(s.lift_the_lid(l).stock.iter().next().is_none(), "it does not grow back");
        }
        // ---- out in the country
        let (mut craters, mut alien) = (0, 0);
        for (i, w) in s.land.map.wonders.clone().iter().enumerate() {
            let h = w.holders(s.land.map.seed as u32);
            assert_eq!(h.is_empty(), !matches!(w.kind, Sight::Crater | Sight::Carcass));
            for k in 0..h.len() {
                let v = s.out_there(i, k);
                assert!(!v.is_empty() && v == s.out_there(i, k));
                let q: Vec<Piece> = v.iter().filter_map(|s| s.piece).collect();
                if w.kind == Sight::Crater {
                    alien += q.iter().filter(|q| q.maker == Maker::Visitor).count();
                    assert!(k > 0 || !q.is_empty(), "there is something in the nest");
                }
            }
            craters += (w.kind == Sight::Crater) as u32;
        }
        eprintln!("{craters} fallen stars with {alien} things in them");
        assert!(craters > 0 && alien >= craters as usize);
        // ---- the famous ones
        assert_eq!(s.tales.len(), STORIES.len());
        let known = |s: &Society| {
            let mut n = vec![0; STORIES.len()];
            let had = s.people.iter().skip(1).flat_map(|p| p.bag.iter()).chain(s.lots.values().flat_map(|f| f.stock.iter())).filter_map(|s| s.piece);
            had.filter(|q| q.story != 0).for_each(|q| n[q.story as usize - 1] += 1);
            n
        };
        let was = known(s);
        eprintln!("{:?}, and on somebody or in a shop {was:?}", s.tales);
        assert!(was.iter().all(|k| *k <= 1));
        // (two of them may lie in one box: then whoever opens it has found both)
        let lie: Vec<(u16, Place)> = s.tales.iter().filter_map(|t| match t.at { Lies::Lot(a, b) => Some((t.story, (a, b))), _ => None }).collect();
        assert!(s.tales.iter().all(|t| t.at == Lies::Abroad || was[t.story as usize] == 0));
        for (k, l) in &lie {
            assert!(s.left_behind(*l).iter().any(|s| s.piece.is_some_and(|q| q.story == k + 1)));
        }
        for (k, l) in &lie {
            s.lift_the_lid(*l);
            assert_eq!(known(s)[*k as usize], 1);
        }
        let tales = s.tales.clone();
        s.spread_tales();
        assert_eq!(tales, s.tales, "settled once and for all");
        assert!(known(s).iter().all(|k| *k <= 1));
    }

    /// A world from before weapons were anything in particular: everybody still has theirs, by somebody of their own
    /// people, and it is the same one every time.
    fn an_old_world_finds_names_for_them(s: &mut Society) {
        let plain = |s: &mut Society| {
            for b in s.people.iter_mut().skip(1).map(|p| { p.lore = Default::default(); &mut p.bag }).chain(s.lots.values_mut().map(|f| &mut f.stock)) {
                for q in b.slots.iter_mut().flatten().filter(|s| s.piece.is_some()) {
                    *q = Stack { q: 1 + (q.data % 3) as u8, ..Stack::new(if q.id < COLLAR { q.id } else { SPEAR }, 1) };
                }
                let n = b.count(HEAVY_ROUND) as u16;
                b.take(HEAVY_ROUND, n);
                b.give(ROUND, n);
            }
        };
        plain(s);
        let had: Vec<(Id, usize)> = s.people.iter().skip(1).map(|p| (p.id, p.bag.iter().filter(|s| class_of(s.id).is_some()).count())).collect();
        assert!(had.iter().map(|h| h.1).sum::<usize>() > 900 && census(s).is_empty());
        s.name_the_arms();
        let one = census(s);
        for (id, n) in had {
            let p = s.p(id);
            let v: Vec<Piece> = p.bag.iter().filter_map(|s| s.piece).collect();
            assert_eq!(v.len(), n, "{}", p.name());
            for q in &v {
                assert!(p.bag.iter().filter(|s| s.piece == Some(*q)).all(|s| s.id == id_of(q.class)));
                let f = q.facts();
                assert!(f.value > 0.0 && !f.name.is_empty());
                assert!(feed(q.class) != HEAVY_ROUND || p.bag.count(ROUND) < 6 || p.bag.count(HEAVY_ROUND) > 0, "{} has the wrong cartridges", p.name());
            }
            assert!(p.role != Role::Guard || v.iter().all(|q| q.class.is_tool()) || p.lore.lent.is_some());
        }
        let own = s.people.iter().skip(2).filter(|p| p.role == Role::Guard).flat_map(|p| p.bag.iter().filter_map(|s| s.piece).map(|q| Maker::of_people(p.culture).iter().any(|m| m.0 == q.maker)).collect::<Vec<_>>());
        let (n, mine) = own.fold((0, 0), |a, b| (a.0 + 1, a.1 + b as u32));
        assert!(mine * 10 > n * 6, "{mine} of {n}");
        s.name_the_arms();
        assert_eq!(one, census(s), "and once is enough");
        plain(s);
        s.name_the_arms();
        assert_eq!(one.len(), census(s).len());
        // life goes on, and the shops go on filling up
        let l = a_shop(s, ARMS);
        let n = stands(&s.lots[&l]);
        s.advance(s.clock.t + 3.0 * DAY);
        assert!(stands(&s.lots[&l]) >= n.min(4));
    }
}
