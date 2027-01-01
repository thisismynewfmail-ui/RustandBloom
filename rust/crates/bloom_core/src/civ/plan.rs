//! From "a bakery, middling, in Yukimori" to a finished lot.

use super::arch::*;
use super::canvas::*;
use super::shell::*;
use super::style::*;
use super::{rooms, special, ways};
use crate::color::Rgb;
use crate::rng::{hash, Rng};
use crate::world::block::*;
use crate::world::props::{p, Prop};
use crate::world::tex;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub arch: u16,
    pub culture: u8,
    pub tier: u8,
    pub seed: u64,
    /// sides that share a wall with a neighbour, seen from the building: N E S W
    pub attached: [bool; 4],
    /// lot width and depth to fit; 0 chooses freely
    pub w: i32,
    pub d: i32,
    /// the family of building its street keeps to, counted from one; 0 is no matter (`face`)
    pub look: u8,
    /// how far gone it is: 0 sound, 30 shabby, 60 falling down, 100 an outline in the grass (`wear`)
    pub wear: u8,
    /// a bench that was carried into it since, and made a shop of it
    pub fit: Option<Fit>,
    /// the design it comes from (`guild::gene`); nought is a house as they were drawn before there were any
    pub form: u64,
    /// sides besides the front that have a street before them: 1 E, 2 S, 4 W
    pub face: u8,
    /// how many storeys it is to have; 0 is its own affair
    pub high: u8,
}

/// Something to work at, in a house that was not built for it: which bench, in which of the building's own cells, and which way
/// whoever works at it stands from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub bench: u16,
    pub at: [i16; 3],
    pub dir: u8,
}

/// The trade a set of benches adds up to.
pub fn trade_of(benches: &[u16], seats: usize, beds: usize) -> Option<u16> {
    let has = |b: u16| benches.contains(&b);
    Some(match () {
        _ if has(ST_SURGERY) => if beds > 2 { HOSPITAL } else { CLINIC },
        _ if has(ST_TAP) => if beds > 1 { INN } else { TAVERN },
        _ if has(ST_ESPRESSO) => CAFE,
        _ if has(ST_OVEN) => BAKERY,
        _ if has(ST_FORGE) || has(ST_ANVIL) => SMITHY,
        _ if has(ST_BUTCHER) => BUTCHER,
        _ if has(ST_CHEESE) => DAIRY,
        _ if has(ST_BREWER) => BREWERY,
        _ if has(ST_SEWING) => TAILOR,
        _ if has(ST_LOOM) => WEAVER,
        _ if has(ST_WHEEL) => POTTERY,
        _ if has(ST_KILN) => GLASSWORKS,
        _ if has(ST_TANNER) => TANNERY,
        _ if has(ST_APOTHECARY) => PHARMACY,
        _ if has(ST_JEWELER) => JEWELLER,
        _ if has(ST_BARBER) => BARBER,
        _ if has(ST_PRESS) => PRESS_HOUSE,
        _ if has(ST_LAB) => LABORATORY,
        _ if has(ST_TERMINAL) || has(ST_GENERATOR) => ELECTRONICS,
        _ if has(ST_SAW) || has(ST_WORKBENCH) => JOINERY,
        _ if has(ST_ALTAR) => CHAPEL,
        _ if has(ST_LECTERN) => SCHOOL,
        _ if has(ST_STOVE) && seats >= 4 => RESTAURANT,
        _ if has(ST_COUNTER) || has(ST_REGISTER) || has(ST_STALL) => GENERAL,
        _ if has(ST_COOP) || has(ST_TROUGH) => COOP,
        _ if has(ST_DESK) => GUILDHALL,
        _ => return None,
    })
}

/// A mass on the skyline: corner, size, how much the top narrows.
#[derive(Clone, Copy, Debug)]
pub struct Bulk {
    pub lo: [i32; 3],
    pub hi: [i32; 3],
    pub taper: f32,
    pub wall: Rgb,
    pub roof: Rgb,
    pub windows: bool,
}

pub struct Plan {
    pub order: Order,
    pub c: Canvas,
    pub bulk: Vec<Bulk>,
    pub storeys: i32,
    /// the way about in it, once somebody has asked
    guide: std::sync::OnceLock<Box<ways::Guide>>,
}
impl Plan {
    pub fn new(order: Order, c: Canvas, bulk: Vec<Bulk>, storeys: i32) -> Plan {
        Plan { order, c, bulk, storeys, guide: Default::default() }
    }
    /// How much room it takes up, in bytes, as near as makes no difference.
    pub fn weight(&self) -> usize {
        self.c.b.len() * 2 + self.c.props.len() * std::mem::size_of::<Prop>() + self.c.movers.iter().map(|m| m.b.len() * 8).sum::<usize>() + 4096 + self.guide.get().map_or(0, |g| g.weight())
    }
    /// How one gets about in it. (It takes a tenth of a second to work out for something enormous: `Land::raise` does that before anybody has to wait for it.)
    pub fn guide(&self) -> &ways::Guide {
        self.guide.get_or_init(|| Box::new(ways::Guide::of(&self.c)))
    }
}

fn seeded(o: &Order) -> Rng {
    Rng::new(o.seed ^ (o.arch as u64) << 40 ^ (o.culture as u64) << 52)
}

fn pick(r: &mut Rng, (a, b): (i32, i32), tier: u8) -> i32 {
    // richer owners build toward the top of the range
    let t = (r.f32() * 0.6 + tier as f32 / 4.0 * 0.4).clamp(0.0, 1.0);
    a + ((b - a) as f32 * t).round() as i32
}

/// Space around the walls: N E S W.
fn margins(o: &Order) -> [i32; 4] {
    let y = ARCHES[o.arch as usize].yard;
    let m = |i: usize, extra: i32| if o.attached[i] { 0 } else { MARGIN + extra };
    if ARCHES[o.arch as usize].mass[0] == Mass::Special {
        return [y.0, y.1, y.2, y.1];
    }
    [m(0, y.0), m(1, y.1), m(2, y.2), m(3, y.1)]
}

/// Size of the lot this order needs, `(frontage, depth)`.
pub fn footprint(o: &Order) -> (i32, i32) {
    if super::guild::draws(o) {
        return super::guild::footprint(o);
    }
    let a = &ARCHES[o.arch as usize];
    let mut r = seeded(o);
    let m = margins(o);
    let (w, d) = (pick(&mut r, a.w, o.tier), pick(&mut r, a.d, o.tier));
    let fit = |want: i32, given: i32, (lo, hi): (i32, i32), pad: i32| if given > 0 { (given - pad).clamp(lo.min(want), hi.max(want)) } else { want };
    let (w, d) = (fit(w, o.w, (a.w.0, a.w.1 + 3), m[1] + m[3]), fit(d, o.d, (a.d.0, a.d.1 + 3), m[0] + m[2]));
    (w + m[1] + m[3], d + m[0] + m[2])
}

/// Did whoever built this lay one of theirs to rest in it, with what they had carried? In every great house of the
/// oldest cities, and in some of the others. (What lies there: `life/armoury.rs`.)
pub fn bier(o: &Order) -> bool {
    o.look == ELDER && (ARCHES[o.arch as usize].cat == Cat::Mega || indoors(o) && hash(o.seed, &[0xB1E2]) % 5 == 0)
}
/// Is there a box under what is left of the roof that nobody has been back for? (A house that people live in is never
/// let go so far: `council`.)
pub fn strongbox(o: &Order) -> bool {
    o.look != ELDER && o.wear > 48 && indoors(o) && (matches!(kin(o.arch), super::arch::ARMS | BARRACKS | WATCH_HOUSE | BANK) || hash(o.seed, &[0x5B0C]) % 4 == 0)
}
fn indoors(o: &Order) -> bool {
    let a = &ARCHES[o.arch as usize];
    !matches!(a.cat, Cat::Farm | Cat::Husk | Cat::Mega) && (a.mass[0] != Mass::Special || matches!(o.arch, CATHEDRAL | PAGODA))
}

pub fn build(o: &Order) -> Plan {
    let mut p = raise(o);
    let no_board = keeps_hours(o.arch) && o.wear <= 45 && !p.c.props.iter().any(|q| q.kind == p::DOOR_BOARD);
    // (where it might stand is settled while there are still rooms to choose from)
    let left = if bier(o) { Some(p::BIER) } else if strongbox(o) { Some(p::STRONGBOX) } else { None };
    let left = left.map(|k| (k, inmost(&p.c)));
    // (a works is rusty enough as it is drawn, and there must be no holes in its gratings)
    if o.wear > 0 && !super::own::machina::unmakes(o.arch) {
        super::wear::age(&mut p.c, o);
        if o.wear > 45 {
            // what is left of it is not as tall as it was
            let k = 1.0 - (o.wear as f32 - 45.0) / 80.0;
            p.bulk.retain(|b| b.taper < 0.5);
            p.bulk.iter_mut().for_each(|b| { b.hi[1] = b.lo[1] + (((b.hi[1] - b.lo[1]) as f32 * k) as i32).max(1); b.windows = false; });
        }
    }
    if let Some((k, v)) = left {
        let at = bare(&p.c, k, &v);
        set_down(&mut p.c, o, k, at);
    }
    super::lately::arrive(&mut p.c, o);
    // (what has come since goes behind everything that may have a number in somebody's saved world)
    let since = std::mem::take(&mut p.c.since);
    p.c.props.extend(since);
    if no_board {
        board(&mut p.c, o);
    }
    // (last, for whatever has become of the house the bench is looked after)
    if let Some(f) = o.fit {
        p.c.put(f.at[0] as i32, f.at[1] as i32, f.at[2] as i32, bench(o, &f));
        name_it(&mut p.c, o);
    }
    p
}
impl Order {
    /// What it is worked as: as it was drawn, unless somebody has carried the bench of another trade into it since.
    pub fn works_as(&self) -> u16 {
        self.fit.and_then(|f| trade_of(&[f.bench], 0, 0)).unwrap_or(self.arch)
    }
}
fn bench(o: &Order, f: &Fit) -> State {
    st(f.bench, f.dir as u16 | (o.culture as u16) << 2)
}

