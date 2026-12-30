//! Those who work in the great works of the two capitals, and nowhere else: twenty-four on foot, who are in the crew of the house like anybody (`crew.rs`), but were made for this and not put together there; and six
//! who are part of it, and ride on rails of their own, or stand (`riders.rs`).
//!
//! * **The Glassmen** have the levers, twelve of them, and two are always being mended. They bend down and hold their face before whoever is in it, and that is a looking-glass. They have one word.
//! * **The Barrows** go round, one on every storey, and show whoever cannot hang any more what there is.
//! * **Fetch** lies across the top step. It is what the hunt is for (`loose.rs`).
//! * **The Notary** stands by the last door, and beside the scales, and takes down what they would like to have said.
//!
//! What they have in common is what they live on: that somebody is afraid ([`Ways::fed`](super::crew::Ways::fed)). It goes down by the hour. Whoever is hungry takes longer over it, and whoever has had enough
//! is bored, and thinks of something new. They have favourites, and follow those all the way down; and they do it more if one looks.
//!
//! As long as no great house stands everywhere, all of this can be looked at in the works of a town: with `WITH=staff` before the game, and then only there.

use super::crew::Ways;
use super::taste::Bent;
use super::{Hand, Id, Mill, Place};
use crate::civ::own::mill::{in_the_world, layout};
use crate::droid::book;
use crate::life::made::Draft;
use crate::life::person::{Person, Role};
use crate::life::society::Society;
use crate::rng::{hash, hash01, Rng};
use bloom_mill::flow::{Graph, St};
use bloom_mill::plan;
use glam::Vec3;
use std::sync::LazyLock;

/// Somebody has asked to see them in the works of any town.
static TRIED: LazyLock<bool> = LazyLock::new(|| std::env::var("WITH").is_ok_and(|w| w.split(',').any(|w| w == "staff")));
/// Is that a house in which those of a great one work?
pub fn are_there(house: u8) -> bool {
    plan::is_great(house) || *TRIED
}

/// Which of the four on foot somebody is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Glassman, Barrow, Fetch, Notary }
impl Kind {
    pub fn of(q: &Person) -> Option<Kind> {
        Kind::by(q.droid.as_deref()?.head.model().id)
    }
    pub fn by(make: &str) -> Option<Kind> {
        Some(match make { "glassman" => Kind::Glassman, "barrow" => Kind::Barrow, "fetch" => Kind::Fetch, "notary" => Kind::Notary, _ => return None })
    }
}

