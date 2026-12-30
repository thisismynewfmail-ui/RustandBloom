//! What the page about having another one made asks of the world: what is offered at the desk for one in particular, and what it costs; the form;
//! what she says to it, if anybody asks her; and while it is being done, how far it has got, and what is on the wire.
//!
//! Nothing is decided here (`life/double.rs`). Whatever comes back as words is a whole sentence saying why not.

use crate::conv;
use crate::droids::part_dict;
use crate::world::BloomWorld;
use bloom_core::droid::{Limb, Lump, Seat};
use bloom_core::life::clockwork::span;
use bloom_core::life::double::{Copying, Form, Kind, Offer, Run};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::life::stage::Stage;
use godot::classes::ImageTexture;
use godot::prelude::*;

type Place = (u16, u16);

fn lot_of(l: Vector2i) -> Place {
    (l.x.max(0) as u16, l.y.max(0) as u16)
}
/// What of that kind is in one's own bag, and in which slot.
fn empty_heads(st: &Stage) -> Vec<(usize, Limb)> {
    st.soc.p(PLAYER).bag.slots.iter().enumerate().filter_map(|(i, s)| Some((i, s.as_ref()?.lump.as_deref()?.limb))).filter(|(_, l)| l.seat == Seat::Head && l.soul == 0 && !l.broken()).collect()
}
fn not(r: Result<(), String>) -> String {
    r.err().unwrap_or_default()
}

