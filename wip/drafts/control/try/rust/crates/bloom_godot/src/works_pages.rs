//! What the pages about a scrap works ask of the world (`godot/scripts/ui/works_*.gd`): the desk of a station, the two counters upstairs, the wall of drums, and the drawing of the house.
//!
//! Nothing is decided here (`life/mill/{own_hands, bargain, wall}.rs`). Whatever comes back as words is a whole sentence saying why not; and there is no key on any of those pages that is
//! told nothing. Lots are `Vector2i(town, lot)`; a station is named as the plan has it (`bloom_mill::plan`), a thing in the Store by its [`key`].

use crate::conv;
use crate::droids::{head_dict, house, lot_of, paid, part_dict, said};
use crate::play::stack_dict;
use crate::world::BloomWorld;
use bloom_core::body::build::PersonLook;
use bloom_core::civ::own::mill::layout;
use bloom_core::droid::code::Cast;
use bloom_core::droid::form::Figure;
use bloom_core::droid::{Droid, Lump};
use bloom_core::life::mill::bargain::{Brought, Have, Shown, Way};
use bloom_core::life::mill::belongings;
use bloom_core::life::mill::desk::{Found, Still, Ticks, Why, BOARD};
use bloom_core::life::mill::own_hands::{Caller, Counter, Desk, JAM};
use bloom_core::life::mill::pickup::{self, where_that_is};
use bloom_core::life::mill::shop::{as_goods, Goods, BOARDS};
use bloom_core::life::mill::wall::{By, Card, GROUNDS};
use bloom_core::life::mill::wishes::{self, as_it_stands, Come, Wished, TICKS};
use bloom_core::life::mill::{Dial, It, Step};
use bloom_core::life::item::{self, Stack};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::life::stage::Stage;
use bloom_core::life::wrought::wares::{self, Goes};
use bloom_core::life::wrought;
use bloom_core::time::DAY;
use bloom_mill::flow::circuit;
use bloom_mill::plan;
use bloom_mill::station;
use bloom_mill::works::CLIPS;
use godot::prelude::*;

type Place = (u16, u16);

const NOWHERE: &str = "There is no world to do that in.";