/// A place to be filled there: what it is called in the books, for ever; who is made for it; on which storey, counted from the street; what they are called in the one house and in the other; how they go about it, and how
/// much they like it. The levers that are theirs: the first ones before the others.
pub struct Duty {
    pub post: &'static str,
    pub make: &'static str,
    pub storey: usize,
    pub role: Role,
    pub given: [&'static str; 2],
    pub bent: [Bent; 2],
    pub relish: [f32; 2],
    pub levers: &'static [&'static str],
}
macro_rules! duties {
    ($($post:literal $make:literal $storey:literal $role:ident $g0:literal $g1:literal $b0:ident $b1:ident $r0:literal $r1:literal [$($lever:literal)*];)+) => {
        &[$(Duty { post: $post, make: $make, storey: $storey, role: Role::$role, given: [$g0, $g1], bent: [Bent::$b0, Bent::$b1], relish: [$r0, $r1], levers: &[$($lever),*] }),+]
    };
}
/// The twenty-four of a great house.
const GREAT: &[Duty] = duties! {
    "glass.1" "glassman" 0 Labourer "Cheval" "First Glass" Fond Exact 0.72 0.80 ["porter" "hang.a" "locks"];
    "glass.2" "glassman" 0 Labourer "Pier" "Second Glass" Exact Exact 0.60 0.74 ["locks" "hang.b" "store" "porter"];
    "glass.3" "glassman" 1 Labourer "Vanity" "Third Glass" Fond Exact 0.84 0.86 ["strip.a" "hang.c" "strip.b"];
    "glass.4" "glassman" 1 Labourer "Girandole" "Fourth Glass" Keen Sour 0.78 0.62 ["strip.b" "rebuild.a" "strip.a" "hang.c"];
    "glass.5" "glassman" 2 Labourer "Trumeau" "Fifth Glass" Exact Exact 0.66 0.90 ["pull" "rasp.b"];
    "glass.6" "glassman" 3 Labourer "Convex" "Sixth Glass" Fond Fond 0.88 0.70 ["graft.a" "rebuild.a"];
    "glass.7" "glassman" 4 Labourer "Silvering" "Seventh Glass" Exact Exact 0.58 0.68 ["rasp.a" "graft.b"];
    "glass.8" "glassman" 5 Labourer "Shaver" "Eighth Glass" Sour Exact 0.52 0.76 ["lamps.a" "lamps.b" "unwind.d"];
    "glass.9" "glassman" 5 Labourer "Foil" "Ninth Glass" Keen Exact 0.80 0.72 ["lamps.c" "unwind.d" "lamps.a" "lamps.b"];
    "glass.10" "glassman" 6 Labourer "Overmantel" "Tenth Glass" Fond Exact 0.90 0.84 ["unwind.a" "unwind.b" "unwind.c"];
    "glass.11" "glassman" 7 Labourer "Bevel" "Eleventh Glass" Exact Sour 0.64 0.66 ["mangle" "ladle.a" "book"];
    "glass.12" "glassman" 7 Labourer "Quicksilver" "Twelfth Glass" Keen Exact 0.86 0.88 ["book" "ladle.b" "mangle" "ladle.a"];
    "barrow.1" "barrow" 0 Porter "Alfred" "Nought" Keen Exact 0.60 0.60 [];
    "barrow.2" "barrow" 1 Porter "Bertram" "Seven" Fond Exact 0.66 0.62 [];
    "barrow.3" "barrow" 2 Porter "Cecil" "Fourteen" Keen Exact 0.70 0.66 [];
    "barrow.4" "barrow" 3 Porter "Duncan" "Twenty-one" Fond Exact 0.58 0.60 [];
    "barrow.5" "barrow" 4 Porter "Ernest" "Twenty-eight" Fond Sour 0.64 0.58 [];
    "barrow.6" "barrow" 5 Porter "Frederick" "Thirty-five" Keen Exact 0.72 0.70 [];
    "barrow.7" "barrow" 6 Porter "Gilbert" "Forty-two" Exact Exact 0.62 0.64 [];
    "barrow.8" "barrow" 7 Porter "Herbert" "Forty-nine" Keen Exact 0.76 0.72 [];
    "fetch.stair" "fetch" 0 Guard "Fetch" "Fetch" Exact Exact 0.90 0.94 [];
    "fetch.lane" "fetch" 0 Guard "Carry" "Heel" Exact Exact 0.86 0.92 [];
    "notary.door" "notary" 7 Clerk "Ambrose" "Cinnabar" Fond Exact 0.74 0.70 [];
    "notary.scales" "notary" 0 Clerk "Septimus" "Vermilion" Exact Exact 0.62 0.66 [];
};
/// And as many of them as there is work for in the works of a town, for whoever wants to see them there.
const TRIAL: &[Duty] = duties! {
    "glass.1" "glassman" 0 Labourer "Cheval" "First Glass" Fond Exact 0.72 0.80 ["porter" "locks"];
    "glass.2" "glassman" 1 Labourer "Pier" "Second Glass" Exact Exact 0.60 0.74 ["hang" "strip"];
    "glass.3" "glassman" 1 Labourer "Vanity" "Third Glass" Fond Exact 0.84 0.86 ["strip" "hang"];
    "glass.4" "glassman" 2 Labourer "Trumeau" "Fifth Glass" Exact Exact 0.66 0.90 ["pull" "lamps" "unwind"];
    "glass.5" "glassman" 2 Labourer "Overmantel" "Tenth Glass" Fond Exact 0.90 0.84 ["unwind" "lamps" "pull"];
    "glass.6" "glassman" 3 Labourer "Convex" "Sixth Glass" Fond Fond 0.88 0.70 ["graft" "rebuild" "pegs"];
    "glass.7" "glassman" 4 Labourer "Bevel" "Eleventh Glass" Exact Sour 0.64 0.66 ["mangle" "ladle" "stacker"];
    "glass.8" "glassman" 4 Labourer "Quicksilver" "Twelfth Glass" Keen Exact 0.86 0.88 ["book" "stacker" "ladle"];
    "barrow.1" "barrow" 1 Porter "Bertram" "Seven" Fond Exact 0.66 0.62 [];
    "barrow.2" "barrow" 2 Porter "Cecil" "Fourteen" Keen Exact 0.70 0.66 [];
    "barrow.3" "barrow" 3 Porter "Duncan" "Twenty-one" Fond Exact 0.58 0.60 [];
    "fetch.stair" "fetch" 0 Guard "Fetch" "Fetch" Exact Exact 0.90 0.94 [];
    "notary.door" "notary" 4 Clerk "Ambrose" "Cinnabar" Fond Exact 0.74 0.70 [];
    "notary.scales" "notary" 0 Clerk "Septimus" "Vermilion" Exact Exact 0.62 0.66 [];
};
/// The places there are in such a house; none, where the crew of a town works is at work.
pub fn duties(house: u8) -> &'static [Duty] {
    if plan::is_great(house) { GREAT } else if *TRIED { TRIAL } else { &[] }
}
/// What somebody is there for, by what the books call their post.
pub fn duty(house: u8, post: &str) -> Option<&'static Duty> {
    duties(house).iter().find(|d| d.post == post)
}

