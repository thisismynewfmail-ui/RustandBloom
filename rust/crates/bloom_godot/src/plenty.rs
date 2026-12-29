//! Everything there is, on the first page of the bag in creative mode: what lies there, its picture, and having it.
//!
//! What is sorted where, and how many ways there are for a thing to be, is said in `bloom_core::life::plenty`. Whatever a page has been
//! shown is written down here with a number ([`note`]), and it is that very one that somebody has who takes it.

use crate::play::stack_dict;
use crate::world::BloomWorld;
use bloom_core::life::item::{Stack, CUT_FLOWER, FLOWER_SEED};
use bloom_core::life::person::PLAYER;
use bloom_core::life::plenty::{self, Ask, Of, Row};
use godot::classes::ImageTexture;
use godot::prelude::*;
use parking_lot::Mutex;
use rustc_hash::{FxHashMap, FxHasher};
use std::hash::{Hash, Hasher};

/// What has been laid out lately, by a number, and what was before that; with what a flower looks like, which only its world knows.
type Laid = FxHashMap<u64, (Stack, u32)>;
static LAID: Mutex<Option<[Laid; 2]>> = Mutex::new(None);
const MOST_LAID: usize = 2000;

/// Write a thing down before it is shown. Two with the same number are the same in every way.
fn note(s: &Stack, bloom: u32) -> i64 {
    let mut h = FxHasher::default();
    (s.id, s.q, s.data, s.make, s.piece, s.cut, bloom).hash(&mut h);
    (s.lump.as_deref(), &s.text).hash(&mut h);
    if let Some(g) = &s.wear {
        ([g.a.0, g.a.1, g.a.2, g.b.0, g.b.1, g.b.2, g.pat as u8, g.quality], g.def, g.seed).hash(&mut h);
    }
    let k = h.finish() | 1;
    let mut l = LAID.lock();
    let [new, old] = l.get_or_insert_with(Default::default);
    if !new.contains_key(&k) {
        if new.len() >= MOST_LAID {
            *old = std::mem::take(new);
        }
        new.insert(k, (s.clone(), bloom));
    }
    k as i64
}
fn seen(laid: i64) -> Option<(Stack, u32)> {
    let mut l = LAID.lock();
    let ([new, old], k) = (l.as_mut()?, laid as u64);
    if let Some(s) = new.get(&k) {
        return Some(s.clone());
    }
    let s = old.get(&k)?.clone();
    new.insert(k, s.clone());
    Some(s)
}

fn ask_of(o: &VarDictionary) -> Ask {
    let v: PackedInt32Array = o.get("ask").and_then(|v| v.try_to().ok()).unwrap_or_default();
    (0..4).fold(Ask::default(), |a, k| a.with(k, v.get(k).unwrap_or(0).max(0) as u32))
}
fn asked(a: &Ask) -> PackedInt32Array {
    (0..4).map(|k| a.get(k) as i32).collect()
}
/// As a slot would show it, and by which number it is to be had.
fn thing(s: &Stack, bloom: u32) -> VarDictionary {
    let mut d = stack_dict(s);
    d.set("laid", note(s, bloom));
    d
}
/// What stands on a page for whatever is behind it.
fn place(at: (usize, usize), row: &Row, ask: &Ask, home: u8) -> Option<VarDictionary> {
    // (as it stands there, unless one has asked for something in particular)
    let s = if *ask == Ask::default() { row.sample(home) } else { row.one(ask, home, false, row.dice(ask))? };
    let mut d = thing(&s, 0);
    d.extend_dictionary(&vdict! { "sort" => at.0 as i64, "row" => at.1 as i64, "ask" => &asked(ask), "called" => row.called(ask).as_str() }, true);
    if row.deep(ask) {
        d.set("deep", row.says().as_str());
    }
    Some(d)
}