/// One of them as a page shows them: their face or the thing itself (`lump`), and what hangs on them.
pub(crate) fn caller(st: &Stage, c: &Caller) -> VarDictionary {
    let mut d = match st.soc.people.get(c.who as usize).filter(|_| c.who != 0).and_then(|q| q.droid.as_deref()) {
        Some(b) => { let mut d = head_dict(b); d.set("tall", b.tall()); d }
        None => c.lump.map_or_else(VarDictionary::new, part_dict),
    };
    let (_, there) = if c.who != 0 { st.says_at_the_desk(c.who) } else { (String::new(), false) };
    d.extend_dictionary(&vdict! {
        "id" => c.who as i64, "name" => c.name.as_str(), "lot" => c.no as i64, "letter" => c.letter.letter().to_string().as_str(), "means" => c.letter.means(), "clips" => c.clips as i64, "kg" => c.kg,
        "state" => c.state.as_str(), "on" => c.on, "far" => c.far, "in_sight" => there, "what" => format!("{:?}", c.what).to_lowercase().as_str(),
    }, true);
    if !d.contains_key("tall") { d.set("tall", 0.3); }
    d
}
pub(crate) fn desk(st: &Stage, q: &Desk) -> VarDictionary {
    let levers: VarArray = q.notches.iter().map(|n| vdict! { "id" => n.id, "name" => n.name, "about" => n.about, "why" => n.why.as_deref().unwrap_or(""), "never" => n.never }.to_variant()).collect();
    let all = |v: &[Caller]| -> VarArray { v.iter().map(|c| caller(st, c).to_variant()).collect() };
    let first = q.within.iter().chain(&q.waits).find(|c| c.who != 0).map_or(0, |c| c.who);
    let ways: VarArray = JAM.iter().map(|w| vdict! { "id" => w.0, "name" => w.1, "about" => w.2, "why" => "" }.to_variant()).collect();
    let mut d = vdict! {
        "name" => q.name, "floor_name" => q.floor, "bay" => q.bay as i64, "house" => plan::look(q.house) as i64, "eye" => conv::v3(q.eye), "stand" => conv::v3(q.stand), "hands" => &vdict! { "id" => q.hand as i64, "words" => q.hands.as_str() },
        "state" => q.stands.id(), "struck" => q.struck, "words" => q.words.as_str(), "option" => q.option.unwrap_or(""), "t" => q.t, "long" => q.long, "done" => q.done[0] as i64, "deeds" => q.done[1] as i64,
        "levers" => &levers, "in_it" => &all(&q.within), "waits" => &all(&q.waits), "say" => st.says_at_the_desk(first).0.as_str(), "coins" => st.soc.p(PLAYER).coins, "clips" => &clips(),
    };
    d.set("jam", &vdict! { "words" => q.words.as_str(), "secs" => 2.6, "ways" => &ways });
    if let Some(s) = &q.slip {
        let lines: PackedStringArray = s.lines.iter().map(GString::from).collect::<Vec<_>>().into();
        d.set("slip", &vdict! { "turn" => (s.turn >> 1) as i64, "taken" => s.taken, "lines" => &lines });
    }
    d
}
/// Which station is which square on a docket, in the order in which they are punched.
fn clips() -> PackedStringArray {
    CLIPS.iter().map(|c| GString::from(station::by_id(c).map_or(*c, |m| m.name))).collect::<Vec<_>>().into()
}
/// Something with a number on it, as it lies in a square: under the name that its picture is asked for by (`look`), with what stands on its page.
fn good_dict(st: &Stage, no: u32) -> VarDictionary {
    let mut d = VarDictionary::new();
    if let Some(s) = st.soc.goods_of(no, 0).first() { crate::goods::tell(&st.soc, s, &mut d); d.set("thing", &stack_dict(s)); } else if let Some(w) = st.soc.page(no) { d.extend_dictionary(&vdict! { "good" => w.ware().id, "no" => no as i64, "grade" => w.grade as i64, "awake" => w.who != 0 }, true); }
    d
}
/// The limb, or whatever hangs together, that lies in that place of one's bag.
fn part_of(st: &Stage, what: Brought) -> Option<Lump> {
    let Brought::Slot(i) = what else { return None };
    st.soc.p(PLAYER).bag.slots.get(i)?.as_ref()?.lump.as_deref().copied()
}
/// What stands on the green sheet, as the page has it.
fn wished(o: &VarDictionary) -> Wished {
    let on = |k: &str| o.get(k).and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false);
    let t = |k: &str| o.get(k).map(|v| v.to_string()).unwrap_or_default();
    let more = o.get("more").and_then(|v| v.try_to::<PackedStringArray>().ok()).map_or(vec![], |v| v.as_slice().iter().map(|s| s.to_string()).collect());
    Wished { kind: t("kind"), shape: o.get("shape").and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0).clamp(0, 9) as u8, more, plate: t("plate"), keeps: on("keeps"), bare: on("bare"), off: on("off"), myself: on("myself"), free: on("free") }
}
fn st_of(st: &Stage, l: Place, at: Counter) -> &'static str {
    let Counter::Desk(s) = at else { return "" };
    st.soc.works.mills.at(l).and_then(|m| layout(m.house).machines.get(s as usize)).map_or("", |m| m.id)
}
fn answer(r: Option<Result<String, String>>) -> VarDictionary {
    match r {
        Some(Ok(s)) => vdict! { "word" => "", "said" => s.as_str() },
        Some(Err(e)) => vdict! { "word" => e.as_str(), "said" => "" },
        None => vdict! { "word" => NOWHERE, "said" => "" },
    }
}
/// What a page calls a thing in the Store: `part:17`, `who:204`, `no:3`; and what stands in the window of Pickup `made:12`.
fn key(g: Goods) -> String {
    match g { Goods::Part(n) => format!("part:{n}"), Goods::Somebody(n) => format!("who:{n}"), Goods::Ticket(n) => format!("no:{n}"), Goods::Made(n) => format!("made:{n}") }
}
fn of_key(k: &GString) -> Option<Goods> {
    let k = k.to_string();
    let (a, b) = k.split_once(':')?;
    let n: u32 = b.parse().ok()?;
    Some(match a { "part" => Goods::Part(n), "who" => Goods::Somebody(n), "no" => Goods::Ticket(n), "made" => Goods::Made(n), _ => return None })
}
/// Something that is no part of anybody, as it lies in a slot: under a name of its own (`thing`), for `id` is whose it is on these pages, and there it is what it is.
fn thing(s: &Stack) -> VarDictionary {
    vdict! { "thing" => &stack_dict(s) }
}
fn have(st: &Stage, h: &Have) -> VarDictionary {
    let mut d = match (h.who, &h.lump) {
        (0, Some(x)) => part_dict(*x),
        (0, None) => match h.what { Brought::Slot(i) => st.soc.p(PLAYER).bag.slots.get(i).and_then(|s| s.as_ref()).map_or_else(VarDictionary::new, thing), _ => VarDictionary::new() },
        (id, _) => st.soc.p(id).droid.as_deref().map_or_else(VarDictionary::new, |b| { let mut d = head_dict(b); d.set("tall", b.tall()); d }),
    };
    let slot = if let Brought::Slot(i) = h.what { i as i64 } else { -1 };
    d.extend_dictionary(&vdict! {
        "id" => h.who as i64, "slot" => slot, "name" => h.name.as_str(), "state" => h.state.as_str(), "kg" => h.kg, "pays" => h.pays, "on" => h.on, "note" => h.note.as_deref().unwrap_or(""), "why" => h.why.as_deref().unwrap_or(""),
        "in_sight" => h.who != 0 && st.get(h.who).is_some(), "things" => &pockets(st, h.who),
    }, true);
    d
}
/// What somebody has with them, thing by thing.
fn pockets(st: &Stage, id: Id) -> PackedStringArray {
    st.soc.people.get(id as usize).filter(|_| id != 0).map_or(vec![], |q| belongings::all_they_have(q, 0)).iter().map(|h| GString::from(&belongings::a(&h.it))).collect::<Vec<_>>().into()
}
fn shown(st: &Stage, l: Place, s: &Shown) -> VarDictionary {
    let q = &s.stall;
    let mut d = match (q.who, &s.lump) {
        (0, Some(x)) => part_dict(*x),
        (0, None) => {
            let it = if let Goods::Ticket(no) = q.what { st.soc.works.mills.at(l).and_then(|m| m.store.iter().find(|o| o.no == no)) } else { None };
            match it.map(|o| &o.it) { Some(It::Ware(w)) => as_goods(w).first().map_or_else(VarDictionary::new, thing), _ => VarDictionary::new() }
        }
        (id, _) => st.soc.p(id).droid.as_deref().map_or_else(VarDictionary::new, |b| { let mut d = head_dict(b); d.set("tall", b.tall()); d }),
    };
    // (in the window: the thing itself, and not whoever is in it)
    if let Goods::Made(no) = q.what { d = good_dict(st, no); }
    let story: PackedStringArray = s.story.iter().filter(|t| !t.is_empty()).map(GString::from).collect::<Vec<_>>().into();
    d.extend_dictionary(&vdict! {
        "key" => key(q.what).as_str(), "board" => q.board, "name" => q.name.as_str(), "words" => q.words.as_str(), "lot" => q.lot as i64, "price" => q.coins, "asks" => s.asks, "id" => q.who as i64, "was" => q.was as i64, "story" => &story,
        "on" => s.on, "kg" => s.kg, "in_sight" => q.who != 0 && st.get(q.who).is_some(),
    }, true);
    d
}
fn found(f: &Found, ago: f64) -> VarDictionary {
    let still = match f.still { Still::Hangs => "hangs", Still::Kept => "kept", Still::Pressed => "pressed", Still::Built => "built", Still::Made => "made", Still::Went => "went", Still::Ended => "ended" };
    vdict! { "lot" => f.lot as i64, "id" => f.who as i64, "name" => f.name.as_str(), "still" => still, "state" => f.state.as_str(), "days" => ago, "costs" => f.costs.unwrap_or(-1.0) }
}
fn face(st: &Stage, id: Id, d: &mut VarDictionary) {
    if let Some(b) = st.soc.people.get(id as usize).and_then(|q| q.droid.as_deref()) { d.extend_dictionary(&head_dict(b), false); }
    d.set("on", st.soc.people.get(id as usize).is_some_and(|q| q.alive() && q.wakeful()));
}
fn card(st: &Stage, c: &Card) -> VarDictionary {
    let now = st.soc.clock.t;
    let mut d = found(&c.found, (now - c.found.when) / DAY);
    face(st, c.found.who, &mut d);
    let next: VarArray = c.next.iter().map(|n| vdict! { "name" => n.name.as_str(), "floor" => n.floor as i64, "floor_name" => plan::floor_name(n.floor), "secs" => n.secs, "last" => n.last, "st" => if n.st == bloom_mill::flow::NO { -1 } else { n.st as i64 } }.to_variant()).collect();
    let steps: VarArray = c.steps.iter().map(|s| vdict! { "days" => (now - s.0) / DAY, "text" => s.1.as_str() }.to_variant()).collect();
    let rest: VarArray = c.rest.iter().map(|r| vdict! { "part" => r.0.name(), "where" => r.1.as_str() }.to_variant()).collect();
    d.extend_dictionary(&vdict! {
        "tok" => c.tok as i64, "letter" => c.letter.letter().to_string().as_str(), "means" => c.letter.means(), "clips" => c.clips as i64, "kg" => c.kg, "floor" => c.floor.map_or(99, |f| f as i64), "floor_name" => c.floor.map_or("", plan::floor_name),
        "at" => c.at.map_or(Vector3::ZERO, conv::v3), "is_there" => c.at.is_some(), "next" => &next, "steps" => &steps, "rest" => &rest, "by" => c.by.as_str(), "why" => c.why.as_str(), "came" => (now - c.when) / DAY, "paid" => c.paid,
        "kept" => ((c.kept - now) / DAY).max(0.0), "whole" => c.whole.unwrap_or(-1.0),
    }, true);
    d
}

#[godot_api(secondary)]
impl BloomWorld {
    // ------------------------------------------------------------- a desk