/// So long two of the Glassmen are being mended at a time, minutes: then it is the turn of the next two.
const MENDED: f64 = 180.0;
/// Is it the turn of that one to be mended? Two at a time, one after the other, and each of them comes round in a day and a half.
pub fn is_being_mended(house: u8, post: &str, now: f64) -> bool {
    let v: Vec<&str> = duties(house).iter().filter(|d| d.make == "glassman").map(|d| d.post).collect();
    if v.len() < 6 { return false; }
    let Some(k) = v.iter().position(|p| *p == post) else { return false };
    // (never two of one storey: they stand side by side in the list, and are half a list apart here)
    let turn = (now / MENDED).floor().max(0.0) as usize % (v.len() / 2);
    k == turn || k == turn + v.len() / 2
}

impl Mill {
    /// Those are at work there that work in the great houses.
    pub(in crate::life) fn has_the_twelve(&self) -> bool {
        are_there(self.house)
    }
    /// What one of the crew is there for; nothing, in the works of a town.
    pub(in crate::life) fn duty_of(&self, h: &Hand) -> Option<&'static Duty> {
        duty(self.house, &h.post)
    }
}

/// Where somebody stands who has no lever, or lies, or goes round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beat {
    /// there, looking that way
    Stands(Vec3, f32),
    /// from one of these to the next
    Rounds,
}

