//! What the page about having another one made asks of the world: what is offered at the desk for one in particular, and what it costs; the form;
//! what she says to it, if anybody asks her; and while it is being done, how far it has got, and what is on the wire.
//!
//! Nothing is decided here (`life/double.rs`). Whatever comes back as words is a whole sentence saying why not.

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::life::clockwork::span;
use bloom_core::life::double::{Copying, Form, Kind, Run};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::life::stage::Stage;
use godot::classes::ImageTexture;
use godot::prelude::*;

type Place = (u16, u16);

fn lot_of(l: Vector2i) -> Place {
    (l.x.max(0) as u16, l.y.max(0) as u16)
}

/// One of them, for whoever looks on: `no of copy kind name words t long waits stopped over hands`, both of them by name, `beads` in the order in which they go over
/// (`text ago feel vivid cut lost gone face`), and the five lines of the `form`. In a works: `way`, where she is as long as nothing has been begun; and `below`, as long as they have not come up again.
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
    let form: VarArray = s.as_filled_in(c).into_iter().map(|(a, b)| varray![a.as_str(), b.as_str()].to_variant()).collect();
    vdict! {
        "no" => c.no as i64, "of" => c.of() as i64, "copy" => c.copy as i64, "kind" => c.form.kind.id(), "name" => c.form.kind.name(), "words" => c.beat.words(s.p(c.of())).as_str(),
        "t" => c.t, "long" => c.long(), "waits" => c.run == Run::Waits, "stopped" => c.stopped, "over" => c.run == Run::Over, "opened" => c.opened > 0.0, "hands" => name(c.hands).as_str(),
        "first" => name(c.of()).as_str(), "second" => name(c.copy).as_str(), "beads" => &beads, "form" => &form, "way" => way, "below" => c.station,
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// What they would do with that one at the desk of such a house: a list of `kind name about price mint secs`, as it is and as it was.
    #[func]
    fn copy_offers(&self, id: i64) -> VarArray {
        self.stage(|st| {
            if id <= PLAYER as i64 || id as usize >= st.soc.people.len() || !st.soc.p(id as Id).made() {
                return varray![];
            }
            st.copies_offered(id as Id).into_iter().map(|o| vdict! { "kind" => o.kind.id(), "name" => o.name, "about" => o.about, "price" => o.price[0], "mint" => o.price[1], "secs" => o.secs }.to_variant()).collect()
        })
        .unwrap_or_default()
    }
    /// The form is signed, and paid for: `no`, or why nothing comes of it (`word`). `o` has `id kind`, and `mint told asked notch` as they have been filled in (`told`: 1 yes, 0 no, -1 not
    /// required).
    #[func]
    fn copy_sign(&self, lot: Vector2i, o: VarDictionary) -> VarDictionary {
        let int = |k: &str, not: i64| o.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(not);
        let yes = |k: &str| o.get(k).and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false);
        let kind = o.get("kind").and_then(|v| v.try_to::<GString>().ok()).and_then(|k| Kind::by_id(&k.to_string())).unwrap_or_default();
        let id = int("id", 0).max(0) as Id;
        let form = Form { of: id, kind, mint: yes("mint"), told: match int("told", -1) { 0 => Some(false), 1 => Some(true), _ => None }, asked: yes("asked"), notch: int("notch", 3).clamp(1, 4) as u8, ..Form::default() };
        match self.stage(|st| st.orders_a_copy(PLAYER, lot_of(lot), form)) {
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
            let begun: Vec<VarDictionary> = st.soc.works.copies.iter().rev().filter(|c| c.lot == l && c.who == PLAYER).map(|c| shown(st, c, "")).collect();
            let on = st.soc.copies_on_the_way(l, PLAYER).into_iter().map(|(form, coins, at)| shown(st, &Copying { lot: l, who: PLAYER, coins, form, station: true, ..Copying::default() }, &at));
            begun.into_iter().chain(on).map(|d| d.to_variant()).collect()
        })
        .unwrap_or_default()
    }
    /// The lever. Everything stands still, and she is awake; or it goes on.
    #[func]
    fn copy_lever(&self, no: i64, stop: bool) {
        self.stage(|st| st.stops_the_copyist(no.max(0) as u32, stop));
    }
    /// The face that is on the pane while the `k`-th bead is in the gate. Nothing, if it is about nobody.
    #[func]
    fn copy_face(&self, no: i64, k: i64) -> Option<Gd<ImageTexture>> {
        self.stage(|st| st.face_on_the_bead(no.max(0) as u32, k.max(0) as usize)).flatten().map(|c| conv::texture(&c, false))
    }
}