    /// All that is to be seen on the desk of a station: `name floor_name bay house eye`, who has the lever (`hands`), how it stands (`state words option t long done deeds`), the `levers`, who is `in_it`
    /// and who `waits`, what the first of them says (`say`), the `jam` and the `slip`.
    #[func]
    fn works_desk(&self, lot: Vector2i, st: GString) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|s| s.desk_there(l, &st.to_string()).map(|q| desk(s, &q))).flatten().unwrap_or_default()
    }
    /// Somebody stands at it with a hand on the lever: as long as that is said the house begins nothing there by itself.
    #[func]
    fn works_hold(&self, lot: Vector2i, st: GString) {
        self.stage(|s| s.has_hold_of(lot_of(lot), &st.to_string(), true));
    }
    #[func]
    fn works_let_go(&self, lot: Vector2i, st: GString) {
        self.stage(|s| s.has_hold_of(lot_of(lot), &st.to_string(), false));
    }
    /// The lever is down, the dial is at `slow` (0 as fast as it goes .. 1), and it is begun.
    #[func]
    fn works_pull(&self, lot: Vector2i, st: GString, option: GString, slow: f32) -> GString {
        said(self.stage(|s| s.pulls_there(lot_of(lot), &st.to_string(), &option.to_string(), slow)))
    }
    #[func]
    fn works_halt(&self, lot: Vector2i, st: GString, on: bool) -> GString {
        said(self.stage(|s| s.holds_there(lot_of(lot), &st.to_string(), on)))
    }
    /// The red one, and the whole floor.
    #[func]
    fn works_strike(&self, lot: Vector2i, st: GString, down: bool) -> GString {
        said(self.stage(|s| s.strikes_there(lot_of(lot), &st.to_string(), down)))
    }
    /// Something is between its teeth: `how` is one of the `ways` of the `jam`. `word`, or what came of it (`said`).
    #[func]
    fn works_unjam(&self, lot: Vector2i, st: GString, how: GString) -> VarDictionary {
        answer(self.stage(|s| s.unjams_there(lot_of(lot), &st.to_string(), &how.to_string())))
    }
    #[func]
    fn works_slip(&self, lot: Vector2i, st: GString) -> GString {
        said(self.stage(|s| s.tears_off_there(lot_of(lot), &st.to_string())))
    }
    /// For whoever goes round with a list and tries every lever: somebody it is meant for stands at the gate from now on, made for it. `id`, who it is (nought: nobody), or `word`: why there is nobody.
    #[func]
    fn works_try_out(&self, lot: Vector2i, st: GString, option: GString) -> VarDictionary {
        match self.stage(|s| s.stands_at_the_gate(lot_of(lot), &st.to_string(), &option.to_string())) {
            Some(Ok(id)) => vdict! { "word" => "", "id" => id as i64 },
            Some(Err(e)) => vdict! { "word" => e.as_str(), "id" => 0 },
            None => vdict! { "word" => NOWHERE, "id" => 0 },
        }
    }

    // ------------------------------------------------------------- the Intake

    /// What lies on the counter: whom and what one has with one that could go on the scales (`with`), who could be had for them (`newer`), what is on the board, what can be written under reasons, the
    /// tickets in one's bag, and who stands in the hall.
    #[func]
    fn works_intake(&self, lot: Vector2i) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|st| {
            let Some(m) = st.soc.works.mills.at(l) else { return VarDictionary::new() };
            let with: VarArray = st.brings_there(l).iter().map(|h| have(st, h).to_variant()).collect();
            let newer: VarArray = st.newer_there(l).iter().map(|n| {
                let mut d = st.soc.p(n.who).droid.as_deref().map_or_else(VarDictionary::new, head_dict);
                d.extend_dictionary(&vdict! { "id" => n.who as i64, "name" => n.name.as_str(), "words" => n.words.as_str(), "price" => n.price, "on" => true }, true);
                d.to_variant()
            }).collect();
            let board: VarArray = BOARD.iter().map(|b| vdict! { "id" => b.0, "name" => b.1, "coins" => b.2 }.to_variant()).collect();
            let reasons: VarArray = Why::ALL.iter().map(|w| vdict! { "id" => format!("{w:?}").to_lowercase().as_str(), "text" => w.text() }.to_variant()).collect();
            let tickets: VarArray = st.tickets_with_one().into_iter().map(|(i, no)| {
                let mut d = vdict! { "slot" => i as i64, "lot" => no as i64, "ours" => m.lots.iter().any(|t| t.no == no) };
                if let Some(t) = m.lots.iter().find(|t| t.no == no) { d.set("name", t.name.as_str()); }
                d.to_variant()
            }).collect();
            let hall: VarArray = m.gate.iter().filter(|a| a.who != 0).map(|a| { let q = st.soc.p(a.who); let mut d = vdict! { "id" => a.who as i64, "name" => q.given.as_str(), "in_sight" => st.get(a.who).is_some() }; face(st, a.who, &mut d); d.to_variant() }).collect();
            let mut d = house(st, l).unwrap_or_default();
            // (whoever stands on the scales just now, and what they come to)
            let on = st.soc.desk_there(l, if plan::is_great(m.house) { "weigh.a" } else { "weigh" }).and_then(|q| q.within.first().cloned());
            if let Some(c) = &on { d.set("scales", &caller(st, c)); }
            // (in a great house they make things; and there nobody is kept who is only kept)
            d.set("makes", plan::is_great(m.house));
            d.extend_dictionary(&vdict! { "house" => plan::look(m.house) as i64, "with" => &with, "newer" => &newer, "board" => &board, "reasons" => &reasons, "tickets" => &tickets, "hall" => &hall, "coins" => st.soc.p(PLAYER).coins }, true);
            d
        })
        .unwrap_or_default()
    }
    /// What somebody has with them, thing by thing. For whoever tries out what becomes of that: with `n` over nought they have so many handfuls more first, such as people have with them.
    #[func]
    fn works_pockets(&self, id: i64, n: i64) -> PackedStringArray {
        self.stage(|st| {
            let id = id.max(0) as Id;
            if id == 0 || id as usize >= st.soc.people.len() { return PackedStringArray::new(); }
            if n > 0 {
                let mut v: Vec<Stack> = (0..n.min(6)).flat_map(|k| belongings::what_people_have((id as u64) << 8 | k as u64)).collect();
                let q = st.soc.p_mut(id);
                if q.hand.is_none() { q.hand = v.pop(); }
                q.coins += 14.0;
                for s in v { let _ = q.bag.add(s); }
            }
            pockets(st, id)
        })
        .unwrap_or_default()
    }
    /// The form is signed. `o`: `who` or `slot`; `how` (`sell trade leave keep make`), `new` for a trade; what is ticked (`off days unseen whole keep`), and `why`; and what stands on the green sheet, for `make` (`works_sum`). Comes back:
    /// `word`, or `said coins lot new`.
    #[func]
    fn works_give(&self, lot: Vector2i, o: VarDictionary) -> VarDictionary {
        let n = |k: &str| o.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0);
        let on = |k: &str| o.get(k).and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false);
        let t = |k: &str| o.get(k).map(|v| v.to_string()).unwrap_or_default();
        let what = if n("who") > 0 { Brought::Who(n("who") as Id) } else { Brought::Slot(n("slot").max(0) as usize) };
        let how = match t("how").as_str() { "trade" => Way::Trade(n("new").max(0) as Id), "leave" => Way::Leave, "keep" => Way::Keep, _ => Way::Sell };
        let ticks = Ticks { off: on("off"), days: on("days"), unseen: on("unseen"), whole: on("whole"), keep: n("keep").clamp(0, 14) as u8 };
        let why = Why::ALL.into_iter().find(|w| format!("{w:?}").to_lowercase() == t("why")).unwrap_or_default();
        let green = (t("how") == "make").then(|| wished(&o));
        match self.stage(|st| if let Some(w) = &green { st.signs_the_green_sheet(lot_of(lot), what, w, why) } else { st.gives_there(lot_of(lot), what, how, ticks, why) }) {
            Some(Ok(r)) => vdict! { "word" => "", "said" => r.words.as_str(), "coins" => r.coins, "lot" => r.lot as i64, "new" => r.new as i64 },
            Some(Err(e)) => vdict! { "word" => e.as_str(), "said" => "", "coins" => 0.0, "lot" => 0, "new" => 0 },
            None => vdict! { "word" => NOWHERE, "said" => "", "coins" => 0.0, "lot" => 0, "new" => 0 },
        }
    }
    /// The green sheet, for whoever is on the scales (`who`), or for something in the bag (`slot`), as long as nothing is signed: `name`, `why` they cannot become anything, what the clerk would make of them (`clerk`, `clerk_says`), `cut`, in how
    /// many minutes the first cut is made, `round`, what one thing more takes, the `ticks`, the `tabs`, and the `things`: each with `id name card fee takes grade awake arms why says minutes over look`. It is asked for when somebody else is
    /// chosen, or something else of what is over (`more`), and not three times a second.
    #[func]
    fn works_wishes(&self, lot: Vector2i, who: i64, slot: i64, more: PackedStringArray) -> VarDictionary {
        let l = lot_of(lot);
        let what = if who > 0 { Brought::Who(who as Id) } else { Brought::Slot(slot.max(0) as usize) };
        let more: Vec<String> = more.as_slice().iter().map(|s| s.to_string()).collect();
        self.stage(|st| {
            let Some(s) = st.wishes_there(l, what, &more) else { return VarDictionary::new() };
            let part = part_of(st, what);
            let mut d = match st.soc.people.get(s.who as usize).filter(|_| s.who != 0).and_then(|q| q.droid.as_deref()) {
                Some(b) => { let mut d = head_dict(b); d.set("tall", b.tall()); d }
                None => part.map_or_else(VarDictionary::new, part_dict),
            };
            let works = house(st, l).and_then(|h| h.get("name")).map_or(String::new(), |n| n.to_string());
            let things: VarArray = s.rows.iter().map(|r| {
                let over: VarArray = r.over.iter().map(|o| vdict! { "id" => o.0, "name" => wares::ware(o.0).map_or(o.0, |w| w.name), "fee" => wares::ware(o.0).map_or(0.0, |w| w.fee), "why" => o.1.err().unwrap_or("") }.to_variant()).collect();
                let takes: PackedInt32Array = r.takes.iter().map(|f| *f as i32).collect::<Vec<_>>().into();
                // (where one can say which of several it is to be: the irons at the end of a helve)
                let shapes: PackedStringArray = match r.ware.goes { Goes::Thing(v) if v.len() > 1 => v.iter().map(|k| GString::from(item::def(*k).name.split(' ').next_back().unwrap_or(""))).collect::<Vec<_>>().into(), _ => PackedStringArray::new() };
                let look = st.soc.as_it_would_be(l, &s.stuff, part.as_ref(), r.ware.id, 0).filter(|_| crate::goods::has_a_shape(r.ware)).map_or(0, |q| crate::goods::note(&q));
                vdict! {
                    "id" => r.ware.id, "name" => r.ware.name, "tab" => wishes::TABS.iter().position(|t| t.0 == r.ware.line).unwrap_or(0) as i64, "card" => r.ware.card, "fee" => r.fee, "takes" => &takes, "grade" => r.grade as i64, "awake" => r.ware.awake(),
                    "arms" => r.could.unwrap_or(0) as i64, "why" => r.could.err().unwrap_or(""), "says" => r.says, "minutes" => r.minutes, "over" => &over, "look" => look, "shapes" => &shapes,
                    "does" => wrought::uses::as_good_as(r.ware, r.grade).as_str(), "is" => r.ware.is, "weapon" => matches!(r.ware.goes, Goes::Arm(_)),
                }.to_variant()
            }).collect();
            let tabs: PackedStringArray = wishes::TABS.iter().map(|t| GString::from(t.1)).collect::<Vec<_>>().into();
            let [they, them, their] = st.soc.people.get(s.who as usize).filter(|_| s.who != 0).map_or(["it", "it", "its"], bloom_core::life::mill::desk::pronouns);
            let words = |t: &str| { let t = t.replace("{them}", them).replace("{their}", their); if let Some(r) = t.strip_prefix("{they}") { format!("{}{}{r}", they[..1].to_uppercase(), &they[1..]) } else { t.replace("{they}", they) } };
            let black = st.soc.works.mills.at(l).is_some_and(|m| plan::look(m.house) == plan::KURO);
            let ticks: VarArray = TICKS.iter().filter(|t| t.0 != "free" || black).map(|t| vdict! { "id" => t.0, "name" => words(t.1).as_str(), "coins" => t.2 }.to_variant()).collect();
            let fields: PackedStringArray = wares::FIELDS.iter().map(|f| GString::from(*f)).collect::<Vec<_>>().into();
            let clerk: PackedStringArray = wishes::CLERK.iter().map(|c| GString::from(&c.replace("her yourself", &format!("{them} yourself")).replace("She has one spine", &format!("{}{} has one spine", they[..1].to_uppercase(), &they[1..])))).collect::<Vec<_>>().into();
            d.extend_dictionary(&vdict! {
                "id" => s.who as i64, "name" => s.name.as_str(), "works" => works.as_str(), "house" => plan::look(st.soc.works.mills.at(l).map_or(0, |m| m.house)) as i64, "on" => s.who != 0 && st.soc.p(s.who).wakeful(), "why" => s.why.as_deref().unwrap_or(""), "clerk" => s.clerk.0, "clerk_says" => s.clerk.1, "says" => &clerk, "any" => wishes::ANY[(s.who % 2) as usize], "cut" => s.cut, "round" => s.round,
                "things" => &things, "tabs" => &tabs, "ticks" => &ticks, "fields" => &fields, "has" => &vdict! { "left" => s.stuff.arms[0], "right" => s.stuff.arms[1], "back" => s.stuff.back, "shins" => s.stuff.shins, "head" => s.who != 0 },
                "coins" => st.soc.p(PLAYER).coins, "hour" => st.soc.clock.hour(), "pace" => st.soc.pace,
            }, true);
            d
        })
        .unwrap_or_default()
    }
    /// What would come of them, large, for the plate that goes round: something in the hand or on somebody (`look`, to be asked for with `works_turns`), somebody on another body (`doll`, as `works_doll` has it, and how `tall`), or whatever has a
    /// picture in a slot (`thing`). Asked when something else is pointed at.
    #[func]
    fn works_would_be(&self, lot: Vector2i, who: i64, slot: i64, kind: GString, shape: i64) -> VarDictionary {
        let (l, kind) = (lot_of(lot), kind.to_string());
        let what = if who > 0 { Brought::Who(who as Id) } else { Brought::Slot(slot.max(0) as usize) };
        self.stage(|st| {
            let (Some(w), Some(s)) = (wares::ware(&kind), st.stuff_of(what).map(|s| s.0)) else { return VarDictionary::new() };
            if let Some(d) = st.soc.as_they_would_stand(s.who, w.id) { return vdict! { "doll" => figure_of(st, s.who, &d).as_str(), "tall" => d.tall() }; }
            let part = part_of(st, what);
            let q = st.soc.as_it_would_be(l, &s, part.as_ref(), w.id, shape.clamp(0, 9) as u8);
            if crate::goods::has_a_shape(w) { return q.map_or_else(VarDictionary::new, |q| vdict! { "look" => crate::goods::note(&q) }); }
            let print = q.and_then(|q| q.parts.first().map(wrought::print_of)).unwrap_or(0);
            let grade = if s.who != 0 { st.soc.would_come_out(s.who, w.id) } else { 3 };
            wrought::looks_like(w, print, grade, 0).map_or_else(VarDictionary::new, |s| vdict! { "thing" => &stack_dict(&s) })
        })
        .unwrap_or_default()
    }
    /// One of them in the round, as soon as it has been put together: `mesh`, and the box it fills (`lo`, `hi`). Until then nothing: ask again.
    #[func]
    fn works_turns(&self, look: i64) -> VarDictionary {
        let Some((q, _)) = crate::goods::seen(look).and_then(|d| crate::parts::good(&d)) else { return VarDictionary::new() };
        vdict! { "mesh" => &q.mesh, "lo" => conv::v3(q.lo), "hi" => conv::v3(q.hi) }
    }
    /// What it comes to as it stands on the sheet: `who` or `slot`, `kind shape more plate`, and what is ticked (`off myself keeps bare free`). `word`, why it cannot be; or `all`, what it costs, the `arms` of the house, and what is made, one
    /// after the other (`things`).
    #[func]
    fn works_sum(&self, lot: Vector2i, o: VarDictionary) -> VarDictionary {
        let n = |k: &str| o.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0);
        let what = if n("who") > 0 { Brought::Who(n("who") as Id) } else { Brought::Slot(n("slot").max(0) as usize) };
        let w = wished(&o);
        match self.stage(|st| st.comes_to_there(lot_of(lot), what, &w)) {
            Some(Ok(b)) => {
                let things: PackedStringArray = b.things.iter().map(|t| GString::from(&t.0)).collect::<Vec<_>>().into();
                vdict! { "word" => "", "all" => b.all(), "arms" => b.arms as i64, "things" => &things }
            }
            Some(Err(e)) => vdict! { "word" => e.as_str(), "all" => 0.0, "arms" => 0 },
            None => vdict! { "word" => NOWHERE, "all" => 0.0, "arms" => 0 },
        }
    }

    /// For trying things out, as long as no town has one of its own: the works on that lot is one of the two great ones from now on (2 or 3), with everybody who goes about in it. No wall of it is drawn.
    #[func]
    fn works_becomes(&self, lot: Vector2i, house: i64) -> bool {
        self.stage(|st| st.soc.is_a_great_one(lot_of(lot), house.clamp(2, 3) as u8)).is_some()
    }

    // ------------------------------------------------------------- Pickup

    /// The little doors: what one has ordered there (`orders`: `order lot name what words come door where no minutes days ready half`), the `doors` as they stand (`n lamp what no who coins yours`), how many are about who can speak (`about`, and
    /// how many may be, `most`), and what one has with one that somebody could be taken out of (`within`).
    #[func]
    fn works_orders(&self, lot: Vector2i) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|st| {
            let Some(m) = st.soc.works.mills.at(l) else { return VarDictionary::new() };
            let halves: Vec<u32> = st.tickets_with_one().into_iter().map(|t| t.1).collect();
            let orders: VarArray = st.orders_there_of_yours(l).iter().map(|q| {
                let thing = wishes::Thing { kind: q.kind.clone(), come: q.come, door: q.door, ..Default::default() };
                let mut d = good_dict(st, q.no);
                let there = if q.come == Come::Ready { where_that_is(q.door) } else { String::new() };
                d.extend_dictionary(&vdict! {
                    "order" => q.order as i64, "lot" => q.lot as i64, "name" => q.name.as_str(), "what" => wishes::a(&q.kind).as_str(), "kind" => q.kind.as_str(), "words" => as_it_stands(&thing).as_str(), "ready" => q.come == Come::Ready, "over" => q.come > Come::Ready,
                    "making" => matches!(q.come, Come::Begun | Come::Making(_) | Come::Tried), "door" => q.door as i64, "where" => there.as_str(), "no" => q.no as i64, "minutes" => q.minutes, "days" => q.days,
                    "half" => q.lot == 0 || halves.contains(&q.lot),
                }, true);
                d.to_variant()
            }).collect();
            let doors: VarArray = st.doors_there(l).iter().map(|q| {
                let (what, who) = (if q.kind.is_empty() { String::new() } else { wishes::a(&q.kind) }, if q.who != 0 { st.soc.p(q.who).given.clone() } else { String::new() });
                vdict! { "n" => q.n as i64, "lamp" => q.lamp as i64, "what" => what.as_str(), "no" => q.no as i64, "who" => who.as_str(), "coins" => q.coins, "yours" => q.yours, "where" => where_that_is(q.n).as_str() }.to_variant()
            }).collect();
            let within: VarArray = st.soc.p(PLAYER).bag.iter().filter(|s| st.soc.soul_of(s.no()).is_some()).map(|s| { let mut d = good_dict(st, s.no()); d.set("name", st.soc.soul_of(s.no()).map_or(String::new(), |w| st.soc.p(w).given.clone()).as_str()); d.to_variant() }).collect();
            // (halves that nothing lies behind any more, or that belong to something else)
            let live: Vec<u32> = m.orders.iter().filter(|o| o.what == bloom_mill::works::Errand::Made && o.by == PLAYER).map(|o| o.lot).collect();
            let old: VarArray = halves.iter().filter(|n| !live.contains(n)).filter_map(|n| m.page(*n).map(|t| (n, t))).map(|(n, t)| vdict! { "lot" => *n as i64, "name" => t.name.as_str(), "words" => if t.steps.iter().any(|s| matches!(s.1, Step::Fetched(_))) { "It has been fetched" } else if t.steps.iter().any(|s| matches!(s.1, Step::Ready(..))) { "Nobody came for it" } else { "Half of something else" } }.to_variant()).collect();
            let mut d = house(st, l).unwrap_or_default();
            d.extend_dictionary(&vdict! {
                "house" => plan::look(m.house) as i64, "old" => &old, "orders" => &orders, "doors" => &doors, "within" => &within, "about" => (st.soc.shows_at_pickup(l)[3] & 0xFFFF) as i64, "most" => pickup::LICENCE as i64, "coins" => st.soc.p(PLAYER).coins, "hour" => st.soc.clock.hour(),
                "busy" => m.counter.iter().any(|c| c.by == PLAYER) || m.tasks.iter().any(|t| t.1.call.as_ref().is_some_and(|c| c.by == PLAYER)), "out_of_it" => pickup::OUT_OF_IT, "no_half" => pickup::NO_HALF,
            }, true);
            d
        })
        .unwrap_or_default()
    }
    /// One of the halves in one's bag is laid on the counter, whichever that is, by its number. `word`, or what is `said`.
    #[func]
    fn works_half(&self, lot: Vector2i, no: i64) -> VarDictionary {
        answer(self.stage(|st| st.lays_a_half_down(lot_of(lot), no.max(0) as u32)))
    }
    /// One's half is laid on the counter, for that order; or (`look`) the door is only to be opened. `word`, or what is `said`.
    #[func]
    fn works_fetch(&self, lot: Vector2i, order: i64, look: bool) -> VarDictionary {
        answer(self.stage(|st| if look { st.looks_there(lot_of(lot), order.max(0) as u32) } else { st.fetches_there(lot_of(lot), order.max(0) as u32) }))
    }
    /// Whoever is in the thing with that number is taken out of it. `word`, or what is `said`, and what it has cost (`coins`).
    #[func]
    fn works_out_of_it(&self, lot: Vector2i, no: i64) -> VarDictionary {
        match self.stage(|st| st.has_them_taken_out(lot_of(lot), no.max(0) as u32)) {
            Some(Ok(r)) => vdict! { "word" => "", "said" => r.words.as_str(), "coins" => r.coins },
            Some(Err(e)) => vdict! { "word" => e.as_str(), "said" => "", "coins" => 0.0 },
            None => vdict! { "word" => NOWHERE, "said" => "", "coins" => 0.0 },
        }
    }
    /// One of the sheets off the pile.
    #[func]
    fn works_dues(&self, lot: Vector2i) -> GString {
        said(self.stage(|st| st.takes_the_dues(lot_of(lot))))
    }
    /// A ticket out of the bag is laid on the counter: which `lot` it is, or what is the matter with it (`word`).
    #[func]
    fn works_show(&self, lot: Vector2i, slot: i64) -> VarDictionary {
        match self.stage(|st| st.shows_a_ticket(lot_of(lot), slot.max(0) as usize)) {
            Some(Ok(n)) => vdict! { "word" => "", "lot" => n as i64 },
            Some(Err(e)) => vdict! { "word" => e.as_str(), "lot" => 0 },
            None => vdict! { "word" => NOWHERE, "lot" => 0 },
        }
    }

    // ------------------------------------------------------------- the Store

    /// Everything that is for sale there, `things`, each under one of the `boards`; whoever is `with` one, to try something on; and what one could sell there oneself (`yours`), where they buy.
    #[func]
    fn works_store(&self, lot: Vector2i) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|st| {
            let v = st.store_there(l);
            let things: VarArray = v.iter().map(|s| shown(st, l, s).to_variant()).collect();
            let names = ["Arms and legs", "Heads", "Whole ones", "Cubes", "Plates", "By the kilo", "Clothes", "Odds and ends", "In the window"];
            // (a window by the street there is only in a great house)
            let great = st.soc.works.mills.at(l).is_some_and(|m| plan::is_great(m.house));
            let boards: VarArray = BOARDS.iter().zip(names).filter(|(b, _)| **b != "made" || great).map(|(b, n)| vdict! { "id" => *b, "name" => n, "n" => v.iter().filter(|s| s.stall.board == *b).count() as i64 }.to_variant()).collect();
            let hers = st.brings_there(l);
            let with: VarArray = hers.iter().filter(|h| h.who != 0).map(|h| have(st, h).to_variant()).collect();
            let yours: VarArray = hers.iter().filter(|h| h.lump.is_some()).map(|h| have(st, h).to_variant()).collect();
            let wants: PackedStringArray = st.wanted_here(l).iter().map(GString::from).collect::<Vec<_>>().into();
            let mut d = house(st, l).unwrap_or_default();
            d.extend_dictionary(&vdict! { "house" => plan::look(st.soc.works.mills.at(l).map_or(0, |m| m.house)) as i64, "makes" => great, "mill" => st.soc.works.mills.at(l).is_some(), "things" => &things, "boards" => &boards, "with" => &with, "yours" => &yours, "wants" => &wants, "coins" => st.soc.p(PLAYER).coins }, true);
            d
        })
        .unwrap_or_default()
    }
    /// A part out of the bag, over a counter where they buy them: `coins`, or `word`.
    #[func]
    fn works_part_sold(&self, lot: Vector2i, slot: i64) -> VarDictionary {
        paid(self.stage(|st| st.scrap_part(PLAYER, lot_of(lot), slot.max(0) as usize)))
    }
    /// What somebody looks like, for a doll to put on.
    #[func]
    fn works_doll(&self, id: i64) -> GString {
        self.stage(|st| st.soc.people.get(id.max(0) as usize).and_then(|q| q.droid.as_deref()).map(|d| figure_of(st, id as Id, d))).flatten().map_or(GString::new(), |s| GString::from(&s))
    }
    /// "Is that the last word?" `word`, or what is asked now (`asks`), and whether it has come `down`.
    #[func]
    fn works_haggle(&self, lot: Vector2i, what: GString) -> VarDictionary {
        let Some(g) = of_key(&what) else { return vdict! { "word" => "Somebody else has had it.", "asks" => 0.0, "down" => false } };
        match self.stage(|st| st.haggles_there(lot_of(lot), g)) {
            Some(Ok((n, down))) => vdict! { "word" => "", "asks" => n, "down" => down },
            Some(Err(e)) => vdict! { "word" => e.as_str(), "asks" => 0.0, "down" => false },
            None => vdict! { "word" => NOWHERE, "asks" => 0.0, "down" => false },
        }
    }
    #[func]
    fn works_buy(&self, lot: Vector2i, what: GString) -> VarDictionary {
        let Some(g) = of_key(&what) else { return answer(Some(Err("Somebody else has had it.".into()))) };
        answer(self.stage(|st| st.buys_there(lot_of(lot), g)))
    }
    /// It is held against whoever that is: `word`, or in which `seat` and how it sits (`words`), and what they would look like (`look`, for a doll).
    #[func]
    fn works_try(&self, lot: Vector2i, what: GString, whom: i64) -> VarDictionary {
        let Some(g) = of_key(&what) else { return vdict! { "word" => "Somebody else has had it.", "words" => "" } };
        let l = lot_of(lot);
        self.stage(|st| match st.tries_there(l, g, whom.max(0) as Id) {
            Ok(t) => {
                let look = st.with_that_on(l, g, whom.max(0) as Id).map(|d| figure_of(st, whom.max(0) as Id, &d)).unwrap_or_default();
                vdict! { "word" => "", "words" => t.words.as_str(), "seat" => t.seat.name(), "look" => look.as_str() }
            }
            Err(e) => vdict! { "word" => e.as_str(), "words" => "" },
        })
        .unwrap_or_else(|| vdict! { "word" => NOWHERE, "words" => "" })
    }

    // ------------------------------------------------------------- the counting-house

    /// The board, the floors and the mains, whoever runs the wall, and the search that is going on there (`search`: `words by t long done found why`).
    #[func]
    fn works_tally(&self, lot: Vector2i) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|st| {
            let s = st.the_wall_says(l);
            let Some(m) = st.soc.works.mills.at(l) else { return VarDictionary::new() };
            let f = &m.works.flow;
            let now = st.soc.clock.t;
            let floors: VarArray = plan::floors(m.house).iter().map(|y| vdict! { "floor" => *y as i64, "name" => plan::floor_name(*y), "still" => f.still.contains(y), "n" => 0 }.to_variant()).collect();
            let mains: VarArray = circuit::NAMES.iter().enumerate().map(|(i, n)| vdict! { "n" => i as i64, "name" => *n, "on" => f.power >> i & 1 == 1, "fixed" => i as u8 == circuit::CHUTES }.to_variant()).collect();
            let mine = st.creative || st.soc.lots.get(&l).is_some_and(|f| f.owner == PLAYER);
            let grounds: VarArray = GROUNDS.iter().map(|g| vdict! { "id" => g.0, "text" => g.1 }.to_variant()).collect();
            let by: VarArray = By::ALL.iter().map(|b| vdict! { "id" => b.id(), "text" => b.text() }.to_variant()).collect();
            let mut d = house(st, l).unwrap_or_default();
            d.extend_dictionary(&vdict! {
                "house" => plan::look(m.house) as i64, "due" => m.quota() as f32 / 1000.0, "done" => m.shift.1 as f32 / 1000.0, "more" => m.due as i64, "shift" => m.shift.0, "hooter" => f.now.saturating_sub(m.hooter) as f32 / 1000.0, "dinner" => m.dinner,
                "floors" => &floors, "mains" => &mains, "all_still" => f.power != u8::MAX, "mine" => mine, "grounds" => &grounds, "by" => &by, "coins" => st.soc.p(PLAYER).coins, "clips" => &clips(),
                "mercy" => m.works.rules.mercy, "haste" => m.works.rules.haste, "price" => m.works.rules.price,
            }, true);
            // (whom one might be looking for there, so that whoever has no letters under their hand can ask as well)
            let mine: PackedStringArray = st.soc.whom_one_asks_after(l).into_iter().map(|i| GString::from(&st.soc.p(i).given)).collect::<Vec<_>>().into();
            d.set("after", &mine);
            let clerk = m.built.iter().find(|b| layout(m.house).machines.get(b.0 as usize).is_some_and(|q| q.id == "tally")).map(|b| b.2);
            if let Some(id) = clerk {
                let mut q = vdict! { "id" => id as i64, "name" => st.soc.p(id).given.as_str(), "in_sight" => st.get(id).is_some(), "say" => st.says_at_the_desk(id).0.as_str() };
                face(st, id, &mut q);
                d.set("clerk", &q);
            }
            if let Some(q) = s {
                let v: VarArray = q.found.iter().map(|x| { let mut d = found(x, (now - x.when) / DAY); face(st, x.who, &mut d); d.to_variant() }).collect();
                d.set("search", &vdict! { "words" => q.words.as_str(), "by" => q.by.id(), "t" => q.t, "long" => q.long, "done" => q.done, "found" => &v, "why" => q.why.as_deref().unwrap_or("") });
            }
            d
        })
        .unwrap_or_default()
    }
    /// The wall is set going: `by` is `name number looks whose`. Why it does not turn.
    #[func]
    fn works_search(&self, lot: Vector2i, words: GString, by: GString) -> GString {
        said(self.stage(|st| st.asks_the_wall(lot_of(lot), &words.to_string(), By::of(&by.to_string()))))
    }
    /// All that is written there about a lot.
    #[func]
    fn works_card(&self, lot: Vector2i, no: i64) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|st| st.soc.card_of(l, no.max(0) as u32).map(|c| {
            let mut d = card(st, &c);
            let things: VarArray = st.soc.what_became_of_it(l, c.found.lot).iter().map(|t| vdict! { "part" => t.0.as_str(), "where" => t.1.as_str() }.to_variant()).collect();
            d.set("things", &things);
            // (and on the page itself, under whatever else there is of them: where it lies, and what)
            let mut rest: VarArray = d.get("rest").map_or_else(VarArray::new, |v| v.to());
            for (at, what) in st.soc.what_lies_where(l, c.found.lot) { rest.push(&vdict! { "part" => at, "where" => what.as_str() }.to_variant()); }
            d.set("rest", &rest);
            d
        })).flatten().unwrap_or_default()
    }
    /// Whoever has that number (nought: whoever was given up last), for a camera that goes along with them: `lot name words at there`, and in the world `from`, `to`.
    #[func]
    fn works_follow(&self, lot: Vector2i, no: i64) -> VarDictionary {
        self.stage(|st| st.follows_there(lot_of(lot), no.max(0) as u32).map(|f| vdict! {
            "lot" => f.lot as i64, "id" => f.who as i64, "name" => f.name.as_str(), "words" => f.words.as_str(), "at" => f.at, "there" => f.there, "from" => conv::v3(f.from), "to" => conv::v3(f.to), "clock" => st.soc.clock.clock().as_str(),
        })).flatten().unwrap_or_default()
    }
    /// Somebody of the town is on the way there with one of theirs, from this moment on. Their names; nothing, if nobody there has one.
    #[func]
    fn works_bring(&self, lot: Vector2i) -> PackedStringArray {
        self.stage(|st| st.somebody_brings_theirs(lot_of(lot)).map(|(a, b)| [st.soc.p(a).name(), st.soc.p(b).given.clone()])).flatten().iter().flatten().map(GString::from).collect::<Vec<_>>().into()
    }
    #[func]
    fn works_have_back(&self, lot: Vector2i, no: i64, whole: bool) -> VarDictionary {
        answer(self.stage(|st| st.has_back(lot_of(lot), no.max(0) as u32, whole)))
    }
    /// Form nine: `word`, or whether it was `granted`.
    #[func]
    fn works_form9(&self, lot: Vector2i, no: i64, grounds: GString) -> VarDictionary {
        match self.stage(|st| st.objects_to(lot_of(lot), no.max(0) as u32, &grounds.to_string())) {
            Some(Ok(g)) => vdict! { "word" => "", "granted" => g },
            Some(Err(e)) => vdict! { "word" => e.as_str(), "granted" => false },
            None => vdict! { "word" => NOWHERE, "granted" => false },
        }
    }
    /// More is due in a shift, or less: -2 .. 2.
    #[func]
    fn works_quota(&self, lot: Vector2i, n: i64) -> GString {
        said(self.stage(|st| st.sets_what_is_due(lot_of(lot), n as i32)))
    }
    #[func]
    fn works_hooter(&self, lot: Vector2i) -> GString {
        said(self.stage(|st| st.pulls_the_hooter(lot_of(lot))))
    }
    #[func]
    fn works_books(&self, lot: Vector2i) -> GString {
        said(self.stage(|st| st.closes_the_books(lot_of(lot))))
    }
    /// A floor stands still, or goes on; 99 is all of them.
    #[func]
    fn works_floor(&self, lot: Vector2i, floor: i64, stop: bool) -> GString {
        said(self.stage(|st| st.stops_a_floor(lot_of(lot), (floor != 99).then_some(floor.clamp(-100, 100) as i8), stop)))
    }
    #[func]
    fn works_main(&self, lot: Vector2i, n: i64, off: bool) -> GString {
        said(self.stage(|st| st.throws_a_main(lot_of(lot), n.clamp(0, 255) as u8, off)))
    }
    /// The dials of whoever has the say there: `mercy haste price`; below nought it goes by itself again.
    #[func]
    fn works_dial(&self, lot: Vector2i, what: GString, v: f32) -> GString {
        let d = match what.to_string().as_str() { "mercy" => Dial::Mercy, "haste" => Dial::Haste, _ => Dial::Price };
        said(self.stage(|st| st.turns_a_dial(lot_of(lot), d, (v >= 0.0).then_some(v))))
    }
    /// Something in an envelope, for whoever sees to it that they are off first.
    #[func]
    fn works_tip(&self, lot: Vector2i, no: i64, coins: f32) -> GString {
        said(self.stage(|st| st.leaves_an_envelope(lot_of(lot), no.max(0) as u32, coins)))
    }

    // ------------------------------------------------------------- the drawing of the house

    /// A house as it is drawn on the wall, once for all: `floors` (`floor name`), `posts` (`id name floor bay at`, in the order of the plan), and `ways` (`kind floor line`), in the house's own room.
    #[func]
    fn works_house(&self, house: i64) -> VarDictionary {
        let n = house.clamp(0, 1) as u8;
        let h = layout(n);
        let floors: VarArray = plan::floors(n).iter().map(|y| vdict! { "floor" => *y as i64, "name" => plan::floor_name(*y) }.to_variant()).collect();
        let posts: VarArray = h.machines.iter().map(|m| {
            let name = station::by_id(m.make).map_or(match m.id { "store" => "the Store", "yard" => "the yard", "pegs" => "the pegs", x => x }, |k| k.name);
            vdict! { "id" => m.id, "make" => m.make, "name" => name, "floor" => m.floor as i64, "bay" => m.bay as i64, "at" => conv::v3(m.spot([0.0, 1.0, 0.0])) }.to_variant()
        }).collect();
        let ways: VarArray = h.ways.iter().map(|w| {
            // (a line on a drawing: a point every half metre is as much as anybody sees)
            let long = w.track.long();
            let k = (long / 0.5).ceil().clamp(1.0, 400.0) as i32;
            let line: PackedVector3Array = (0..=k).map(|i| conv::v3(w.track.at(long * i as f32 / k as f32).0)).collect::<Vec<_>>().into();
            vdict! { "id" => w.id.as_str(), "kind" => format!("{:?}", w.kind).to_lowercase().as_str(), "floor" => w.floor as i64, "line" => &line }.to_variant()
        }).collect();
        vdict! { "house" => n as i64, "floors" => &floors, "posts" => &posts, "ways" => &ways }
    }
    /// What a map in the player's hand has of the works of a town: `lot house name floors` (those they have been on), and if they are in it, `here` (in the house's own room), `yaw` and `floor`. Empty:
    /// there is none, or they have never set foot in it. `town`: -1 for the one they are in.
    #[func]
    fn works_known(&self, town: i64) -> VarDictionary {
        self.stage(|st| {
            let at = st.you.pos;
            let in_ = st.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32);
            // (without a town: whichever is within a few hundred metres, and that is as far as such a town goes)
            let far = |l: Place| { let e = st.soc.entry(l); (e[0] - at.x).hypot(e[2] - at.z) };
            let mut all: Vec<Place> = st.soc.works.mills.all.iter().map(|m| m.0).filter(|l| if town >= 0 { l.0 as i64 == town } else { far(*l) < 500.0 }).collect();
            all.sort_by(|a, b| (Some(*a) != in_).cmp(&(Some(*b) != in_)).then(far(*a).total_cmp(&far(*b))));
            for l in all {
                let v = st.soc.floors_known(l, st.creative);
                let Some(m) = st.soc.works.mills.at(l).filter(|_| !v.is_empty()) else { continue };
                let floors: PackedInt32Array = v.iter().map(|f| *f as i32).collect::<Vec<_>>().into();
                let mut d = vdict! { "lot" => Vector2i::new(l.0 as i32, l.1 as i32), "house" => m.house as i64, "name" => st.soc.lots.get(&l).map_or("The scrap works", |f| f.name.as_str()), "floors" => &floors };
                if let Some(room) = st.soc.the_house_stands(l).filter(|_| in_ == Some(l)) {
                    let p = room.inverse().transform_point3(at);
                    let way = room.inverse().transform_vector3(st.you.look);
                    d.set("here", conv::v3(p));
                    d.set("way", conv::v3(way));
                    d.set("floor", bloom_core::life::mill::wall::which_floor(m.house, p.y + 0.4) as i64);
                }
                return d;
            }
            VarDictionary::new()
        })
        .unwrap_or_default()
    }
    /// And what moves on it: `dots` (five numbers each: where, what sort, under which docket), `lamps` and `kept` in the order of the posts, `still`.
    #[func]
    fn works_dots(&self, lot: Vector2i) -> VarDictionary {
        self.stage(|st| st.soc.the_house_now(lot_of(lot)).map(|n| {
            let dots: PackedFloat32Array = n.dots.iter().flat_map(|d| [d.at.x, d.at.y, d.at.z, d.sort as u8 as f32, d.tok as f32]).collect::<Vec<_>>().into();
            let lamps: PackedByteArray = n.lamps.iter().map(|l| l.0 as u8).collect::<Vec<_>>().into();
            let kept: PackedInt32Array = n.lamps.iter().map(|l| l.1 as i32).collect::<Vec<_>>().into();
            let still: PackedInt32Array = n.still.iter().map(|f| *f as i32).collect::<Vec<_>>().into();
            vdict! { "dots" => &dots, "lamps" => &lamps, "kept" => &kept, "still" => &still, "due" => n.board[0], "done" => n.board[1], "dinner" => n.dinner }
        }))
        .flatten()
        .unwrap_or_default()
    }
    /// Which way somebody's face points, for the glass on those pages; nothing, if they are nowhere to be seen.
    #[func]
    fn face_way(&self, id: i64) -> Vector3 {
        self.cast.as_ref().and_then(|c| c.faces(id as Id)).map_or(Vector3::ZERO, conv::v3)
    }
}
impl BloomWorld {
    /// One of those pages is to be opened: `mill` (which), `lot`, and at which station or which board.
    pub(crate) fn opens_the_works(&self, l: Place, at: Counter) -> VarDictionary {
        let st = self.stage(|s| st_of(s, l, at)).unwrap_or_default();
        let mut d = vdict! { "mill" => at.page(), "lot" => Vector2i::new(l.0 as i32, l.1 as i32), "st" => st };
        if let Counter::Store(b) = at { d.set("board", b); }
        d
    }
}
/// Somebody as they would look with other parts on them, for a doll to put on (`NpcRig::wear_likeness`).
fn figure_of(st: &Stage, id: Id, d: &Droid) -> String {
    let q = st.soc.p(id);
    let cast = Cast::of(&q.genome);
    let mut l = PersonLook::reference(d.model().build.person(cast.size));
    l.outfit = if d.class().wears() { q.wear.clone() } else { Default::default() };
    l.droid = Some(std::sync::Arc::new(Figure::of(d, cast, d.charge)));
    serde_json::to_string(&l).unwrap_or_default()
}