impl Society {
    /// Which of the four somebody is, if they work in a house of that sort.
    pub(in crate::life) fn is_one_of_the_twelve(&self, id: Id) -> Option<(Place, Kind)> {
        let l = self.works_there(id)?;
        self.works.mills.at(l).filter(|m| m.has_the_twelve())?;
        Some((l, Kind::of(self.p(id))?))
    }
    /// Every place that is not filled is filled, each with one that has been drawn for it. They come new, and finished; nothing on them is anybody's.
    pub(super) fn fills_a_great_house(&mut self, l: Place) {
        let Some(m) = self.works.mills.at(l) else { return };
        let house = m.house;
        let open: Vec<&'static Duty> = duties(house).iter().filter(|d| !m.crew.iter().any(|h| h.post == d.post)).collect();
        for d in open { self.is_made_for_it(l, house, d); }
    }
    fn is_made_for_it(&mut self, l: Place, house: u8, d: &'static Duty) -> Id {
        let Some((class, model)) = book::by_id(d.make) else { return 0 };
        let look = plan::look(house) as usize;
        let before = self.works.mills.at(l).map_or(0, |m| m.hired) as i64;
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, before, d.post.len() as i64, 0x57AF]));
        let culture = self.land.towns[l.0 as usize].culture;
        let q = Draft { model: Some(model), years: r.range(0.4, 11.0), means: 3.4, ..Draft::new(class, d.role, l.0, culture) };
        let at = self.entry(l);
        let id = self.make_android(&q, at);
        let p = self.p_mut(id);
        (p.given, p.family) = (d.given[look].into(), format!("S{:02}", (before + 11) % 100));
        // (what they wear has been painted on them. And whatever they have been told to do they would have done in any case)
        p.wear.items.clear();
        p.coins = 0.0;
        if let Some(q) = p.droid.as_deref_mut() {
            (q.govern, q.dread, q.charge) = (0.9, 0.0, r.range(0.6, 1.0));
            // (in the black house they have been sprayed)
            if look == 1 { q.head.coat = BLACK; for x in q.torso.iter_mut().chain(q.limbs.iter_mut().flatten()) { x.coat = BLACK; } }
        }
        self.assign_android(id, l, d.role);
        self.p_mut(id).coins = 0.0;
        let relish = (d.relish[look] + r.range(-0.04, 0.04)).clamp(0.05, 1.0);
        self.is_on_the_staff(l, Hand { id, post: d.post.into(), at: None, relish, bored: r.range(0.0, 0.3), ways: Ways { bent: d.bent[look], fed: r.range(0.25, 0.75), ..Default::default() } });
        id
    }
    /// Whoever has the lever of a station there: of those whose it is, the one that stands first with it, if they are up to it; then the others. A Glassman has arms for two, and is at the next one as soon as the first is down.
    pub(super) fn has_a_great_lever(&self, l: Place, st: St, g: &Graph) -> Id {
        let Some(m) = self.works.mills.at(l) else { return 0 };
        let post = g.posts[st as usize].id;
        let now = self.clock.t;
        let mut v: Vec<(usize, u8, Id)> = m.crew.iter().filter_map(|h| {
            let at = m.duty_of(h)?.levers.iter().position(|p| *p == post)?;
            let q = self.p(h.id);
            if !q.alive() || !q.wakeful() || h.ways.rests > now || is_being_mended(m.house, &h.post, now) { return None; }
            if !q.droid.as_deref().is_some_and(|d| d.able().hands > 0 && d.charge > 0.03) { return None; }
            // (what they have hold of, and has only just begun, they do not let go of)
            let has: Vec<St> = m.tasks.iter().filter(|t| t.1.hands == h.id && t.0 != st).map(|t| t.0).collect();
            let fresh = has.iter().any(|s| m.works.flow.posts[*s as usize].run.as_ref().is_some_and(|r| r.t < 6_000));
            if has.len() >= 3 || fresh { return None; }
            // (and whoever is in sight has to be near enough to get there)
            if self.live.contains(&h.id) && self.lever_of(l, post).is_some_and(|x| (x.0 - Vec3::from(q.at)).length() > 26.0) { return None; }
            Some((at, has.len() as u8, h.id))
        }).collect();
        v.sort_unstable();
        v.first().map_or(0, |x| x.2)
    }
    /// Where somebody of them is who is at no lever: in the world, and which way they look.
    pub(in crate::life) fn beat_of(&self, l: Place, id: Id) -> Option<Beat> {
        let m = self.works.mills.at(l)?;
        let h = m.hand(id)?;
        let d = m.duty_of(h)?;
        let world = in_the_world(&self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?.stand);
        let stands = |p: Vec3, to: Vec3| { let (p, to) = (world.transform_point3(p), world.transform_point3(to)); Beat::Stands(p, crate::life::live::yaw_of(to - p)) };
        if d.make == "glassman" && is_being_mended(m.house, d.post, self.clock.t) {
            let (p, to) = where_they_are_mended(m.house, d.post)?;
            return Some(stands(p, to));
        }
        match d.make {
            "barrow" => Some(Beat::Rounds),
            "fetch" => { let (p, to) = where_it_lies(m.house, d.post)?; Some(stands(p, to)) }
            "notary" => { let (p, to) = where_he_has_his_desk(m.house, d.post)?; Some(stands(p, to)) }
            _ => None,
        }
    }
    /// The places that a Barrow comes by, one after the other, always the same way about, in the world: before every station of its storey.
    pub(in crate::life) fn rounds_of(&self, l: Place, id: Id) -> Vec<Vec3> {
        let Some((m, h)) = self.works.mills.at(l).and_then(|m| Some((m, m.hand(id)?))) else { return vec![] };
        let Some(d) = m.duty_of(h) else { return vec![] };
        let Some(world) = self.the_house_there(l) else { return vec![] };
        rounds(m.house, d.storey).into_iter().map(|p| world.transform_point3(p)).collect()
    }
}
/// The number under which that black stands in the list of what one can be sprayed with (`shell::SPRAYS`), and one more.
const BLACK: u8 = 20;

