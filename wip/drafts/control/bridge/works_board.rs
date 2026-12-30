//! What the page of the master desk asks of the world (`godot/scripts/ui/works_control.gd`, `works_eye.gd`), in the cabin over the middle of the hall of a great works.
//!
//! Nothing is decided here (`life/mill/control.rs`), and where everything lies on the glass stands in `life/mill/board.rs`. What the page asks for over and over, as long as it is open, never waits for the simulation: if that is
//! busy just then nothing comes back, and the page goes on with what it had ([`BloomWorld::glance`]). What somebody does there is done at once, and says in a whole sentence why not.
//!
//! A house is named by its lot, `Vector2i(town, lot)`; a station as the plan has it (`bloom_mill::plan_great`); somebody by the number of their docket.

use crate::conv;
use crate::droids::{lot_of, said};
use crate::works_pages::{caller, desk};
use crate::world::BloomWorld;
use bloom_core::life::mill::board::{drawing, Board, Drawing, HUB, RIM, TUBE};
use bloom_core::life::mill::control::{Does, BY_WEIGHT};
use bloom_core::life::mill::wall::Sort;
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::life::stage::Stage;
use bloom_mill::flow::circuit;
use bloom_mill::plan;
use bloom_mill::station::{self, control};
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::cell::RefCell;

type Place = (u16, u16);
const NOWHERE: &str = "There is no world to do that in.";