#[godot_api(secondary)]
impl BloomWorld {
    /// The pages with everything there is: each `name sign says`, and how many places there are on it, `n`.
    #[func]
    fn plenty_sorts() -> VarArray {
        plenty::sorts().iter().map(|s| vdict! { "name" => s.name, "sign" => s.sign, "says" => s.says, "n" => s.rows.len() as i64 }.to_variant()).collect()
    }
    /// What lies there. `o` says where: `sort`, for a whole page; with `row`, for what is behind one place on it, as far as `ask` says (four numbers: `plenty::Ask`)
    /// and as the dice of `seed` fall; or `find`, for whatever goes by some words.
    ///
    /// `things` are all of them as a slot would show them, with `laid`, the number it is to be had by. One that only stands for others has `deep`, how many
    /// there are behind it, in words, and `sort`, `row` and `ask`, to look behind it with. Of a single place there is `name`, and in `says` how many there are; `ask`, as much of it as can be had; and `lists`
    /// to choose from, each `at any of`: which of the four numbers it is, what stands there for nought, and pairs of a number and a word.
    #[func]
    fn plenty_laid(&self, o: VarDictionary) -> VarDictionary {
        let n = |k: &str| o.get(k).and_then(|v| v.try_to::<i64>().ok());
        let home = self.stage(|st| st.soc.p(PLAYER).culture).unwrap_or(0);
        if let Some(w) = o.get("find").and_then(|v| v.try_to::<GString>().ok()) {
            let v: VarArray = plenty::find(&w.to_string()).iter().filter_map(|f| place((f.sort, f.row), &plenty::sorts()[f.sort].rows[f.row], &f.ask, home)).map(|d| d.to_variant()).collect();
            return vdict! { "things" => &v };
        }
        let at = n("sort").unwrap_or(0).max(0) as usize;
        let Some(sort) = plenty::sorts().get(at) else { return VarDictionary::new() };
        let Some(k) = n("row").filter(|k| *k >= 0).map(|k| k as usize) else {
            let v: VarArray = sort.rows.iter().enumerate().filter_map(|(k, r)| place((at, k), r, &Ask::default(), home)).map(|d| d.to_variant()).collect();
            return vdict! { "things" => &v };
        };
        let Some(row) = sort.rows.get(k) else { return VarDictionary::new() };
        let a = row.settle(&ask_of(&o));
        let flowers = match &row.of {
            // (which there are is known to nobody but the gardeners of this world)
            Of::Kinds(v) if matches!(v[..], [FLOWER_SEED] | [CUT_FLOWER]) => self.stage(|st| plenty::strains(&st.soc, v[0]).into_iter().map(|s| { let look = st.soc.strain(s.data).map_or(0, |x| x.look); (s, look) }).collect::<Vec<_>>()).unwrap_or_default(),
            _ => vec![],
        };
        let v: VarArray = if flowers.is_empty() { row.rack(&a, home, n("seed").unwrap_or(0) as u64).iter().map(|s| thing(s, 0).to_variant()).collect() } else { flowers.iter().map(|(s, look)| thing(s, *look).to_variant()).collect() };
        let lists: VarArray = row.choices(&a).iter().filter(|_| !row.plain()).map(|c| {
            let of: VarArray = c.of.iter().map(|(n, w)| varray![*n as i64, w.as_str()].to_variant()).collect();
            vdict! { "at" => c.at as i64, "any" => c.any, "of" => &of }.to_variant()
        }).collect();
        vdict! { "things" => &v, "name" => row.name.as_str(), "says" => row.says().as_str(), "ask" => &asked(&a), "lists" => &lists, "alike" => row.rack(&a, home, 1) == row.rack(&a, home, 2) }
    }
    /// The picture of something that lies there, `px` across: nothing, for as long as it takes to draw.
    #[func]
    fn plenty_icon(laid: i64, px: i32) -> Option<Gd<ImageTexture>> {
        let (s, bloom) = seen(laid)?;
        crate::cards::likeness(laid as u64, s, bloom, px)
    }
    /// One helps oneself: to `n` of it, or with 0 to a whole stack; to a certain place in the bag, or with -1 wherever there is room. `at` is where it went, and -1 what has
    /// gone into the purse; and `word` says why not, if it did not.
    #[func]
    fn plenty_take(&self, laid: i64, n: i64, to: i64) -> VarDictionary {
        let Some((s, _)) = seen(laid) else { return vdict! { "at" => -1, "word" => "It is not there any more." } };
        match self.stage(|st| st.help_yourself(&s, n.clamp(0, 9999) as u16, usize::try_from(to).ok())) {
            Some(Ok(at)) => vdict! { "at" => at.map_or(-1, |i| i as i64), "word" => "" },
            Some(Err(e)) => vdict! { "at" => -1, "word" => e },
            None => vdict! { "at" => -1, "word" => "There is no world to have it in." },
        }
    }
    /// And back with it: `n` of what is in a place in the bag, or with 0 all of it, and it is gone. False if there is nothing there that could go.
    #[func]
    fn plenty_back(&self, at: i64, n: i64) -> bool {
        usize::try_from(at).is_ok_and(|i| self.stage(|st| st.be_rid_of(i, n.clamp(0, 9999) as u16)).unwrap_or(false))
    }
}

/// A picture of that very one, for the engraver (`cards.rs`).
pub fn draw(s: &Stack, bloom: u32, px: i32) -> bloom_core::color::Canvas {
    use bloom_core::world::things;
    if matches!(s.id, FLOWER_SEED | CUT_FLOWER) { things::flower_icon(s.id == FLOWER_SEED, if bloom == 0 { things::ANY_FLOWER } else { bloom }, px) } else { things::likeness(s, px) }
}