/// Where in a building a bench could go that was not drawn for it: on the level of the door, with its back to a wall and room to stand
/// before it, where nothing else is and nobody is shut in by it. A corner by the door, if there is one.
pub fn room_for(o: &Order, what: u16) -> Option<Fit> {
    // (nobody opens a shop in a tent, nor in what everybody comes to look at)
    if ARCHES[o.arch as usize].own.is_some_and(|q| q.site == Site::Centre || q.site == Site::Middle) && ARCHES[o.arch as usize].staff != "" && ARCHES[o.arch as usize].cat == Cat::Home {
        return None;
    }
    let mut c = build(&Order { fit: None, ..*o }).c;
    let e = c.marks.iter().find(|m| m.kind == MarkKind::Entry).map(|m| m.at)?;
    let before = ways::unreached(&c);
    // (a mat on the floor is in nobody's way, nor is the panelling along a wall)
    let free = |s: State| s == AIR || s != KEEP && passable(s) && fast()[id(s) as usize].kind == Kind::Mat;
    let boxes: Vec<[f32; 6]> = c.props.iter().map(crate::life::space::prop_box).collect();
    let clear = |c: &Canvas, x: i32, y: i32, z: i32| {
        let (a, b, d) = (x as f32 + 0.08, y as f32 + 0.12, z as f32 + 0.08);
        (0..2).all(|k| free(c.get(x, y + k, z))) && !boxes.iter().any(|q| q[0] < a + 0.84 && q[3] > a && q[2] < d + 0.84 && q[5] > d && q[1] < b + 1.6 && q[4] > b)
    };
    let wall = |c: &Canvas, x: i32, y: i32, z: i32| { let s = c.get(x, y, z); s != KEEP && !passable(s) && fast()[id(s) as usize].kind == Kind::Mat };
    let mut v: Vec<(f32, Fit)> = vec![];
    for r in c.rooms.iter().filter(|r| (r.y - e.1).abs() <= 1) {
        for z in r.z0..=r.z1 {
            for x in r.x0..=r.x1 {
                if !clear(&c, x, r.y, z) || passable(c.get(x, r.y - 1, z)) {
                    continue;
                }
                for (d, f) in DIR.iter().enumerate() {
                    if !wall(&c, x - f.0, r.y, z - f.1) || !clear(&c, x + f.0, r.y, z + f.1) {
                        continue;
                    }
                    let sides = [(f.1, f.0), (-f.1, -f.0)].iter().filter(|s| wall(&c, x + s.0, r.y, z + s.1)).count() as f32;
                    let far = ((x - e.0) as f32).hypot((z - e.2) as f32);
                    v.push((sides * 1.2 - far * 0.16, Fit { bench: what, at: [x as i16, r.y as i16, z as i16], dir: d as u8 }));
                }
            }
        }
    }
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, f) in v.into_iter().take(12) {
        let (x, y, z) = (f.at[0] as i32, f.at[1] as i32, f.at[2] as i32);
        let was = c.get(x, y, z);
        c.put(x, y, z, bench(o, &f));
        if ways::unreached(&c) <= before {
            return Some(f);
        }
        c.put(x, y, z, was);
    }
    None
}
/// The name over the door and the hours beside it, for a house that had neither.
fn name_it(c: &mut Canvas, o: &Order) {
    if keeps_hours(o.arch) {
        return;
    }
    let Some((e, way)) = front(c) else { return };
    if !c.marks.iter().any(|m| m.kind == MarkKind::Sign) {
        // on the wall over the door, where there is most of it
        let (n, r) = (DIR[way], DIR[(way + 1) % 4]);
        let wall = |d: i32, y: i32| { let (x, z) = (e.0 + r.0 * d, e.2 + r.1 * d); let (s, f) = (c.get(x - n.0, y, z - n.1), c.get(x, y, z)); s != KEEP && !passable(s) && fast()[id(s) as usize].kind == Kind::Mat && matches!(f, KEEP | AIR) };
        let room = |d: i32, k: i32| if wall(d, e.1 + k) { (-1..=1).filter(|q| wall(d + q, e.1 + k)).count() as i32 * 2 - d.abs() } else { -1 };
        let (d, up) = [0, -1, 1].into_iter().flat_map(|d| (2..5).map(move |k| (d, k))).max_by_key(|(d, k)| (room(*d, *k), -k)).unwrap_or((0, 2));
        c.mark(MarkKind::Sign, e.0 + r.0 * d, e.1 + up, e.2 + r.1 * d, way);
    }
    board(c, o);
}

/// Everywhere it could stand, the nearest to the middle of the largest room on the ground first, or to that of the plot,
/// where there is no saying what is a room.
fn inmost(c: &Canvas) -> Vec<(i32, i32, i32)> {
    let low = c.rooms.iter().map(|r| r.y).filter(|y| *y > 0).min().unwrap_or(1);
    let large = c.rooms.iter().filter(|r| r.y == low && r.x1 - r.x0 >= 2 && r.z1 - r.z0 >= 2).max_by_key(|r| ((r.x1 - r.x0) * (r.z1 - r.z0), -r.x0, -r.z0));
    let (x, y, z) = large.map_or((c.w / 2, 1, c.d / 2), |r| ((r.x0 + r.x1) / 2, r.y, (r.z0 + r.z1) / 2));
    let free = |x: i32, y: i32, z: i32| round_about(x, z).all(|(a, b)| (y..y + 3).all(|q| matches!(c.get(a, q, b), AIR | KEEP)) && (c.is_solid(a, y - 1, b) || y == 1 && c.get(a, 0, b) == KEEP));
    let at = |n: i32| (-n..=n).flat_map(move |b| (-n..=n).filter(move |a| a.abs().max(b.abs()) == n).map(move |a| (x + a, z + b)));
    let mut v: Vec<_> = (0..c.w.max(c.d) / 2 - 2).flat_map(at).filter(|q| q.0 > 1 && q.1 > 1 && q.0 < c.w - 2 && q.1 < c.d - 2).filter_map(|(a, b)| (y..y + 4).find(|q| free(a, *q, b)).map(|q| (a, q, b))).collect();
    // (under what is left of the roof, if any of it is)
    let indoors = |q: &(i32, i32, i32)| c.rooms.iter().any(|r| q.0 > r.x0 && q.0 < r.x1 && q.2 > r.z0 && q.2 < r.z1 && (r.y - q.1).abs() <= 1);
    if v.iter().any(indoors) {
        v.retain(indoors);
    }
    if v.is_empty() { vec![(x, y, z)] } else { v }
}
/// Which of those: nothing has to make way for it, as long as there is a bare bit of floor.
fn bare(c: &Canvas, k: u16, v: &[(i32, i32, i32)]) -> (i32, i32, i32) {
    // (where the floor has gone, it has gone with it)
    let down = |q: &(i32, i32, i32)| (q.0, (2..=q.1).rev().find(|y| round_about(q.0, q.2).any(|(a, b)| c.is_solid(a, y - 1, b))).unwrap_or(q.1.min(1)), q.2);
    let spot = |room: f32| v.iter().map(down).find(|at| !c.props.iter().any(|q| in_the_way(q, *at, room)));
    spot(1.6).or_else(|| spot(room(k))).unwrap_or(down(&v[0]))
}
/// So far from the middle of it nothing else can stand: a box is a block wide, and a bier longer than that.
fn room(k: u16) -> f32 {
    if k == p::BIER { 1.6 } else { 0.95 }
}
fn in_the_way(q: &Prop, (x, y, z): (i32, i32, i32), room: f32) -> bool {
    (q.pos[0] - x as f32 - 0.5).abs().max((q.pos[2] - z as f32 - 0.5).abs()) <= room && (q.pos[1] - y as f32).abs() <= 3.0
}
fn round_about(x: i32, z: i32) -> impl Iterator<Item = (i32, i32)> {
    (-1..=1).flat_map(move |b| (-1..=1).map(move |a| (x + a, z + b)))
}
/// Somebody cleared the rubble from round it once, or it has kept it off itself.
fn set_down(c: &mut Canvas, o: &Order, k: u16, (x, y, z): (i32, i32, i32)) {
    for (a, b) in round_about(x, z) {
        for q in y..y + 3 {
            if c.get(a, q, b) != KEEP {
                c.put(a, q, b, AIR);
            }
        }
        if !c.is_solid(a, y - 1, b) && (y > 1 || c.get(a, 0, b) == AIR) {
            c.put(a, y - 1, b, if k == p::BIER { BLACK_MARBLE } else { COBBLE });
        }
    }
    c.props.retain(|q| !in_the_way(q, (x, y, z), room(k)));
    let s = hash(o.seed, &[k as i64]);
    c.prop(k, x as f32 + 0.5, y as f32, z as f32 + 0.5, (s % 4) as f32, o.culture, o.tier, (s >> 32) as u32);
}