/// Before every station of a storey, once round: along the one wall away from the street, and along the other one back. In the house's own room.
pub fn rounds(house: u8, storey: usize) -> Vec<Vec3> {
    let h = layout(house);
    let Some(floor) = plan::floors(house).get(storey).copied() else { return vec![] };
    let wide = if plan::is_great(house) { crate::civ::own::great::numbers::WIDE } else { h.machines.iter().map(|m| m.at.translation.x).fold(0.0, f32::max) };
    let mut v: Vec<(bool, Vec3)> = h.machines.iter().filter(|m| m.floor == floor && !m.make.is_empty()).map(|m| m.beside()).map(|p| (p.x < wide * 0.5, p)).collect();
    // (over the bridges they do not go. Where the two walls of a storey hang together they go round, and where they do not they stay with the left one)
    if plan::is_great(house) { v.retain(|p| !p.0); }
    v.sort_by(|a, b| a.0.cmp(&b.0).then(if a.0 { b.1.z.total_cmp(&a.1.z) } else { a.1.z.total_cmp(&b.1.z) }));
    v.into_iter().map(|p| p.1).collect()
}
/// Across the top step, or in the lane beside the lorry: where Fetch lies, and what it has its nose to.
fn where_it_lies(house: u8, post: &str) -> Option<(Vec3, Vec3)> {
    if plan::is_great(house) {
        use crate::civ::own::great::numbers::{at, great, pier};
        let i = great(house).inset(0);
        return Some(if post == "fetch.lane" { (at(7.4, 40.0, 1.0), at(7.4, 20.0, 1.0)) } else { (at(29.4 + i, pier(1) - 3.4, 1.0), at(23.0 + i, pier(1) - 3.4, 1.0)) });
    }
    // (in a town: before the door of the first stair, on the storey under the street)
    let h = crate::civ::own::mill::numbers::house(house);
    let y = *plan::floors(house).get(1)? as i32;
    let (_, x, z) = crate::civ::own::mill::landings(h, 0).into_iter().find(|d| d.0 == y)?;
    let p = Vec3::new(x as f32 + 0.5, y as f32 + 1.0, z[0] as f32 + 0.5);
    let to = layout(house).machines.iter().filter(|m| m.floor as i32 == y).map(|m| m.beside()).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))?;
    let d = (to - p).with_y(0.0).normalize_or(Vec3::Z);
    Some((p + d * 1.2, to))
}
/// He has it with him: where he stands with it, and whom he has before him there.
fn where_he_has_his_desk(house: u8, post: &str) -> Option<(Vec3, Vec3)> {
    let last = if plan::is_great(house) { "two" } else { "furnace" };
    let q = layout(house).machines.iter().find(|m| if post == "notary.scales" { m.make == "weigh" } else { m.id == last || m.make == last })?;
    // (on the other side of it than whoever has the lever, and a step farther off)
    let side = if post == "notary.scales" { [2.6, 0.0, -2.2] } else { [2.4, 0.0, -3.2] };
    Some((q.spot(side), q.spot([0.0, 1.6, -0.9])))
}
/// Behind the last column on the storey of the necks there is a room without a door, and in that two of them hang by their shoulders. In a town they stand with their back to the wall.
fn where_they_are_mended(house: u8, post: &str) -> Option<(Vec3, Vec3)> {
    let k = duties(house).iter().filter(|d| d.make == "glassman").position(|d| d.post == post)? % 2;
    if plan::is_great(house) {
        use crate::civ::own::great::numbers::{at, great};
        let i = great(house).inset(-21);
        return Some((at(12.0 + i * 0.5, 76.6 + 2.2 * k as f32, -20.0), at(20.0 + i, 76.6 + 2.2 * k as f32, -20.0)));
    }
    let m = layout(house).machine(duty(house, post)?.levers.first()?)?;
    Some((m.beside(), m.spot([0.0, 1.6, -0.9])))
}