thread_local! {
    /// Where everybody was on the glass when it was asked for last, by their dockets: from there they glide to where they are now.
    static WAS: RefCell<(Place, FxHashMap<u32, [f32; 2]>)> = RefCell::new(((u16::MAX, 0), FxHashMap::default()));
}
/// How large somebody is on the glass, by what they are; and how bright.
fn size(s: Sort) -> (f32, f32) {
    match s { Sort::Empty => (1.5, 0.30), Sort::Awake => (4.4, 1.0), Sort::Off => (2.9, 0.62), Sort::Part => (1.9, 0.55), Sort::Cube => (2.7, 0.80), Sort::Metal => (2.0, 0.70) }
}
/// Sixteen numbers for each of them, as a `MultiMesh` in two dimensions with colours and a word of its own wants them: how large and where; how bright; and how far they have come since the last time (as many times their own size as
/// that is), what they are, and a number by which each flickers in its own time.
fn heap(l: Place, b: &Board) -> PackedFloat32Array {
    WAS.with_borrow_mut(|was| {
        if was.0 != l { *was = (l, FxHashMap::default()); }
        let mut out = vec![0.0f32; b.points.len() * 16];
        let mut now = FxHashMap::with_capacity_and_hasher(b.points.len(), Default::default());
        for (p, v) in b.points.iter().zip(out.chunks_exact_mut(16)) {
            let (r, k) = size(p.sort);
            let from = was.1.get(&p.tok).copied().filter(|q| (q[0] - p.at[0]).hypot(q[1] - p.at[1]) < 46.0).unwrap_or(p.at);
            v.copy_from_slice(&[r, 0.0, 0.0, p.at[0], 0.0, r, 0.0, p.at[1], k, k, k, 1.0, (from[0] - p.at[0]) / r, (from[1] - p.at[1]) / r, p.sort as u8 as f32, (p.tok % 977) as f32 / 977.0]);
            now.insert(p.tok, p.at);
        }
        was.1 = now;
        PackedFloat32Array::from(out)
    })
}
fn plan_of(d: &Drawing, house: u8) -> VarDictionary {
    let boxes: VarArray = d.boxes.iter().map(|b| {
        let make = station::by_id(bloom_mill::plan_great::make_of(b.id));
        let options: PackedStringArray = make.map_or(vec![], |m| m.options.iter().map(|o| GString::from(o.name)).collect::<Vec<_>>()).into();
        vdict! {
            "id" => b.id, "name" => b.name, "address" => b.address.as_str(), "floor" => b.floor as i64, "floor_name" => plan::floor_name(b.floor), "rect" => Rect2::new(Vector2::new(b.at[0], b.at[1]), Vector2::new(b.at[2], b.at[3])),
            "wall" => b.hole.map_or(-1, |h| (h / 56) as i64), "works" => b.works, "main" => b.circuit as i64, "gang" => b.gang.map_or(-1, |g| g as i64), "options" => &options,
            // (can one say how much is to go in at once?)
            "by_weight" => make.is_some_and(|m| BY_WEIGHT.contains(&m.id)),
        }.to_variant()
    }).collect();
    let lines: VarArray = d.lines.iter().map(|l| {
        let bits: VarArray = l.bits.iter().map(|b| b.iter().map(|p| Vector2::new(p[0], p[1])).collect::<PackedVector2Array>().to_variant()).collect();
        vdict! { "id" => l.id.as_str(), "kind" => l.kind.as_str(), "ring" => l.ring.map_or(-1, |r| r as i64), "bits" => &bits }.to_variant()
    }).collect();
    let storeys: VarArray = d.storeys.iter().map(|s| vdict! { "floor" => s.0 as i64, "name" => s.1, "y" => s.2 }.to_variant()).collect();
    let gangs: PackedStringArray = control::GANGS.iter().map(|g| GString::from(*g)).collect::<Vec<_>>().into();
    let gang_names: PackedStringArray = control::GANGS.iter().map(|g| GString::from(&bloom_core::life::mill::control::gang_name(g))).collect::<Vec<_>>().into();
    let mains: PackedStringArray = circuit::NAMES.iter().map(|n| GString::from(*n)).collect::<Vec<_>>().into();
    vdict! {
        "house" => plan::look(house) as i64, "size" => Vector2::new(TUBE[0], TUBE[1]), "boxes" => &boxes, "lines" => &lines, "storeys" => &storeys, "gangs" => &gangs, "gang_names" => &gang_names, "mains" => &mains,
        "hub" => Vector2::new(HUB[0], HUB[1]), "rim" => Vector2::new(RIM[0], RIM[1]),
    }
}
/// One of the two who sit in it.
fn whoever(st: &Stage, id: Id) -> VarDictionary {
    if id == 0 { return VarDictionary::new(); }
    let q = st.soc.p(id);
    vdict! { "id" => id as i64, "name" => q.given.as_str(), "on" => q.alive() && q.wakeful(), "in_sight" => st.get(id).is_some(), "say" => st.says_at_the_desk(id).0.as_str() }
}
fn board(st: &Stage, l: Place, b: &Board) -> VarDictionary {
    let spots: PackedVector2Array = b.points.iter().map(|p| Vector2::new(p.at[0], p.at[1])).collect();
    let toks: PackedInt32Array = b.points.iter().map(|p| p.tok as i32).collect::<Vec<_>>().into();
    let sorts: PackedByteArray = b.points.iter().map(|p| p.sort as u8).collect::<Vec<_>>().into();
    // (seven numbers to each station: its lamp, who is in it and whether they are awake, what is being done, tenths of seconds until that is over, how many come, how many are kept)
    let stands: PackedInt32Array = b.stands.iter().flat_map(|s| [s.lamp as u8 as i32, s.within as i32, s.on as i32, s.option.map_or(-1, |o| o as i32), (s.left * 10.0) as i32, s.waits as i32, s.kept as i32]).collect::<Vec<_>>().into();
    // (and six to each row and road: is it held, does it move, how soon does it go, how long has it been due, and what it waits for)
    let goes: PackedFloat32Array = b.goes.iter().flat_map(|g| [g.held as u8 as f32, g.moves as u8 as f32, g.next, g.late, g.why as f32, g.what as f32]).collect::<Vec<_>>().into();
    let wheels: VarArray = b.wheels.iter().map(|w| vdict! { "held" => w.0, "hooks" => &w.1.iter().map(|t| *t as i32).collect::<PackedInt32Array>() }.to_variant()).collect();
    let rings: VarArray = b.rings.iter().map(|r| vdict! { "id" => r.0, "name" => bloom_core::life::mill::control::ring_name(r.0), "held" => r.1 }.to_variant()).collect();
    let now = &st.soc.clock;
    let lines: VarArray = b.lines.iter().map(|t| {
        let m = t.at.rem_euclid(1440.0) as u32;
        let who = match t.by { 0 => "HOUSE".to_string(), PLAYER => "YOU".into(), i => st.soc.p(i).given.to_uppercase() };
        vdict! { "hour" => format!("{:02}:{:02}", m / 60, m % 60).as_str(), "who" => who.as_str(), "words" => t.words.as_str(), "sort" => t.does.id(), "yours" => t.by == PLAYER }.to_variant()
    }).collect();
    let read: PackedStringArray = b.read.iter().map(GString::from).collect::<Vec<_>>().into();
    let mine = Does::ALL.iter().filter_map(|d| b.done.iter().find(|c| c.0 == *d)).map(|c| c.1).sum::<u32>();
    let mut d = vdict! {
        "heap" => &heap(l, b), "spots" => &spots, "toks" => &toks, "sorts" => &sorts, "stands" => &stands, "goes" => &goes, "wheels" => &wheels, "rings" => &rings,
        "held" => &b.held.iter().map(|w| *w as i32).collect::<PackedInt32Array>(), "still" => &b.still.iter().map(|f| *f as i32).collect::<PackedInt32Array>(),
        "brake" => b.brake, "dark" => b.dark, "power" => b.power as i64, "beat" => b.beat as i64, "wheel" => b.wheel, "into" => b.into,
        "due" => b.due[0], "done" => b.due[1], "dial" => b.dial as i64, "anew" => b.anew as i64,
    };
    d.extend_dictionary(&vdict! { "him" => &whoever(st, b.him), "her" => &whoever(st, b.her), "typed" => b.typed as i64, "lines" => &lines, "read" => &read, "count" => mine as i64, "clock" => now.clock().as_str(), "there" => st.is_at_the_master_desk(l) || st.creative }, true);
    d
}
fn answer(r: Option<Result<String, String>>) -> VarDictionary {
    match r {
        Some(Ok(s)) => vdict! { "word" => "", "said" => s.as_str() },
        Some(Err(e)) => vdict! { "word" => e.as_str(), "said" => "" },
        None => vdict! { "word" => NOWHERE, "said" => "" },
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// The drawing on the great tube, once for each house: `size`; the `boxes` (`id name address floor floor_name rect wall works main gang options`, in the order of the plan), the `lines` (`id kind ring bits`), the `storeys`
    /// (`floor name y`), what the rows and roads are called (`gangs`, `gang_names`), and the `mains`; where the two wheels are (`hub`, `rim`). Nothing, for a house that has no such desk.
    #[func]
    fn works_drawing(&self, lot: Vector2i) -> VarDictionary {
        let Some(house) = self.stage(|st| st.soc.works.mills.at(lot_of(lot)).map(|m| m.house)).flatten().filter(|n| plan::is_great(*n)) else { return VarDictionary::new() };
        plan_of(drawing(house), house)
    }
    /// All that moves on it, and how everything stands: `heap` (for the picture), `spots toks sorts` (for the hand), `stands` (seven to a station), `goes` (six to a row), `wheels rings held still brake dark power beat wheel into due done dial
    /// anew him her typed lines read count clock there`. `seen`: how many lines of the paper have been read already. Nothing at all, if the world is busy just now: then what was there before is good enough.
    #[func]
    fn works_board(&self, lot: Vector2i, seen: i64) -> VarDictionary {
        let l = lot_of(lot);
        self.glance(|st| st.soc.on_the_glass(l, seen.max(0) as u32).map(|b| board(st, l, &b))).flatten().unwrap_or_default()
    }
    /// Somebody stands at that page, or has gone from it: as long as they do he keeps his own hand off it.
    #[func]
    fn works_sits(&self, lot: Vector2i, on: bool) {
        self.stage(|st| st.is_at_the_page_up_there(lot_of(lot), on));
    }
    /// Somebody on the glass who has been picked out, as on every desk (`id name lot letter means state on what in_sight say` and so on), and `words` about where they are, `place` in the world, the station they are `at` and the one they
    /// are `called` to; and `goals`, where they could be sent (`id name about why`).
    /// Nothing, if the world is busy just now; and `gone`, if they are not in the house any more.
    #[func]
    fn works_point(&self, lot: Vector2i, tok: i64) -> VarDictionary {
        let (l, tok) = (lot_of(lot), tok.max(0) as u32);
        self.glance(|st| {
            let Some(s) = st.who_is_that_point(l, tok) else { return vdict! { "gone" => true } };
            let goals: VarArray = st.whereto_from_the_desk(l, tok).iter().map(|g| vdict! { "id" => g.to, "name" => g.name.as_str(), "about" => g.about.as_str(), "why" => g.why.as_deref().unwrap_or("") }.to_variant()).collect();
            let mut d = caller(st, &s.caller);
            let say = if s.caller.who != 0 { st.says_at_the_desk(s.caller.who).0 } else { String::new() };
            d.extend_dictionary(&vdict! { "tok" => tok as i64, "words" => s.words.as_str(), "at" => s.at, "called" => s.called, "place" => s.place.map_or(Vector3::ZERO, conv::v3), "somebody" => s.somebody, "say" => say.as_str(), "goals" => &goals }, true);
            d
        })
        .unwrap_or_default()
    }

    /// The desk of a station, as whoever stands before it has it (`works_desk`); but nothing at all, if the world is busy just now.
    #[func]
    fn works_station(&self, lot: Vector2i, st: GString) -> VarDictionary {
        let l = lot_of(lot);
        self.glance(|s| s.desk_there(l, &st.to_string()).map(|q| desk(s, &q))).flatten().unwrap_or_default()
    }
    /// Its lever, pulled from up there: which, how slowly, and how much at once (below nought: as it comes). What came of it: "", or why not.
    #[func]
    fn works_pulls(&self, lot: Vector2i, st: GString, option: GString, slow: f64, much: f64) -> GString {
        let l = lot_of(lot);
        said(self.stage(|s| s.pulls_as_much(l, &st.to_string(), &option.to_string(), slow as f32, (much >= 0.0).then_some(much as f32))))
    }
    /// Where the eye would have to stand to go along with whoever has that number, `from`, `to`; nothing, if they are not to be seen, or the world is busy.
    #[func]
    fn works_along(&self, lot: Vector2i, no: i64) -> VarDictionary {
        if no <= 0 { return VarDictionary::new(); }
        self.glance(|st| st.follows_there(lot_of(lot), no as u32).filter(|f| f.there).map(|f| vdict! { "from" => conv::v3(f.from), "to" => conv::v3(f.to) })).flatten().unwrap_or_default()
    }

    // ------------------------------------------------------------- what is done from there

    /// Somebody is sent somewhere: `to` is one of the `goals`. `word`, or what is `said` about it.
    #[func]
    fn works_send(&self, lot: Vector2i, tok: i64, to: GString) -> VarDictionary {
        answer(self.stage(|st| st.sends_from_the_desk(lot_of(lot), tok.max(0) as u32, &to.to_string())))
    }
    /// Somebody is let go: up by the express, and out; and somebody else goes down in their place.
    #[func]
    fn works_free(&self, lot: Vector2i, tok: i64) -> VarDictionary {
        answer(self.stage(|st| st.lets_go_from_the_desk(lot_of(lot), tok.max(0) as u32)))
    }
    /// A row, a road, a wheel, a ring, a way or the `brake` is held, or goes on.
    #[func]
    fn works_gang(&self, lot: Vector2i, what: GString, hold: bool) -> GString {
        said(self.stage(|st| st.holds_from_the_desk(lot_of(lot), &what.to_string(), hold)))
    }
    #[func]
    fn works_all(&self, lot: Vector2i, stop: bool) -> GString {
        said(self.stage(|st| st.stops_everything(lot_of(lot), stop)))
    }
    #[func]
    fn works_dark(&self, lot: Vector2i, dark: bool) -> GString {
        said(self.stage(|st| st.blacks_out(lot_of(lot), dark)))
    }
    /// The wheel of the beat, 0 as fast as it goes .. 1 as slowly.
    #[func]
    fn works_beat(&self, lot: Vector2i, v: f32) -> GString {
        said(self.stage(|st| st.turns_the_beat(lot_of(lot), v)))
    }
    /// One of the mains, from up there.
    #[func]
    fn works_current(&self, lot: Vector2i, n: i64, off: bool) -> GString {
        said(self.stage(|st| st.throws_a_main_up_there(lot_of(lot), n.clamp(0, 255) as u8, off)))
    }
    /// The Pointsman's two dials: so many hang on the wheels before somebody is called who has not hung there for long; and how often something is made of whoever nobody buys. Below nought it stays as it is.
    #[func]
    fn works_pointsman(&self, lot: Vector2i, hang: i64, anew: i64) -> GString {
        let of = |v: i64| (v >= 0).then_some(v.min(255) as u8);
        said(self.stage(|st| st.sets_the_dials_up_there(lot_of(lot), of(hang), of(anew))))
    }
    /// One looks at a station through whoever runs it: that is only written down.
    #[func]
    fn works_look(&self, lot: Vector2i, st: GString) -> GString {
        said(self.stage(|s| s.looks_from_the_desk(lot_of(lot), &st.to_string())))
    }
    /// What she has written is torn off, and in one's bag.
    #[func]
    fn works_tear(&self, lot: Vector2i) -> GString {
        said(self.stage(|st| st.tears_off_the_paper(lot_of(lot))))
    }
    /// Where the eye goes for a station: `who` runs it and is looked out of, their `name`, the end of their neck in the world (`at`, for when their face is not to be seen yet) and what they look at (`to`); do they look `away`, and
    /// what they say to that (`words`). A station that nobody runs is looked at from the lamp over its desk.
    #[func]
    fn works_lens(&self, lot: Vector2i, st: GString) -> VarDictionary {
        let id = st.to_string();
        self.stage(|s| s.lens_of(lot_of(lot), &id).map(|q| vdict! {
            "who" => q.who as i64, "name" => q.name.as_str(), "at" => conv::v3(q.at), "to" => conv::v3(q.to), "away" => conv::v3(q.away), "looks_away" => q.looks_away, "words" => q.words.as_str(), "make" => q.make,
        })).flatten().unwrap_or_default()
    }
}
#[godot_api(secondary)]
impl BloomWorld {
    /// What has been picked out on the tube is picked out down there as well, by the lamp on the roof of the cabin: a station (`st`), or somebody (`tok`, by their docket); neither, and it goes out.
    #[func]
    fn works_watch(&mut self, lot: Vector2i, st: GString, tok: i64) {
        use crate::works_beam::Picked;
        let (l, id) = (lot_of(lot), st.to_string());
        let what = if tok > 0 { Some(Picked::Whom(tok as u32)) } else { bloom_mill::plan::posts(2).iter().position(|p| p.id == id).map(|s| Picked::Station(s as _)) };
        self.works.picked = what.map(|w| (l, w));
    }
    /// Everybody who is in the house and is somebody, for the list beside the tube: `tok lot name on words`, whoever is awake first. Nothing, if the world is busy just now.
    #[func]
    fn works_everybody(&self, lot: Vector2i) -> VarArray {
        let l = lot_of(lot);
        self.glance(|st| st.soc.everybody_there(l).iter().map(|q| vdict! { "tok" => q.0 as i64, "lot" => q.1 as i64, "name" => q.2.as_str(), "on" => q.3, "words" => q.4 }.to_variant()).collect::<VarArray>()).unwrap_or_default()
    }
}