/// As it was on the day it was finished.
fn raise(o: &Order) -> Plan {
    if super::guild::draws(o) {
        return super::guild::raise(o);
    }
    let a = &ARCHES[o.arch as usize];
    let (lw, ld) = footprint(o);
    let m = margins(o);
    let mut r = seeded(o).fork("body");
    let mut st = style_as(o.culture, o.tier, o.look, r.next_u64());
    adapt(&mut st, o.arch, &mut r);
    let floors = pick(&mut r, a.floors, o.tier).max(1);
    // glass from slab to slab belongs to towers; lower buildings have walls
    if floors < 6 && fast()[st.upper as usize].kind == Kind::Glass && o.arch != GREENHOUSE {
        let (u, w) = if o.culture == KURO {
            ([CLAD_BLACK, CONCRETE_PANEL, BLACK_BRICK, STEEL_DARK, CLAD_RED][r.below(5)], [Win::Ribbon, Win::Pod, Win::Grid][r.below(3)])
        } else {
            ([WHITE_BRICK, CONCRETE_PANEL, CLAD_WHITE, RED_BRICK, DARK_BRICK, YELLOW_BRICK, CONCRETE_WHITE][r.below(7)], [Win::Ribbon, Win::Grid, Win::Grid][r.below(3)])
        };
        st.upper = u;
        st.gable = u;
        st.win = w;
        st.glass = if o.culture == KURO { GLASS_DARK } else { GLASS };
        st.cornice = true;
        if st.trim == BRASS && r.chance(0.6) {
            st.trim = CONCRETE_WHITE;
        }
    }
    let body = (m[3], m[0], lw - m[1] - 1, ld - m[2] - 1);
    let mass = a.mass[r.below(a.mass.len())];
    if mass == Mass::Special {
        let (mut c, storeys, bulk) = special::raise(o, &st, lw, ld, body, floors, &mut r);
        // the machines do not care who can get out of their rooms, and a ruin is a ruin
        if a.cat != Cat::Husk && o.arch != RUIN {
            ways::open_up(&mut c);
        }
        if keeps_hours(o.arch) {
            first_board(&mut c, o);
        }
        return Plan::new(*o, c, bulk, storeys);
    }
    let mut wings = masses(a, o, mass, &st, body, floors, &mut r);
    if a.feat.contains("steeple") {
        let mx = (body.0 + body.2) / 2;
        wings.push(Wing { from: 0, to: floors + 1, ..Wing::new(mx - 2, body.1 - 1, mx + 2, body.1 + 3, floors + 1, Roof::Spire) });
    }
    let n = wings.iter().map(|w| w.to).max().unwrap_or(1);
    let raise = match (a.front, o.culture) {
        (Front::Open | Front::Bay, _) => 0,
        (Front::Grand, c) if o.tier >= 3 && c != YUKI => 2,
        (Front::Grand, _) => 1,
        (Front::House, YUKI) => 1,
        (Front::House, CROWN | GRAU | METRO) if o.tier >= 3 => 1,
        _ => 0,
    };
    let raise = raise.max(super::face::lift(&st, a.front));
    let mut ys = vec![raise, raise + a.tall + 1];
    for f in 1..n {
        let h = if f >= floors { 6 } else if o.tier >= 4 && n <= 4 { 5 } else { st.storey };
        ys.push(ys[f as usize] + h);
    }
    let span = (body.2 - body.0).max(body.3 - body.1) + 1;
    let top = ys[n as usize];
    let c = Canvas::new(lw, ld, top + span * 5 / 4 + 22, 4);
    let mut c = c;
    let mut sh = Shell::new(st, wings, ys, a.front);
    sh.arch = o.arch;
    sh.attached = o.attached;
    sh.sealed = matches!(o.arch, PRISON | CLUB | WAREHOUSE | BARN | FOUNDRY | GENERATOR | GRANARY | SMOKEHOUSE);
    if a.cat == Cat::Faith || o.arch == LIBRARY && o.tier >= 3 {
        sh.special_glass = Some(if o.culture == YUKI { SHOJI } else { STAINED });
    }
    if o.arch == GREENHOUSE {
        sh.lined = false;
    }
    sh.back_door = !matches!(a.front, Front::Blank) && lw > 9;
    sh.board = matches!(a.front, Front::House | Front::Blank) && matches!(a.cat, Cat::Shop | Cat::Table | Cat::Craft | Cat::Play | Cat::Civic);
    raise_shell(&mut c, &mut sh, &mut r);
    super::face::crown_it(&mut c, &sh, o.arch, &mut r);
    if a.cat == Cat::Home { rooms::furnish_home(&mut c, &sh, a.ground, a.upper, &mut r) } else { rooms::furnish(&mut c, &sh, a.ground, a.upper, &mut r) }
    yard(&mut c, &sh, o, body, &mut r);
    ways::open_up(&mut c);
    if keeps_hours(o.arch) {
        first_board(&mut c, o);
    }
    let bulk = bulk_of(&sh);
    Plan::new(*o, c, bulk, n)
}

/// The cell before the front door. (Behind a porch, or up a step, that is a little further in than where one comes up to the house.)
fn doorstep(c: &Canvas) -> Option<(i32, i32, i32)> {
    let (x, y, z) = c.marks.iter().find(|m| m.kind == MarkKind::Entry)?.at;
    let door = |y: i32, z: i32| { let s = c.get(x, y, z); s != KEEP && fast()[id(s) as usize].kind == Kind::Door };
    (0..4).flat_map(|k| [(y, z + k), (y + 1, z + k)]).find(|(y, z)| door(*y, *z + 1)).map(|(y, z)| (x, y, z))
}

/// The cell before the door people go in by, and which way one comes out of it. That is the one behind where one comes up to the house;
/// where houses stand round a yard, the nearest that leads from a room into the open; and where there is no door at all, the open arch.
fn front(c: &Canvas) -> Option<((i32, i32, i32), usize)> {
    if let Some(at) = doorstep(c) {
        return Some((at, 0));
    }
    let e = c.marks.iter().find(|m| m.kind == MarkKind::Entry)?.at;
    let room = |x: i32, y: i32, z: i32| c.rooms.iter().any(|r| x >= r.x0 && x <= r.x1 && z >= r.z0 && z <= r.z1 && (r.y - y).abs() <= 1);
    let mut best = None;
    for (z, x, y) in (0..c.d).flat_map(|z| (0..c.w).flat_map(move |x| (0..7).map(move |y| (z, x, y)))) {
        let s = c.get(x, y, z);
        if s == KEEP || fast()[id(s) as usize].kind != Kind::Door || meta(s) & 8 != 0 {
            continue;
        }
        for d in [0, 2].map(|k| (meta(s) as usize + k) % 4) {
            let n = DIR[d];
            let far = (x - e.0).pow(2) + (z - e.2).pow(2) + 4 * (y - e.1).pow(2);
            if room(x - n.0, y, z - n.1) && !room(x + n.0, y, z + n.1) && best.is_none_or(|b: (i32, _, _)| far < b.0) {
                best = Some((far, (x + n.0, y, z + n.1), d));
            }
        }
    }
    best.map(|b| (b.1, b.2)).or_else(|| {
        // there are houses one walks into through an arch, with no door in it: before the first wall that stands on both sides of the way
        let wall = |x: i32, z: i32| { let s = c.get(x, e.1 + 1, z); s != KEEP && fast()[id(s) as usize].kind == Kind::Mat && meta(s) & 31 == shape::CUBE };
        let z = (e.2 + 1..e.2 + 5).find(|z| !wall(e.0, *z) && [-1, 1].iter().all(|q| (1..5).any(|k| wall(e.0 + q * k, *z))))?;
        Some(((e.0, e.1, z - 1), 0))
    })
}

/// How thick the boards are that a front is clad with (`shape::PLATE`).
const LINING: f32 = 0.125;

/// Where the door is straight behind the place one comes up to, and a bare wall beside it, there the hours have hung from the beginning.
/// That board keeps its place among the things of the house; any other comes last (`build`).
fn first_board(c: &mut Canvas, o: &Order) {
    let Some((x, y, z)) = c.marks.iter().find(|m| m.kind == MarkKind::Entry).map(|m| m.at) else { return };
    let door = |a: i32| fast()[id(c.get(a, y, z + 1)) as usize].kind == Kind::Door;
    let bare = |k: i32| { let (w, f) = (c.get(x + k, y + 1, z + 1), c.get(x + k, y + 1, z)); !door(x + k) && w != KEEP && !passable(w) && (f == KEEP || f == AIR) };
    if let Some(k) = [1, -1, 2, -2].into_iter().find(|k| door(x) && bare(*k)) {
        // (no dice: the same building is to come out of the same order)
        c.prop(p::DOOR_BOARD, (x + k) as f32 + 0.5, y as f32 + 1.02, z as f32 + 0.965, 0.0, o.culture, o.tier, o.seed as u32);
    }
}