/// What a night does to what they live on, and an hour: so much of it goes, of all there is.
pub(super) const HUNGER: f32 = 1.0 / 9.0;
/// Whoever is hungry, and whoever has had enough, as it is weighed with everything else: -1 full .. 1 nothing since yesterday. Those of a town works are in the middle, always.
pub fn appetite(fed: f32) -> f32 {
    ((0.5 - fed) * 2.0).clamp(-1.0, 1.0)
}
impl Society {
    /// Somebody has been afraid, and it was of that one: so much. It is what they live on.
    pub(super) fn is_fed(&mut self, l: Place, who: Id, much: f32) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l).filter(|m| m.has_the_twelve()) else { return };
        let _ = now;
        if let Some(h) = m.hand_mut(who) { h.ways.fed = (h.ways.fed + much * (1.0 - 0.6 * h.ways.fed)).clamp(0.0, 1.0); return; }
        if let Some(r) = m.rider_of(who) { r.fed = (r.fed + much * (1.0 - 0.6 * r.fed)).clamp(0.0, 1.0); }
    }
    /// Five seconds have gone by, by the works' own clock: so much hungrier they are.
    pub(super) fn grows_hungry(&mut self, l: Place, hours: f32) {
        let Some(m) = self.works.mills.at_mut(l).filter(|m| m.has_the_twelve()) else { return };
        let k = (1.0 - HUNGER * hours).clamp(0.0, 1.0);
        for h in &mut m.crew { h.ways.fed *= k; }
        for r in &mut m.riders { r.fed *= k; }
    }
    /// Which of them is a favourite of whom: whoever has taken a fancy to somebody has it until the end, and is there on every floor.
    pub(super) fn takes_a_fancy(&mut self, l: Place, who: Id, to: Id) {
        let Some(m) = self.works.mills.at_mut(l).filter(|m| m.has_the_twelve()) else { return };
        // (nobody is the favourite of two)
        if to == 0 || m.crew.iter().any(|h| h.ways.keeps == to) || m.riders.iter().any(|r| r.keeps == to) { return; }
        if let Some(h) = m.hand_mut(who) { if h.ways.keeps == 0 { h.ways.keeps = to; } return; }
        if let Some(r) = m.rider_of(who) { if r.keeps == 0 { r.keeps = to; } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Twenty-four on foot and no more, each place once and with a name of its own; whoever is made for it is in the book, and is not to be had anywhere; every lever there is has somebody whose it is, and somebody besides.
    #[test]
    fn a_great_house_has_somebody_for_every_lever() {
        for house in [plan::MERIDIAN, plan::KUROGANE] {
            let v = duties(house);
            assert_eq!(v.len(), 24);
            let look = plan::look(house) as usize;
            for (k, d) in v.iter().enumerate() {
                assert!(v[..k].iter().all(|o| o.post != d.post && o.given[look] != d.given[look]), "{}", d.post);
                let (class, model) = book::by_id(d.make).unwrap_or_else(|| panic!("nobody makes a {}", d.make));
                assert!(!book::sold(class).any(|m| m.0 == model), "{} is for sale", d.make);
                assert!(d.storey < plan::floors(house).len() && Kind::by(d.make).is_some());
            }
            for p in plan::posts(house).iter().filter(|p| matches!(p.runs, bloom_mill::flow::Runs::Staff)) {
                assert!(v.iter().any(|d| d.levers.first() == Some(&p.id) || d.levers.get(1) == Some(&p.id) || d.levers.get(2) == Some(&p.id)), "nobody has the lever of {}", p.id);
            }
            for d in v { for id in d.levers { assert!(plan::posts(house).iter().any(|p| p.id == *id), "there is no {id}"); } }
        }
        assert!(duties(0).is_empty() || *TRIED);
    }
    /// Two of the twelve are being mended at any hour, never both of one storey, and each of them once in a day and a half.
    #[test]
    fn two_are_always_being_mended() {
        let house = plan::MERIDIAN;
        let glass: Vec<&Duty> = duties(house).iter().filter(|d| d.make == "glassman").collect();
        let mut had = vec![0; glass.len()];
        for k in 0..12 {
            let now = 90.0 + MENDED * k as f64;
            let v: Vec<usize> = (0..glass.len()).filter(|i| is_being_mended(house, glass[*i].post, now)).collect();
            assert_eq!(v.len(), 2, "at {now}");
            assert_ne!(glass[v[0]].storey, glass[v[1]].storey);
            for i in v { had[i] += 1; }
        }
        assert!(had.iter().all(|n| *n == 2), "{had:?}");
        assert!(!is_being_mended(house, "barrow.1", 90.0));
    }
    /// A Barrow comes by every station on the left wall of its storey, and never leaves the storey.
    #[test]
    fn they_go_round_on_their_own_storey() {
        for house in [plan::MERIDIAN, plan::KUROGANE] {
            for (s, f) in plan::floors(house).iter().enumerate() {
                let v = rounds(house, s);
                assert!(v.len() >= 4, "storey {f}: {}", v.len());
                assert!(v.iter().all(|p| (p.y - *f as f32 - 1.0).abs() < 0.6), "storey {f}: {v:?}");
            }
        }
    }
    #[test]
    fn whoever_has_had_nothing_is_hungry() {
        assert!(appetite(0.0) > 0.9 && appetite(1.0) < -0.9 && appetite(0.5) == 0.0);
        let mut fed = 0.8f32;
        for _ in 0..9 { fed *= 1.0 - HUNGER; }
        assert!((0.2..0.35).contains(&fed), "{fed}");
        let _ = hash01(1, &[1]);
    }
}