/// One of them, for whoever looks on: `no of copy kind name words t long waits stopped over hands`, both of them by name, `beads` in the order in which they go over
/// (`text ago feel vivid cut lost gone face`), and the five lines of the `form`. In a works: `way`, where she is as long as nothing has been begun; and `below`, as long as they have not come up again;
/// and `stays`, while they sit there and look at whoever has had it done, and wait for him to choose.
/// And what can be done there by whoever only stands by: `no_pad no_wire no_turn` say why not, and nothing if it can be (`copy_hand`). As long as nobody has begun with it: `why`.
fn shown(st: &Stage, c: &Copying, way: &str) -> VarDictionary {
    let s = &st.soc;
    let name = |i: Id| if i == 0 || i as usize >= s.people.len() { String::new() } else { s.p(i).name() };
    let beads: VarArray = c
        .beads
        .iter()
        .enumerate()
        .map(|(k, b)| {
            let ago = if b.when >= s.clock.t - 30.0 { "just now".to_string() } else { format!("{} ago", span(&s.clock, s.clock.t - b.when)) };
            vdict! { "text" => b.text.as_str(), "ago" => ago.as_str(), "feel" => b.feel, "vivid" => b.vivid, "cut" => b.cut, "lost" => b.lost, "gone" => k < c.gone as usize, "face" => b.face as i64 }.to_variant()
        })
        .collect();
    // (a station has a clock of its own, and somebody may have a hand on it who stands at its desk)
    let (t, long, stands) = s.copy_clock(c).map_or((c.t, c.long(), c.stopped), |k| (k.0, k.1, k.2 || c.stopped));
    let form: VarArray = s.as_filled_in(c).into_iter().map(|(a, b)| varray![a.as_str(), b.as_str()].to_variant()).collect();
    vdict! {
        "no" => c.no as i64, "of" => c.of() as i64, "copy" => c.copy as i64, "kind" => c.form.kind.id(), "name" => c.form.kind.name(), "words" => c.beat.words(s.p(c.of())).as_str(),
        "t" => t, "long" => long, "waits" => c.run == Run::Waits, "stopped" => stands, "over" => c.run == Run::Over, "opened" => c.opened > 0.0, "hands" => name(c.hands).as_str(),
        "first" => name(c.of()).as_str(), "second" => name(c.copy).as_str(), "beads" => &beads, "form" => &form, "way" => way, "below" => c.station, "stays" => c.stays > 0.0,
        "no_pad" => not(s.may_open_a_pad(c)).as_str(), "no_wire" => not(s.may_touch_the_wire(c)).as_str(), "no_turn" => not(s.may_have_them_turned(c)).as_str(), "pad" => c.pad, "turn" => c.turn, "why" => "",
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// What they would do with that one at the desk of such a house: a list of `kind name about price mint secs`, as it is and as it was; and `steps`, what one that is not to be finished costs, as far
    /// as each of the four notches. If there is another one of them already who was left in the middle of it: `rest`, who that is, and `rest_name rest_price`.
    #[func]
    fn copy_offers(&self, id: i64) -> VarArray {
        self.stage(|st| {
            if id <= PLAYER as i64 || id as usize >= st.soc.people.len() || !st.soc.p(id as Id).made() {
                return varray![];
            }
            let half = |o: &Offer| o.rest.map_or((0, String::new(), 0.0), |r| (r.0 as i64, st.soc.p(r.0).name(), r.1));
            st.copies_offered(id as Id).into_iter().map(|o| { let r = half(&o); vdict! { "kind" => o.kind.id(), "name" => o.name, "about" => o.about, "price" => o.price[0], "mint" => o.price[1], "steps" => &PackedFloat32Array::from(o.steps.as_slice()), "secs" => o.secs, "rest" => r.0, "rest_name" => r.1.as_str(), "rest_price" => r.2 }.to_variant() }).collect()
        })
        .unwrap_or_default()
    }
    /// Of whom one could have another one made in that house: whoever is with one, and whoever is one's own and stands about in it.
    #[func]
    fn copy_whom(&self, lot: Vector2i) -> PackedInt64Array {
        self.stage(|st| st.whom_to_copy(PLAYER, lot_of(lot)).into_iter().map(|i| i as i64).collect()).unwrap_or_default()
    }
    /// Heads that one has with one and nobody is in: each of them a `part`, which `slot` of the bag it is in, and the `price` for putting that one into it a second time.
    #[func]
    fn copy_heads(&self, id: i64) -> VarArray {
        let of = id.max(0) as Id;
        self.stage(|st| {
            let price = |l: Limb| st.soc.copy_price(&Form { of, kind: Kind::Other, into: Some(l), ..Form::default() });
            empty_heads(st).into_iter().map(|(i, l)| vdict! { "slot" => i as i64, "part" => &part_dict(Lump::from(l)), "price" => price(l) }.to_variant()).collect()
        })
        .unwrap_or_default()
    }
    /// The form is signed, and paid for: `no`, or why nothing comes of it (`word`). `o` has `id kind`, and `mint told asked notch` as they have been filled in (`told`: 1 yes, 0 no, -1 not
    /// required); and `rest`, if somebody is only to have what is still missing (`copy_offers`), and `into`, if they are to have a head that one has brought (`copy_heads`: the slot).
    #[func]
    fn copy_sign(&self, lot: Vector2i, o: VarDictionary) -> VarDictionary {
        let int = |k: &str, not: i64| o.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(not);
        let yes = |k: &str| o.get(k).and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false);
        let kind = o.get("kind").and_then(|v| v.try_to::<GString>().ok()).and_then(|k| Kind::by_id(&k.to_string())).unwrap_or_default();
        let id = int("id", 0).max(0) as Id;
        let form = Form { of: id, kind, mint: yes("mint"), told: match int("told", -1) { 0 => Some(false), 1 => Some(true), _ => None }, asked: yes("asked"), notch: int("notch", 3).clamp(1, 4) as u8, rest: int("rest", 0).max(0) as Id, ..Form::default() };
        let slot = int("into", -1);
        match self.stage(|st| {
            let into = empty_heads(st).into_iter().find(|h| h.0 as i64 == slot).map(|h| h.1).filter(|_| kind == Kind::Other);
            st.orders_a_copy(PLAYER, lot_of(lot), Form { into, ..form })
        }) {
            Some(Ok(no)) => vdict! { "word" => "", "no" => no as i64 },
            Some(Err(e)) => vdict! { "word" => e.as_str(), "no" => 0 },
            None => vdict! { "word" => "There is no world to do that in.", "no" => 0 },
        }
    }
    /// Somebody asks her whether she would have it done. What she says; nothing, if there is nobody in to ask.
    #[func]
    fn copy_ask(&self, id: i64) -> GString {
        self.stage(|st| if id <= PLAYER as i64 || id as usize >= st.soc.people.len() { None } else { st.soc.asks_her_first(PLAYER, id as Id) }).flatten().map_or(GString::new(), |a| GString::from(&a.1))
    }
    /// Those that are under way in that house and are one's own, the last one first (`shown`).
    #[func]
    fn copy_state(&self, lot: Vector2i) -> VarArray {
        let l = lot_of(lot);
        self.stage(|st| {
            // (what is under way first; and those that are over last)
            let (over, begun): (Vec<&Copying>, Vec<&Copying>) = st.soc.works.copies.iter().rev().filter(|c| c.lot == l && c.who == PLAYER).partition(|c| c.run == Run::Over);
            let on: Vec<VarDictionary> = st.soc.copies_on_the_way(l, PLAYER).into_iter().map(|(form, coins, at)| shown(st, &Copying { lot: l, who: PLAYER, coins, form, station: true, ..Copying::default() }, &at)).collect();
            let all = |v: Vec<&Copying>| v.into_iter().map(|c| (c.no, shown(st, c, ""))).collect::<Vec<_>>();
            let (begun, over) = (all(begun), all(over));
            let begun = begun.into_iter().map(|(no, mut d)| { d.set("why", st.soc.why_it_waits(no).unwrap_or_default().as_str()); d });
            begun.chain(on).chain(over.into_iter().map(|o| o.1)).map(|d| d.to_variant()).collect()
        })
        .unwrap_or_default()
    }
    /// How much there is to be seen of whoever is being made just now, in a works that is near: how many `pieces`, how many of them at `home`, how much `paint` (0 .. 5), and whether it is they themselves by
    /// now (`theirs`). Nothing: nobody is.
    #[func]
    fn works_second(&self, lot: Vector2i) -> VarDictionary {
        self.works.second(lot_of(lot)).map_or(VarDictionary::new(), |q| vdict! { "pieces" => q.0 as i64, "home" => q.1 as i64, "paint" => q.2, "theirs" => q.3 })
    }
    /// Those in that town of whom there is to be another one, and it is nothing of one's own: the same as in `copy_state`, and `who` has it done, by their `called` and by what they are, and in which house (`where`).
    #[func]
    fn copies_about(&self, town: i64) -> VarArray {
        self.stage(|st| {
            let s = &st.soc;
            let named = |c: &Copying, way: &str| {
                let mut d = shown(st, c, way);
                let q = s.people.get(c.who as usize).filter(|_| c.who != 0);
                d.set("who", c.who as i64);
                d.set("called", q.map_or("the house".to_string(), |q| q.name()).as_str());
                d.set("where", s.lots.get(&c.lot).map_or("", |f| f.name.as_str()));
                d.to_variant()
            };
            let mut v: Vec<Variant> = s.works.copies.iter().rev().filter(|c| c.lot.0 as i64 == town && c.who != PLAYER).map(|c| named(c, "")).collect();
            for l in s.works.mills.all.iter().map(|m| m.0).filter(|l| l.0 as i64 == town) {
                v.extend(s.all_on_the_way(l).into_iter().filter(|x| x.0 != PLAYER).map(|(who, form, coins, at)| named(&Copying { lot: l, who, coins, form, station: true, ..Copying::default() }, &at)));
            }
            v.into_iter().collect()
        })
        .unwrap_or_default()
    }
    /// The lever. Everything stands still, and she is awake; or it goes on.
    #[func]
    fn copy_lever(&self, no: i64, stop: bool) {
        self.stage(|st| st.stops_the_copyist(no.max(0) as u32, stop));
    }
    /// Whoever stands by has a hand free: `pad`, one of the pads that hold her face is opened, and she need not look; `wire`, a finger on it while there is something on it; `turn`, when it is
    /// over the table goes round once more in the dark. What comes of it, or why nothing does (`word`), and whether it was done (`done`).
    #[func]
    fn copy_hand(&self, no: i64, what: GString) -> VarDictionary {
        let no = no.max(0) as u32;
        let r = self.stage(|st| match what.to_string().as_str() {
            "pad" => st.soc.a_pad_is_opened(no, PLAYER),
            "wire" => st.soc.the_wire_is_touched(no, PLAYER),
            "turn" => st.soc.wants_them_turned(no),
            _ => Err("There is nothing there of that name.".into()),
        });
        let (done, word) = match r { Some(Ok(t)) => (true, t), Some(Err(e)) => (false, e), None => (false, "There is no world to do that in.".into()) };
        vdict! { "done" => done, "word" => word.as_str() }
    }
    /// The face that is on the pane while the `k`-th bead is in the gate. Nothing, if it is about nobody.
    #[func]
    fn copy_face(&self, no: i64, k: i64) -> Option<Gd<ImageTexture>> {
        self.stage(|st| st.face_on_the_bead(no.max(0) as u32, k.max(0) as usize)).flatten().map(|c| conv::texture(&c, false))
    }
}