/// The hours, on a board beside the door, on whichever side there is a wall for it and no lamp in front.
fn board(c: &mut Canvas, o: &Order) {
    let Some(((x, y, z), d)) = front(c) else { return };
    let boxes: Vec<[f32; 6]> = c.props.iter().map(crate::life::space::prop_box).collect();
    let [wide, high, _] = crate::world::props::DEFS[p::DOOR_BOARD as usize].size.map(|v| v / 32.0);
    // (out of the door, and along the wall)
    let (n, r) = (DIR[d], DIR[(d + 1) % 4]);
    let hangs = |(a, b): (i32, i32)| {
        let (w, f) = (c.get(a - n.0, y + 1, b - n.1), c.get(a, y + 1, b));
        let wall = fast()[id(c.get(a - n.0, y, b - n.1)) as usize].kind != Kind::Door && w != KEEP && !passable(w);
        // (where the front is clad with boards it hangs on those)
        let clad = passable(f) && crate::life::space::leaves(f) == 1 << ((d + 2) % 4);
        // (nor does it hang over whatever else is on that wall: some doors have somebody beside them who asks what one wants)
        let (px, pz, w) = (a as f32 + 0.5 - n.0 as f32 * 0.4, b as f32 + 0.5 - n.1 as f32 * 0.4, wide * 0.5);
        let (wx, wz) = if n.0 == 0 { (w, 0.1) } else { (0.1, w) };
        let bare = !boxes.iter().any(|q| q[0] < px + wx && q[3] > px - wx && q[2] < pz + wz && q[5] > pz - wz && q[1] < y as f32 + 1.02 + high && q[4] > y as f32 + 1.02);
        (wall && bare && (f == KEEP || f == AIR || clad)).then_some((a, b, if clad { 0.465 - LINING } else { 0.465 }))
    };
    // (where columns stand to either side of it there may be no wall for it but farther along, or one step out)
    let along = [1, -1, 2, -2, 3, -3, 4, -4, 5, -5];
    let side = (0..3).flat_map(|out| along.map(|k| (x + r.0 * k + n.0 * out, z + r.1 * k + n.1 * out))).find_map(hangs);
    if let Some((a, b, off)) = side {
        // (no dice: the same building is to come out of the same order)
        c.prop(p::DOOR_BOARD, a as f32 + 0.5 - n.0 as f32 * off, y as f32 + 1.02, b as f32 + 0.5 - n.1 as f32 * off, d as f32, o.culture, o.tier, o.seed as u32);
    }
}

fn raise_shell(c: &mut Canvas, sh: &mut Shell, r: &mut Rng) {
    super::shell::raise(c, sh, r);
}

pub fn bulk_of(sh: &Shell) -> Vec<Bulk> {
    let s = &sh.st;
    let col = |i: Id| tex::mean(fast()[i as usize].layers[1]);
    let (wall, roof) = (col(if sh.storeys() > 1 { s.upper } else { s.wall }), col(s.roof));
    let mut v = vec![];
    for w in &sh.wings {
        let (y0, y1) = (sh.ys[w.from as usize], sh.ys[w.to as usize] + 1);
        let i = if w.round || w.cut > 1 { 1 } else { 0 };
        v.push(Bulk { lo: [w.x0 + i, y0.min(0), w.z0 + i], hi: [w.x1 + 1 - i, y1, w.z1 + 1 - i], taper: 0.0, wall, roof, windows: true });
        let (gw, gd) = w.size();
        let half = gw.min(gd) as f32 * 0.5;
        let (h, t) = match w.roof {
            Roof::Gable | Roof::Hip | Roof::Swept | Roof::Barn => (half, 0.8),
            Roof::Steep => (half * 1.9, 0.9),
            Roof::Low | Roof::Mansard | Roof::Vault | Roof::Saw => (half * 0.6, 0.6),
            Roof::Spire => (half * 4.0, 1.0),
            Roof::Dome => (half * 1.2, 0.55),
            Roof::Onion => (half * 2.2, 0.8),
            _ => (1.0, 0.0),
        };
        let e = if h > 1.5 { 1 } else { 0 };
        v.push(Bulk { lo: [w.x0 - e, y1, w.z0 - e], hi: [w.x1 + 1 + e, y1 + h.round().max(1.0) as i32, w.z1 + 1 + e], taper: t, wall: roof, roof, windows: false });
    }
    v
}

/// Some places choose their own materials whatever the street looks like.
fn adapt(s: &mut Style, a: u16, r: &mut Rng) {
    let old = !matches!(s.culture, METRO | KURO | OSSU | HUSK);
    match a {
        BARN | STABLE | COOP if old => {
            let w = match s.culture { HEARTH if s.tier >= 1 => [RED_LACQUER, SPRUCE, OAK][r.below(3)], CROWN => BROWN_BRICK, YUKI | GRAU => DARK_OAK, _ => GREY_WOOD };
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.frame = if w == RED_LACQUER { PLASTER_WHITE } else { s.frame };
            s.trim = if w == RED_LACQUER { PLASTER_WHITE } else { s.trim };
            s.inner = SPRUCE;
        }
        FACTORY | FOUNDRY | WAREHOUSE | GENERATOR | BREWERY | SAWMILL if s.culture != OSSU => {
            let w = match (s.culture, s.tier) { (KURO, _) => CORRUGATED, (SALT, _) => CORRUGATED_RUST, (YUKI, _) => SPRUCE, (_, 0) => CORRUGATED_RUST, (DEEP, _) => DARK_BRICK, _ => [RED_BRICK, BROWN_BRICK, DARK_BRICK][r.below(3)] };
            (s.wall, s.upper, s.gable) = (w, w, w);
            s.win = Win::Grid;
            s.edge = Edge::Quoin;
            s.frame = if s.culture == KURO { STEEL_DARK } else { CONCRETE };
            s.shutter = AIR;
            if s.culture != YUKI {
                s.roof = if s.culture == CROWN { ROOF_SLATE } else { CORRUGATED };
            }
        }
        HOSPITAL | CLINIC if s.tier >= 1 && s.culture != OSSU => {
            let w = if matches!(s.culture, METRO | KURO) { CLAD_WHITE } else { PLASTER_WHITE };
            s.wall = w;
            if fast()[s.upper as usize].kind != Kind::Glass && !matches!(s.upper, FRAME | FRAME_CROSS | FRAME_DIAG) {
                s.upper = w;
            }
            s.inner = PLASTER_WHITE;
            s.floor = TILE_WHITE;
            s.floor_up = TILE_WHITE;
        }
        SCHOOL if old => {
            s.wall = if s.culture == CROWN || s.culture == HEARTH { RED_BRICK } else { s.wall };
        }
        FIRE_STATION => {
            s.wall = if s.culture == KURO { CLAD_RED } else { RED_BRICK };
            if fast()[s.upper as usize].kind != Kind::Glass {
                s.upper = s.wall;
            }
        }
        CAFE | RESTAURANT | TAVERN | INN => {
            // rooms people choose to sit in are warmer than the ones they live in
            s.inner = match s.culture { KURO => CLAD_BLACK, METRO => [BRICK_IN, PLASTER_RED, PLASTER_GREEN][r.below(3)], OSSU => PLASTER_RED, YUKI => s.inner, _ => [PLASTER_RED, PANEL_OAK, PANEL_DARK, WAINSCOT][r.below(4)] };
            s.floor = match s.culture { METRO | CROWN => [OAK, PARQUET, TILE_CHECK][r.below(3)], KURO => TERRAZZO, OSSU | YUKI => s.floor, _ => if s.tier >= 2 { DARK_OAK } else { s.floor } };
            s.lamp_in = if matches!(s.culture, METRO | KURO) { st(LAMP_WARM, shape::CEIL) } else { s.lamp_in };
        }
        GREENHOUSE => {
            s.wall = GLASS;
            s.upper = GLASS;
            s.glass = GLASS;
            s.roof = GLASS;
            s.gable = GLASS;
            s.edge = Edge::Quoin;
            s.frame = if old { IRON } else { STEEL_DARK };
            s.trim = s.frame;
            s.win = Win::Ribbon;
            s.floor = PATH;
            s.vines = 0.0;
        }
        BANK | COURTHOUSE | MUSEUM | LIBRARY | TOWN_HALL | GUILDHALL | THEATRE if s.tier >= 1 => {
            if s.culture == CROWN {
                s.wall = [LIMESTONE_BRICK, MARBLE_BRICK, YELLOW_BRICK][r.below(3)];
                s.roof = [ROOF_COPPER, ROOF_SLATE, ROOF_RED][r.below(3)];
            }
            s.inner = match s.culture { CROWN | METRO => PANEL_WHITE, KURO => CLAD_WHITE, OSSU | YUKI => s.inner, _ => PANEL_DARK };
            s.floor = match s.culture { YUKI => s.floor, KURO => TERRAZZO, OSSU => TILE_MOSAIC, _ => [MARBLE, TILE_CHECK][r.below(2)] };
        }
        CLUB | CASINO | ARCADE => {
            s.inner = if s.culture == KURO { CLAD_BLACK } else { PLASTER_RED };
            s.floor = if s.culture == KURO || s.culture == METRO { BLACK_MARBLE } else { CARPET_RED };
            s.lamp_in = st([NEON_BAR_PINK, NEON_BAR_VIOLET, NEON_BAR_CYAN][r.below(3)], shape::CEIL);
        }
        BATHHOUSE => {
            s.inner = if s.culture == YUKI { s.inner } else { TILE_TEAL };
            s.floor = s.wet;
        }
        PRISON | WATCH_HOUSE | BARRACKS if s.tier <= 2 => {
            s.wall = match s.culture { METRO | KURO => CONCRETE_DARK, OSSU => SANDSTONE_BRICK, YUKI => s.wall, _ => STONE_BRICK };
            s.shutter = AIR;
        }
        _ => {}
    }
}
const BRICK_IN: Id = BROWN_BRICK;

type Body = (i32, i32, i32, i32);

fn masses(a: &Arch, o: &Order, m: Mass, st: &Style, b: Body, floors: i32, r: &mut Rng) -> Vec<Wing> {
    let (x0, z0, x1, z1) = b;
    let (w, d) = (x1 - x0 + 1, z1 - z0 + 1);
    let roof = a.roof.unwrap_or_else(|| {
        let v = st.roofs[r.below(3)];
        // a pitched roof on a tower block looks lost
        if floors >= 5 && matches!(v, Roof::Gable | Roof::Steep | Roof::Barn | Roof::Low) { if st.culture == CROWN { Roof::Mansard } else { Roof::Hip } } else { v }
    });
    let flat = matches!(roof, Roof::Flat | Roof::Crown);
    let tip = match st.culture { CROWN => [Roof::Dome, Roof::Spire, Roof::Onion][r.below(3)], OSSU => Roof::Dome, METRO | KURO => Roof::Flat, YUKI => Roof::Swept, _ => Roof::Spire };
    let full = Wing::new(x0, z0, x1, z1, floors, roof);
    let side = r.chance(0.5);
    let mut v = vec![];
    match m {
        Mass::Box | Mass::Row | Mass::Hall | Mass::Special => {
            v.push(full);
            // upper storeys leaning out over the street
            if floors >= 2 && matches!(st.culture, HEARTH | GRAU) && st.tier <= 2 && a.front != Front::Grand && !o.attached[0] && r.chance(0.5) {
                v[0].to = 1;
                v[0].roof = Roof::None;
                v.push(Wing { from: 1, ..Wing::new(x0, z0 - 1, x1, z1, floors, roof) });
            } else if w >= 9 && d >= 8 && matches!(roof, Roof::Gable | Roof::Steep) && a.front != Front::Shop && r.chance(0.6) {
                // a cross gable facing the street
                let c = (x0 + x1) / 2 + r.int(-1, 1);
                let half = if w >= 13 { 3 } else { 2 };
                v.push(Wing::new(c - half, z0 - 1, c + half, (z0 + z1) / 2 + 1, floors, roof));
            }
        }
        Mass::Ell => {
            let dd = (d * 3 / 5).max(7).min(d);
            let ww = (w / 2).max(6).min(w);
            v.push(Wing::new(x0, z0, x1, z0 + dd - 1, floors, roof));
            if d - dd >= 3 {
                let (a0, a1) = if side { (x0, x0 + ww - 1) } else { (x1 - ww + 1, x1) };
                v.push(Wing::new(a0, z0 + 1, a1, z1, (floors - r.int(0, 1)).max(1), roof));
            }
        }
        Mass::Tee => {
            let dd = (d * 3 / 5).max(7).min(d);
            let c = (x0 + x1) / 2;
            let half = (w / 5).max(3);
            v.push(Wing::new(x0, z0, x1, z0 + dd - 1, floors, roof));
            if d - dd >= 3 {
                v.push(Wing::new(c - half, z0 + 1, c + half, z1, floors, roof));
            }
        }
        Mass::You => {
            let t = (w / 3).max(6).min(w / 2);
            let back = (d / 2).max(6);
            if w >= 14 && d >= 11 {
                v.push(Wing::new(x0, z1 - back + 1, x1, z1, floors, roof));
                v.push(Wing::new(x0, z0, x0 + t - 1, z1 - 1, floors, roof));
                v.push(Wing::new(x1 - t + 1, z0, x1, z1 - 1, floors, roof));
            } else {
                v.push(full);
            }
        }
        Mass::Pavilions => {
            let t = (w / 5).clamp(5, 8);
            v.push(Wing::new(x0, z0 + 1, x1, z1 - 1, floors, roof));
            let top = if flat { Roof::Flat } else if st.culture == CROWN && r.chance(0.5) { tip } else { Roof::Hip };
            let up = if floors >= 2 { 1 } else { 0 };
            v.push(Wing::new(x0, z0, x0 + t - 1, z1, floors + up, top));
            v.push(Wing::new(x1 - t + 1, z0, x1, z1, floors + up, top));
            if w >= 22 {
                let c = (x0 + x1) / 2;
                v.push(Wing::new(c - 4, z0, c + 4, z1 - 1, floors + up, if st.culture == CROWN || st.culture == OSSU { Roof::Dome } else { top }));
            }
        }
        Mass::Cross => {
            let (cx, cz) = ((x0 + x1) / 2, (z0 + z1) / 2);
            let (hx, hz) = ((w / 4).max(3), (d / 5).max(3));
            v.push(Wing::new(cx - hx, z0, cx + hx, z1, floors, roof));
            v.push(Wing::new(x0, cz - hz, x1, cz + hz, floors, roof));
        }
        Mass::Court => {
            let t = (w.min(d) / 3).clamp(5, 8);
            if w >= t * 2 + 5 && d >= t * 2 + 5 {
                v.push(Wing::new(x0, z0, x1, z0 + t - 1, floors, roof));
                v.push(Wing::new(x0, z1 - t + 1, x1, z1, floors, roof));
                v.push(Wing::new(x0, z0 + 1, x0 + t - 1, z1 - 1, floors, roof));
                v.push(Wing::new(x1 - t + 1, z0 + 1, x1, z1 - 1, floors, roof));
            } else {
                v.push(full);
            }
        }
        Mass::Tower => {
            // podium, shaft, then two setbacks
            let base = (floors / 6).clamp(1, 3);
            let mid = base + (floors - base) * 3 / 5;
            v.push(Wing::new(x0, z0, x1, z1, base, Roof::Flat));
            let i = if w >= 16 { 2 } else { 1 };
            v.push(Wing { from: base, ..Wing::new(x0 + i, z0 + i, x1 - i, z1 - i, mid, Roof::Flat) });
            let j = i + if w >= 18 { 2 } else { 1 };
            v.push(Wing { from: mid, ..Wing::new(x0 + j, z0 + j, x1 - j, z1 - j, floors, if st.culture == CROWN { tip } else { Roof::Flat }) });
        }
        Mass::Twin => {
            let base = (floors / 6).clamp(1, 3);
            let t = (w - 4) / 2;
            if t >= 7 {
                v.push(Wing::new(x0, z0, x1, z1, base, Roof::Flat));
                v.push(Wing { from: base, ..Wing::new(x0, z0 + 1, x0 + t - 1, z1 - 1, floors, Roof::Flat) });
                v.push(Wing { from: base, ..Wing::new(x1 - t + 1, z0 + 1, x1, z1 - 1, (floors * 4 / 5).max(base + 1), Roof::Flat) });
            } else {
                v.push(full);
            }
        }
        Mass::Corner => {
            v.push(full);
            let t = if w >= 14 { 6 } else { 4 };
            let round = matches!(st.culture, CROWN | OSSU) && r.chance(0.5);
            let (a0, a1) = if side { (x0 - 1, x0 + t - 1) } else { (x1 - t + 1, x1 + 1) };
            v.push(Wing { round, ..Wing::new(a0, z0 - 1, a1, z0 + t - 1, floors + 1, tip) });
        }
        Mass::Round => v.push(Wing { round: true, roof: if flat || matches!(roof, Roof::Crown) { roof } else { tip }, ..full }),
        Mass::Oct => {
            let cut = (w.min(d) / 4).max(2);
            v.push(Wing { cut, roof: if matches!(roof, Roof::Gable | Roof::Steep | Roof::Barn) { Roof::Hip } else { roof }, ..full });
        }
        Mass::Step => {
            for f in 0..floors.max(3) {
                let i = f * 2;
                if w - i * 2 < 6 || d - i * 2 < 6 {
                    break;
                }
                let last = f + 1 >= floors.max(3) || w - (i + 2) * 2 < 6 || d - (i + 2) * 2 < 6;
                v.push(Wing { from: f, ..Wing::new(x0 + i, z0 + i, x1 - i, z1 - i, f + 1, if last { tip } else { Roof::Flat }) });
            }
        }
        Mass::Stack => {
            // pods piled a little carelessly
            v.push(Wing::new(x0, z0, x1, z1, 1, Roof::Flat));
            for f in 1..floors {
                let (a, b, c, e) = (r.int(0, 2), r.int(0, 2), r.int(0, 2), r.int(0, 2));
                v.push(Wing { from: f, ..Wing::new(x0 + a, z0 + b, x1 - c, z1 - e, f + 1, Roof::Flat) });
            }
        }
    }
    v
}

// ------------------------------------------------------------------ the lot

struct Lot<'a> {
    c: &'a mut Canvas,
    sh: &'a Shell,
    o: &'a Order,
    b: Body,
}

impl Lot<'_> {
    fn free(&self, x: i32, z: i32) -> bool {
        self.c.inside(x, 1, z) && !self.sh.mask(0, x, z) && self.c.get(x, 1, z) == KEEP && matches!(self.c.get(x, 0, z), KEEP)
    }
    fn prop(&mut self, k: u16, x: f32, y: f32, z: f32, dir: f32, r: &mut Rng) {
        let (c, t) = (self.o.culture, self.o.tier);
        self.c.prop(k, x, y, z, dir, c, t, r.next_u64() as u32);
    }
    /// An open patch of yard of the given size, nearest to `(tx, tz)`.
    fn patch(&self, w: i32, d: i32, tx: i32, tz: i32) -> Option<(i32, i32)> {
        let mut best = None;
        for z in 0..=self.c.d - d {
            for x in 0..=self.c.w - w {
                if (0..d).all(|b| (0..w).all(|a| self.free(x + a, z + b))) {
                    let q = (x + w / 2 - tx).abs() + (z + d / 2 - tz).abs();
                    if best.is_none_or(|(s, _, _)| q < s) {
                        best = Some((q, x, z));
                    }
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }
    /// Put something solid in the yard and claim the ground under it.
    #[allow(clippy::too_many_arguments)]
    fn lay(&mut self, k: u16, w: i32, d: i32, tx: i32, tz: i32, dir: f32, r: &mut Rng) -> bool {
        let Some((x, z)) = self.patch(w, d, tx, tz) else { return false };
        self.prop(k, x as f32 + w as f32 * 0.5, 1.0, z as f32 + d as f32 * 0.5, dir, r);
        for b in 0..d {
            for a in 0..w {
                self.c.put(x + a, 1, z + b, AIR);
            }
        }
        true
    }
}

fn yard(c: &mut Canvas, sh: &Shell, o: &Order, b: Body, r: &mut Rng) {
    let a = &ARCHES[o.arch as usize];
    let sy = &sh.st;
    let entry = c.marks.iter().find(|m| m.kind == MarkKind::Entry).map(|m| m.at).unwrap_or(((b.0 + b.2) / 2, 1, b.1 - 1));
    let (w, d) = (c.w, c.d);
    let mut l = Lot { c, sh, o, b };
    // the way in
    let wide = if matches!(a.front, Front::Grand | Front::Bay) { 2 } else { 0 };
    for z in 0..entry.2.max(1) {
        for x in entry.0 - wide..=entry.0 + wide {
            if l.c.get(x, 0, z) == KEEP {
                l.c.put(x, 0, z, sy.path);
            }
        }
    }
    let feats: Vec<&str> = a.feat.split(',').collect();
    let green = !matches!(o.culture, OSSU | HUSK) || o.tier >= 3;
    let has = |f: &str| feats.contains(&f);
    let (cx, back) = ((b.0 + b.2) / 2, b.3 + 3);
    let old = !matches!(o.culture, METRO | KURO);
    // enclosure
    let deep = l.b.1 >= 4 || d - 1 - l.b.3 >= 5;
    if deep && (has("garden") || has("hedge") || has("paddock") || has("graves") || has("playground")) && o.tier >= 1 || has("paddock") {
        let hedge = has("hedge") && green;
        let from = if l.b.1 >= 4 && !has("paddock") { 0 } else { l.b.3 };
        for z in from..d {
            for x in [0, w - 1] {
                if l.free(x, z) {
                    l.c.put(x, 1, z, if hedge { HEDGE } else { sy.fence });
                }
            }
        }
        for x in 0..w {
            for z in [from, d - 1] {
                if (x - entry.0).abs() > wide + 1 && l.free(x, z) && (z != from || from == 0) {
                    l.c.put(x, 1, z, if hedge { HEDGE } else { sy.fence });
                }
            }
        }
    }
    // the door is flanked by whatever says what this place is
    let door = (entry.0, entry.1, entry.2);
    let face = b.1;
    let wall_y = |k: f32| door.1 as f32 + k;
    for f in &feats {
        match *f {
            "sign" if old || o.culture == METRO => {
                let x = if door.0 + 2 <= b.2 { door.0 + 2 } else { door.0 - 2 };
                l.prop(p::HANG_SIGN, x as f32 + 0.5, wall_y(1.6), face as f32 - 0.5, 1.0, r);
            }
            "pole" => {
                l.prop(p::BARBER_POLE, door.0 as f32 - 0.8, wall_y(0.9), face as f32 - 0.25, 0.0, r);
            }
            "cross" => {
                let y = if sh.storeys() > 1 { sh.ys[1] as f32 + 1.4 } else { wall_y(2.4) };
                l.prop(p::CLINIC_SIGN, door.0 as f32 + 0.5, y, face as f32 - 0.35, 0.0, r);
            }
            "bluelamps" => {
                for x in [door.0 - 1, door.0 + 1] {
                    l.c.put(x, door.1 + 1, face - 1, st(POLICE_LAMP, shape::POST));
                }
            }
            "garden" if green => {
                for z in 0..d {
                    for x in 0..w {
                        if l.free(x, z) && !sh.mask(0, x, z) {
                            l.c.put(x, 0, z, GRASS);
                            let k = r.f32();
                            let near = (0..4).any(|q| sh.mask(0, x + DIR[q].0, z + DIR[q].1));
                            if near && k < 0.5 || k < 0.10 {
                                let v = match o.culture { YUKI => [MOSS, FERN, TULIP, REED], GRAU => [POPPY, FERN, SHORT_GRASS, CORNFLOWER], CROWN => [TULIP, LAVENDER, DAISY, POPPY], SALT => [DRY_GRASS, REED, DAISY, GOLDENROD], _ => [DAISY, POPPY, SUNFLOWER, CORNFLOWER] }[r.below(4)];
                                if v == MOSS { l.c.put(x, 0, z, MOSS) } else { l.c.put(x, 1, z, v) }
                            }
                        }
                    }
                }
                if o.tier <= 2 && old {
                    // a few rows for the kitchen
                    if let Some((x, z)) = {
                        // plants are soft; look for ground rather than emptiness
                        (b.3 + 2 < d - 2).then_some((2, b.3 + 3))
                    } {
                        for q in z..(z + 3).min(d - 1) {
                            for p in x..(x + 5).min(w - 1) {
                                if !sh.mask(0, p, q) && !matches!(fast()[id(l.c.get(p, 1, q)) as usize].kind, Kind::Mat) || l.c.get(p, 1, q) == KEEP {
                                    l.c.put(p, 0, q, FARMLAND);
                                    l.c.put(p, 1, q, st([CARROT, TOMATO, WHEAT][(q - z) as usize % 3], r.int(3, 7) as u16));
                                }
                            }
                        }
                    }
                }
            }
            "flowers" => {
                for x in [door.0 - 2, door.0 + 2] {
                    if l.free(x, face - 1) {
                        l.prop(p::VASE, x as f32 + 0.5, 1.0, face as f32 - 0.5, 0.0, r);
                    }
                }
            }
            "planters" => {
                for x in [door.0 - 2 - wide, door.0 + 2 + wide] {
                    if l.free(x, face - 1) {
                        l.prop(p::POT_PLANT, x as f32 + 0.5, 1.0, face as f32 - 0.5, 0.0, r);
                    }
                }
            }
            "tables" => {
                for i in 0..3 {
                    let tx = door.0 + [-3, 3, 0][i];
                    if let Some((x, z)) = l.patch(3, 2, tx, 1).filter(|q| q.1 < face) {
                        l.prop(p::TABLE, x as f32 + 1.5, 1.0, z as f32 + 1.0, 0.0, r);
                        l.prop(p::CHAIR, x as f32 + 0.5, 1.0, z as f32 + 1.0, 1.0, r);
                        l.prop(p::CHAIR, x as f32 + 2.5, 1.0, z as f32 + 1.0, 3.0, r);
                        for a in 0..3 {
                            for b in 0..2 {
                                l.c.put(x + a, 1, z + b, AIR);
                            }
                        }
                        // shade for those who can afford to sit still
                        if o.tier >= 1 && (0..3).all(|a| l.c.get(x + a, 3, z) == KEEP && l.c.get(x + a, 3, z + 1) == KEEP) {
                            l.prop(p::PARASOL, x as f32 + 1.5, 1.0, z as f32 + 1.0, 0.0, r);
                        }
                    }
                }
            }
            "crates" => for i in 0..r.int(2, 4) { l.lay(p::CRATE_S, 1, 1, if i % 2 == 0 { b.0 } else { b.2 }, back, r.int(0, 3) as f32, r); },
            "barrels" => for _ in 0..r.int(2, 4) { l.lay(p::BARREL, 1, 1, b.2, back, 0.0, r); },
            "sacks" => for _ in 0..3 { l.lay(p::SACK, 1, 1, door.0 + 2, face - 1, r.f32() * 4.0, r); },
            "baskets" => for i in 0..4 { l.lay(p::BASKET, 1, 1, door.0 + [-2, 2, -3, 3][i], face - 1, 0.0, r); },
            "churns" => for _ in 0..3 { l.lay(p::CHURN, 1, 1, door.0 + 2, face - 1, 0.0, r); },
            "logs" => { l.lay(p::LOG_PILE, 2, 1, b.0, back, 0.0, r); }
            "carts" => { l.lay(p::CART, 2, 2, b.2, face - 2, r.int(0, 3) as f32, r); }
            "blocks" => for _ in 0..4 {
                if let Some((x, z)) = l.patch(1, 1, cx + r.int(-4, 4), back) {
                    let m = [MARBLE, LIMESTONE, GRANITE, SANDSTONE][r.below(4)];
                    l.c.put(x, 1, z, m);
                }
            },
            "racks" => for i in 0..2 {
                if let Some((x, z)) = l.patch(1, 1, cx + i * 3 - 1, back) {
                    l.c.put(x, 1, z, st(ST_TANNER, N as u16 | (o.culture as u16) << 2));
                }
            },
            "laundry" => { l.lay(p::LAUNDRY, 3, 1, cx, back, 0.0, r); }
            "bins" => for _ in 0..2 { l.lay(p::TRASH, 1, 1, b.0, face - 1, 0.0, r); },
            "vending" => { l.lay(p::VENDING, 1, 1, b.2, face - 1, 0.0, r); }
            "mailbox" => { l.lay(p::MAILBOX, 1, 1, door.0 - 2, face - 1, 0.0, r); }
            "stools" => for i in 0..3 { l.lay(p::STOOL, 1, 1, door.0 - 2 + i * 2, face - 1, 0.0, r); },
            "targets" => { l.lay(p::TARGET, 2, 1, b.0 + 2, back + 2, 0.0, r); }
            "weapons" => { l.lay(p::WEAPON_RACK, 2, 1, b.2 - 2, back, 0.0, r); }
            "nets" => { l.lay(p::NET, 2, 1, b.0, face - 1, 0.0, r); }
            "anchor" => { l.lay(p::ANCHOR, 1, 1, b.2, face - 1, 0.0, r); }
            "boats" => { l.lay(p::BOAT, 2, 4, cx, back, 0.0, r); }
            "statues" => for x in [door.0 - 3 - wide, door.0 + 3 + wide] { l.lay(p::STATUE, 1, 1, x, face - 3, 0.0, r); },
            "fountain" => { l.lay(p::FOUNTAIN, 3, 3, door.0, 2, 0.0, r); }
            "flags" => for x in [door.0 - 4 - wide, door.0 + 4 + wide] { l.lay(p::FLAG, 1, 1, x, face - 2, 0.0, r); },
            "lanterns" => for z in (1..face - 1).step_by(3) {
                for x in [door.0 - 2, door.0 + 2] {
                    if l.free(x, z) {
                        l.c.put(x, 1, z, st(if o.culture == YUKI { STONE_BRICK } else { sy.frame }, shape::WALL));
                        l.c.put(x, 2, z, id(sy.lamp));
                    }
                }
            },
            "braziers" => for x in [door.0 - 3, door.0 + 3] { l.lay(p::BRAZIER, 1, 1, x, face - 2, 0.0, r); },
            "torii" if o.culture == YUKI && face >= 5 => {
                for x in [door.0 - 2, door.0 + 2] {
                    for y in 1..=5 {
                        l.c.put(x, y, 1, st(RED_LACQUER, shape::POST));
                    }
                }
                for x in door.0 - 3..=door.0 + 3 {
                    l.c.put(x, 6, 1, RED_LACQUER);
                    l.c.put(x, 7, 1, st(ROOF_BLACK, if x == door.0 - 3 { shape::STAIR + E as u16 } else if x == door.0 + 3 { shape::STAIR + W as u16 } else { shape::SLAB }));
                    if (x - door.0).abs() < 2 {
                        l.c.put(x, 4, 1, st(RED_LACQUER, shape::BEAM_X));
                    }
                }
            }
            "pond" => if let Some((x, z)) = l.patch(3, 2, b.0, back) {
                for a in 0..3 {
                    for q in 0..2 {
                        l.c.put(x + a, 0, z + q, WATER);
                        l.c.put(x + a, -1, z + q, SAND);
                    }
                }
                l.c.put(x, 1, z, LILY);
            },
            "pool" if o.tier >= 3 => if let Some((x, z)) = l.patch(6, 3, cx, d - 3) {
                for a in 0..6 {
                    for q in 0..3 {
                        let rim = a == 0 || a == 5 || q == 0 || q == 2;
                        l.c.put(x + a, 0, z + q, if rim { TILE_WHITE } else { WATER });
                        l.c.put(x + a, -1, z + q, TILE_TEAL);
                        l.c.put(x + a, 1, z + q, AIR);
                    }
                }
            },
            "playground" => {
                l.lay(p::SLIDE, 1, 3, b.0 + 3, back + 1, 0.0, r);
                l.lay(p::SWING, 3, 2, b.2 - 3, back + 1, 0.0, r);
            }
            "graves" => for z in (b.3 + 2..d - 1).step_by(2) {
                for x in (1..w - 1).step_by(2) {
                    if l.free(x, z) && r.chance(0.7) {
                        l.prop(p::TOMBSTONE, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0, r);
                        l.c.put(x, 1, z, AIR);
                    }
                }
            },
            "paddock" => {
                if let Some((x, z)) = l.patch(1, 1, cx, d - 3) {
                    l.c.put(x, 1, z, st(ST_TROUGH, N as u16 | (o.culture as u16) << 2));
                }
                l.lay(p::HAY_PILE, 1, 1, b.0 + 1, d - 3, 0.0, r);
            }
            "vines" => for z in (b.3 + 3..d - 1).step_by(2) {
                for x in 1..w - 1 {
                    if l.free(x, z) {
                        l.c.put(x, 0, z, FARMLAND);
                        l.c.put(x, 1, z, st(TOMATO, 7));
                    }
                }
            },
            "trees" => {}
            "dish" => {
                if let Some(g) = sh.wings.iter().max_by_key(|g| g.to) {
                    if matches!(g.roof, Roof::Flat) {
                        l.prop(p::DISH, g.x1 as f32 - 1.5, sh.ys[g.to as usize] as f32 + 1.0, g.z1 as f32 - 1.5, 2.0, r);
                    }
                }
            }
            "vane" => {
                let g = sh.wings[0];
                let (x, z) = ((g.x0 + g.x1) / 2, (g.z0 + g.z1) / 2);
                let top = (0..l.c.h).rev().find(|y| !matches!(l.c.get(x, *y, z), KEEP | AIR));
                if let Some(t) = top {
                    l.prop(p::VANE, x as f32 + 0.5, t as f32 + 0.6, z as f32 + 0.5, 0.0, r);
                }
            }
            "tank" => if let Some((x, z)) = l.patch(4, 4, b.2, back).or_else(|| l.patch(3, 3, b.2, back)) {
                let m = if o.culture == DEEP { COPPER } else { STEEL };
                let h = 5;
                l.c.turn(x as f32 + 1.0, 1, z as f32 + 1.0, h, 1.0, |_| 1.5, m, None);
                l.c.put(x + 1, 1 + h, z + 1, st(m, shape::SLAB));
            },
            "stack" => stack(&mut l, sy, r),
            "clock" => clock(&mut l, r),
            "bell" => bell(&mut l, sy, r),
            "neon" => neon(&mut l, r),
            "marquee" => {
                for x in door.0 - 4..=door.0 + 4 {
                    for z in face - 2..face {
                        if matches!(l.c.get(x, door.1 + 3, z), KEEP | AIR) {
                            l.c.put(x, door.1 + 3, z, if (x + z) % 2 == 0 { st(LAMP_WARM, shape::SLAB) } else { st(sy.trim_solid(), shape::SLAB) });
                        }
                    }
                }
            }
            "escape" => escape(&mut l),
            "cables" => {
                for y in 1..sh.ys[sh.storeys() as usize] {
                    let (x, z) = (b.2 + 1, b.3 - 2);
                    if matches!(l.c.get(x, y, z), KEEP | AIR) {
                        l.c.put(x, y, z, st(PIPES, shape::PANEL + W as u16));
                    }
                }
            }
            "watchtowers" => {
                for (x, z) in [(1, 1), (w - 4, 1), (1, d - 4), (w - 4, d - 4)] {
                    for (a, q) in [(0, 0), (2, 0), (0, 2), (2, 2)] {
                        for y in 1..=6 {
                            l.c.put(x + a, y, z + q, st(sy.frame, shape::POST));
                        }
                    }
                    for a in 0..3 {
                        for q in 0..3 {
                            l.c.put(x + a, 7, z + q, sy.floor_up);
                            l.c.put(x + a, 11, z + q, st(sy.roof, shape::SLAB));
                            if a != 1 || q != 1 {
                                l.c.put(x + a, 8, z + q, sy.fence);
                            }
                        }
                    }
                    for (a, q) in [(0, 0), (2, 0), (0, 2), (2, 2)] {
                        for y in 9..=10 {
                            l.c.put(x + a, y, z + q, st(sy.frame, shape::POST));
                        }
                    }
                    l.c.put(x + 1, 10, z + 1, sy.lamp_in);
                }
            }
            "wire" => {
                for x in 0..w {
                    for z in 0..d {
                        if (x == 0 || z == 0 || x == w - 1 || z == d - 1) && (x - door.0).abs() > 2 {
                            for y in 1..=3 {
                                if l.c.get(x, y, z) == KEEP {
                                    l.c.put(x, y, z, if y < 3 { sy.wall_solid() } else { st(BARS, shape::PANE) });
                                }
                            }
                        }
                    }
                }
            }
            "wheel" => {
                // the race runs along the east wall; the wheel itself is animated
                let x = b.2 + 2;
                for z in 0..d {
                    for a in 0..2 {
                        if x + a < w {
                            l.c.put(x + a, 0, z, WATER);
                            l.c.put(x + a, -1, z, WATER);
                            l.c.put(x + a, -2, z, COBBLE);
                            for y in 1..=3 {
                                l.c.put(x + a, y, z, AIR);
                            }
                        }
                    }
                }
                l.c.mark(MarkKind::Machine(1), x, 2, (b.1 + b.3) / 2, E);
            }
            _ => {}
        }
    }
}

fn stack(l: &mut Lot, s: &Style, r: &mut Rng) {
    let big = matches!(ARCHES[l.o.arch as usize].cat, Cat::Craft | Cat::Works) && l.c.w >= 18;
    let m = match s.culture { KURO | METRO => CONCRETE, DEEP => DARK_BRICK, OSSU => SANDSTONE_BRICK, _ => RED_BRICK };
    let top = l.sh.ys[l.sh.storeys() as usize] + if big { 15 } else { 7 };
    let (x, z) = if r.chance(0.5) { (l.b.2 - 2, l.b.3 - 2) } else { (l.b.0 + 2, l.b.3 - 2) };
    // start at the first storey the stack can pass without stopping a stair
    let from = l.sh.ys[l.sh.storeys() as usize];
    if big {
        l.c.turn(x as f32, from, z as f32, top - from, 1.0, move |y| 1.75 - y * 0.012, m, None);
        for y in [top - 1, top - 5] {
            for (dx, dz) in DIR {
                l.c.put(x + dx * 2, y, z + dz * 2, st(if s.culture == KURO { HAZARD } else { LIMESTONE_BRICK }, shape::SLAB));
            }
        }
        l.c.put(x, top, z, AIR);
    } else {
        for y in from..top {
            l.c.put(x, y, z, m);
        }
        l.c.put(x, top, z, st(m, shape::WALL));
    }
    l.c.mark(MarkKind::Smoke, x, top + 1, z, 0);
}

fn clock(l: &mut Lot, r: &mut Rng) {
    // on the tallest wing, looking at the street
    let sh = l.sh;
    let Some(g) = sh.wings.iter().max_by_key(|g| (g.to, g.size().0 < 9)) else { return };
    let y = sh.ys[g.to as usize] - 4;
    let (cx, z) = ((g.x0 + g.x1 + 1) as f32 * 0.5, g.z0);
    for x in cx as i32 - 1..=cx as i32 + 1 {
        for k in 0..3 {
            if l.c.get(x, y + k, z) != KEEP {
                l.c.put(x, y + k, z, sh.st.upper_solid());
                l.c.put(x, y + k, z - 1, AIR);
            }
        }
    }
    l.prop(p::TOWER_CLOCK, cx, y as f32, z as f32 - 0.12, 0.0, r);
}

fn bell(l: &mut Lot, s: &Style, r: &mut Rng) {
    let g = l.sh.wings[0];
    let (x, z) = ((g.x0 + g.x1) / 2, (g.z0 + g.z1) / 2);
    let Some(t) = (0..l.c.h).rev().find(|y| !matches!(l.c.get(x, *y, z), KEEP | AIR)) else { return };
    let m = s.trim_solid();
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        for y in t - 1..=t + 3 {
            l.c.put(x + a, y, z + b, st(m, shape::POST));
        }
    }
    for a in -1..=1 {
        for b in -1..=1 {
            l.c.put(x + a, t, z + b, m);
        }
    }
    l.c.turn(x as f32, t + 4, z as f32, 4, 0.0, |y| 2.4 * (1.0 - y / 4.4), s.roof, Some(st(GOLD, shape::THIN)));
    l.prop(p::BELL, x as f32 + 0.5, t as f32 + 2.2, z as f32 + 0.5, 0.0, r);
}

fn neon(l: &mut Lot, r: &mut Rng) {
    let sh = l.sh;
    let top = sh.ys[sh.storeys() as usize];
    let m = [NEON_BAR_PINK, NEON_BAR_CYAN, NEON_BAR_VIOLET][r.below(3)];
    let z = l.b.1 - 1;
    for x in l.b.0..=l.b.2 {
        for y in [top, sh.ys[1]] {
            if matches!(l.c.get(x, y, z), KEEP | AIR) || fast()[id(l.c.get(x, y, z)) as usize].kind == Kind::Mat {
                l.c.put(x, y, z, st(m, shape::PLATE + S as u16));
            }
        }
    }
    for y in 1..top {
        for x in [l.b.0, l.b.2] {
            if matches!(l.c.get(x, y, z), KEEP | AIR) {
                l.c.put(x, y, z, st(m, shape::PLATE + S as u16));
            }
        }
    }
    // the name in lights
    let cx = (l.b.0 + l.b.2) / 2;
    let big = [NEON_PINK, NEON_CYAN, NEON_YELLOW, NEON_FRAME][r.below(4)];
    if sh.storeys() > 1 || top >= 6 {
        for x in cx - 2..=cx + 2 {
            for y in top - 2..top {
                l.c.put(x, y, z, st(big, shape::PANEL + S as u16));
            }
        }
    }
}

/// Iron landings and ladders down the side wall.
fn escape(l: &mut Lot) {
    let sh = l.sh;
    let x = l.b.2 + 1;
    let z = (l.b.1 + l.b.3) / 2;
    if x + 1 >= l.c.w || sh.attached[E] {
        return;
    }
    for f in 1..sh.storeys() {
        let y = sh.ys[f as usize];
        for a in 0..2 {
            for b in -2..=2 {
                if matches!(l.c.get(x + a, y, z + b), KEEP | AIR) {
                    l.c.put(x + a, y, z + b, st(GRATE, shape::SLAB_TOP));
                }
                if a == 1 && l.c.get(x + a, y + 1, z + b) == KEEP {
                    l.c.put(x + a, y + 1, z + b, st(BARS, shape::PANE));
                }
            }
        }
        for k in sh.ys[f as usize - 1] + 1..=y {
            l.c.put(x, k, z + 2, st(LADDER, W as u16));
        }
        l.c.put(x - 1, y + 1, z, st(sh.st.door, E as u16));
        l.c.put(x - 1, y + 2, z, st(sh.st.door, E as u16 | 8));
        for h in 1..=2 {
            l.c.put(x, y + h, z, AIR);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever comes to a shop can read by the door when it is open, wherever the door is: behind a porch, across a yard, between
    /// columns. And so at a house somebody has made one of.
    #[test]
    fn a_board_beside_every_door() {
        let (mut n, mut none) = (0, vec![]);
        for arch in 0..crate::civ::arch::COUNT as u16 {
            let home = ARCHES[arch as usize].cat == Cat::Home;
            // (the two great works have a clock over the gate, and no board)
            if !home && !keeps_hours(arch) || crate::civ::own::great::is_great(arch) {
                continue;
            }
            for culture in (0..9u8).filter(|c| builds(*c, arch)) {
                let o = Order { arch, culture, tier: ARCHES[arch as usize].tier.0, seed: 7 + arch as u64, attached: [false; 4], w: 0, d: 0, look: culture, wear: 0, fit: None, form: 0, face: 0, high: 0 };
                let o = if home { match room_for(&o, ST_OVEN) { Some(f) => Order { fit: Some(f), ..o }, None => continue } } else { o };
                let c = build(&o).c;
                n += 1;
                let v: Vec<_> = c.props.iter().filter(|q| q.kind == p::DOOR_BOARD).collect();
                assert!(v.len() <= 1, "{} has {}", ARCHES[arch as usize].name, v.len());
                let Some(q) = v.first() else { none.push((ARCHES[arch as usize].name, culture)); continue };
                // (it hangs on something)
                let d = DIR[(-q.yaw / std::f32::consts::FRAC_PI_2).round() as usize % 4];
                let (x, y, z) = (q.pos[0].floor() as i32, (q.pos[1] + 0.1).floor() as i32, q.pos[2].floor() as i32);
                let (wall, here) = (c.get(x - d.0, y, z - d.1), c.get(x, y, z));
                assert!(wall != KEEP && !passable(wall), "the board of {} of {culture} hangs in the air", ARCHES[arch as usize].name);
                // (and on the boards a front is clad with, not behind them)
                let out = (q.pos[0] - x as f32 - 0.5) * -d.0 as f32 + (q.pos[2] - z as f32 - 0.5) * -d.1 as f32;
                assert!(matches!(here, AIR | KEEP) || passable(here) && crate::life::space::leaves(here) != 0 && out < 0.5 - LINING, "the board of {} of {culture} hangs in {}", ARCHES[arch as usize].name, BLOCKS[id(here) as usize].name);
            }
        }
        eprintln!("{n} shops, {} of them without a board: {none:?}", none.len());
        assert!(n > 400 && none.is_empty(), "{none:?}");
    }

    /// Where somebody was laid to rest, or hid what they had, there is a floor to stand on and room to stoop, and hardly
    /// ever has anything else had to make way for it; and in a house that people live in there is neither.
    #[test]
    fn what_was_left_behind_stands_free() {
        let mut n = [0; 2];
        let mut gone = vec![];
        for a in 0..crate::civ::arch::COUNT as u16 {
            let q = &ARCHES[a as usize];
            let Some(culture) = (0..9u8).find(|c| builds(*c, a)) else { continue };
            for seed in 0..5u64 {
                for (look, wear) in [(ELDER, 66 + seed as u8 * 3), (0, 50 + seed as u8 * 9), (0, 30)] {
                    let o = Order { arch: a, culture, tier: q.tier.1.min(3).max(q.tier.0), seed: 71 + seed, attached: [false; 4], w: 0, d: 0, look, wear, fit: None, form: 0, face: 0, high: 0 };
                    let want = bier(&o) as usize + strongbox(&o) as usize;
                    assert!(want < 2 && (wear > 48 || want == 0));
                    if want == 0 {
                        continue;
                    }
                    let p = build(&o);
                    let v: Vec<_> = p.c.props.iter().filter(|q| matches!(q.kind, p::BIER | p::STRONGBOX)).collect();
                    assert_eq!(v.len(), 1, "{}", q.name);
                    n[(v[0].kind == p::BIER) as usize] += 1;
                    let mut was = raise(&o);
                    super::super::wear::age(&mut was.c, &o);
                    gone.extend(was.c.props.iter().filter(|x| !p.c.props.iter().any(|y| (y.kind, y.pos, y.seed) == (x.kind, x.pos, x.seed))).map(|x| (q.name, crate::world::props::DEFS[x.kind as usize].name)));
                    let (x, y, z) = (v[0].pos[0].floor() as i32, v[0].pos[1] as i32, v[0].pos[2].floor() as i32);
                    for (a, b) in round_about(x, z) {
                        assert!((y..y + 2).all(|h| matches!(p.c.get(a, h, b), AIR | KEEP)), "{}: something is on top of it", q.name);
                        assert!(p.c.is_solid(a, y - 1, b) || y == 1, "{}: it hangs in the air at {y}", q.name);
                    }
                }
            }
        }
        eprintln!("{} boxes, {} biers; for them there went {gone:?}", n[0], n[1]);
        assert!(n[0] > 30 && n[1] > 20 && gone.len() * 50 < n[0] + n[1]);
    }
}
