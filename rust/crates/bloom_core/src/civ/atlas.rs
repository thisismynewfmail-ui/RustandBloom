//! Towns as they were laid out when a world began, kept with it.
//!
//! A town follows from the seed, the history and the town planner. The first two are kept
//! with a world; the third is this program, and it changes. Without this, a new kind of shop
//! would move every street in every world already begun, and people would wake up in somebody
//! else's house. So the streets are written down too, once, and buildings, furniture and
//! benches are written by name: a table may be added to anywhere and the old towns still say
//! what they meant.

use super::arch::ARCHES;
use super::canvas::Stand;
use super::history::Kind;
use super::land::Link;
use super::plan::Order;
use super::town::{Lot, Spot, SpotKind, Street, Town};
use crate::color::Rgb;
use crate::world::block::{self, BLOCKS};
use crate::world::far::Mass;
use crate::world::props;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

/// Everything here is plain text with names to it, squeezed. A field added later wants
/// `#[serde(default)]`, and the oldest world will still open.
#[derive(Serialize, Deserialize)]
struct Atlas {
    /// what the numbers in it meant when it was written
    arches: Vec<String>,
    props: Vec<String>,
    blocks: Vec<String>,
    rooms: Vec<String>,
    towns: Vec<Sheet>,
    /// every stretch of road: from which cell of the map to which, how wide, whose, and how high at each end
    #[serde(default)]
    roads: Vec<(u32, u32, f32, u8, f32, f32)>,
    /// the bit of road nearest each town
    #[serde(default)]
    doors: Vec<u32>,
    /// as which of their drawings the scrap works stood there when this was written (`own::mill::numbers::DRAWN`)
    #[serde(default)]
    mills: u16,
}

#[derive(Serialize, Deserialize)]
struct Sheet {
    place: u16,
    culture: u8,
    wealth: f32,
    kind: Kind,
    corner: (i32, i32),
    n: i32,
    radius: f32,
    seed: u64,
    /// runs of the same value: how many, and which
    tile: Vec<(u32, i32)>,
    h2: Vec<(u32, i32)>,
    hold: Vec<(u32, i32)>,
    wet: Vec<(u32, i32)>,
    lots: Vec<Plot>,
    streets: Vec<([f32; 2], [f32; 2], f32, f32)>,
    /// which of `ways` each street is called after, from 1
    #[serde(default)]
    called: Vec<u8>,
    /// how much of a street each is, and what sort
    #[serde(default)]
    sorts: Vec<(u8, u8)>,
    /// what runs over and under them
    #[serde(default)]
    runs: Vec<super::town::Run>,
    #[serde(default)]
    ways: Vec<String>,
    #[serde(default)]
    wards: Vec<super::ward::Ward>,
    /// which of them each few metres belong to
    #[serde(default)]
    chart: Vec<(u32, i32)>,
    kit: Vec<(u16, f32, f32, f32)>,
    trees: Vec<(i32, i32)>,
}

#[derive(Serialize, Deserialize)]
struct Plot {
    arch: u16,
    culture: u8,
    tier: u8,
    seed: u64,
    attached: [bool; 4],
    size: (i32, i32),
    stand: Stand,
    entry: [i32; 3],
    plot: u8,
    geared: bool,
    marked: bool,
    /// the family of building its street kept to
    #[serde(default)]
    look: u8,
    /// how far gone it is
    #[serde(default)]
    wear: u8,
    /// a bench carried in since: which, where in the building, facing
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fit: Option<(u16, [i16; 3], u8)>,
    /// the design it comes from, which sides look on a street, and how many storeys it was to have: a house from before there
    /// was any such thing has none of it, and is drawn as it was
    #[serde(default, skip_serializing_if = "drawn_once")]
    form: (u64, u8, u8),
    /// place, facing, what (0 bed, 1 bench, 2 seat), how many or which, room, storey
    spots: Vec<([f32; 3], u8, u8, u16, u16, u16)>,
    mass: Vec<([f32; 3], [f32; 3], [u8; 3], [u8; 3], f32, bool, bool)>,
}

fn drawn_once(f: &(u64, u8, u8)) -> bool {
    *f == (0, 0, 0)
}

fn runs(v: impl Iterator<Item = i32>) -> Vec<(u32, i32)> {
    let mut r: Vec<(u32, i32)> = vec![];
    for x in v {
        match r.last_mut() {
            Some(l) if l.1 == x => l.0 += 1,
            _ => r.push((1, x)),
        }
    }
    r
}
fn unroll(v: &[(u32, i32)]) -> impl Iterator<Item = i32> + '_ {
    v.iter().flat_map(|(n, x)| std::iter::repeat_n(*x, *n as usize))
}

/// Names of rooms live as long as the program does. There are a few dozen of them.
fn known(n: &str) -> &'static str {
    use parking_lot::Mutex;
    static SEEN: Mutex<Vec<&'static str>> = Mutex::new(vec![]);
    let mut v = SEEN.lock();
    if let Some(s) = v.iter().find(|s| **s == n) {
        return s;
    }
    let s: &'static str = Box::leak(n.to_string().into_boxed_str());
    v.push(s);
    s
}

/// Everything there is on the map, copied out at one moment while people go on adding to it.
pub struct Survey {
    /// each town, and how many of its lots there were
    pub towns: Vec<(std::sync::Arc<Town>, usize)>,
    pub links: Vec<Link>,
    pub doors: Vec<usize>,
}
impl Survey {
    pub fn of(land: &super::land::Land) -> Survey {
        let towns: Vec<_> = land.towns.iter().map(|t| (t.clone(), t.lots.len())).collect();
        Survey { doors: (0..towns.len()).map(|i| land.roads.door(i)).collect(), links: land.roads.links.iter().copied().collect(), towns }
    }
}

/// Write it down.
pub fn write(v: &Survey) -> Result<Vec<u8>, String> {
    let mut rooms: Vec<String> = vec![];
    let mut at: FxHashMap<&'static str, u16> = FxHashMap::default();
    let sheets = v
        .towns
        .iter()
        .map(|(t, lots)| Sheet {
            place: t.place,
            culture: t.culture,
            wealth: t.wealth,
            kind: t.kind,
            corner: (t.x0, t.z0),
            n: t.n,
            radius: t.radius,
            seed: t.seed,
            tile: runs(t.tile.iter().map(|v| v as i32)),
            h2: runs(t.h2.iter().map(|v| v as i32)),
            hold: runs(t.hold.iter().map(|v| v as i32)),
            wet: runs(t.wet.iter().map(|v| v as i32)),
            lots: t
                .lots
                .iter()
                .take(*lots)
                .map(|l| Plot {
                    arch: l.order.arch,
                    culture: l.order.culture,
                    tier: l.order.tier,
                    seed: l.order.seed,
                    attached: l.order.attached,
                    size: (l.order.w, l.order.d),
                    look: l.order.look,
                    wear: l.order.wear,
                    fit: l.order.fit.map(|f| (f.bench, f.at, f.dir)),
                    form: (l.order.form, l.order.face, l.order.high),
                    stand: l.stand,
                    entry: l.entry,
                    plot: l.plot,
                    geared: l.geared,
                    marked: l.marked,
                    spots: l
                        .spots
                        .iter()
                        .map(|s| {
                            let (k, n) = match s.what { SpotKind::Bed(n) => (0, n as u16), SpotKind::Bench(b) => (1, b), SpotKind::Seat => (2, 0) };
                            let r = *at.entry(s.room).or_insert_with(|| {
                                rooms.push(s.room.to_string());
                                rooms.len() as u16 - 1
                            });
                            (s.at, s.dir, k, n, r, s.unit)
                        })
                        .collect(),
                    mass: l.mass.iter().map(|m| (m.lo, m.hi, [m.wall.0, m.wall.1, m.wall.2], [m.roof.0, m.roof.1, m.roof.2], m.taper, m.windows, m.glow)).collect(),
                })
                .collect(),
            streets: t.streets.iter().map(|s| (s.a, s.b, s.half, s.walk)).collect(),
            called: t.streets.iter().map(|s| s.name).collect(),
            sorts: t.streets.iter().map(|s| (s.rank, s.sort)).collect(),
            runs: t.runs.iter().copied().collect(),
            ways: t.ways.iter().cloned().collect(),
            wards: t.wards.iter().cloned().collect(),
            chart: runs(t.chart.iter().map(|v| v as i32)),
            kit: t.kit.iter().copied().collect(),
            trees: t.trees.iter().copied().collect(),
        })
        .collect();
    let a = Atlas {
        arches: ARCHES.iter().map(|a| a.name.to_string()).collect(),
        props: props::DEFS.iter().map(|d| d.name.to_string()).collect(),
        blocks: BLOCKS.iter().map(|b| b.name.to_string()).collect(),
        rooms,
        towns: sheets,
        roads: v.links.iter().map(|l| (l.a as u32, l.b as u32, l.half, l.culture, l.ya, l.yb)).collect(),
        doors: v.doors.iter().map(|d| *d as u32).collect(),
        mills: super::own::mill::numbers::DRAWN,
    };
    Ok(lz4_flex::compress_prepend_size(&serde_json::to_vec(&a).map_err(|e| e.to_string())?))
}

/// What some kinds of building were called in worlds begun before now.
const ONCE: &[(&str, &str)] = &[("motor garage", "machine shop"), ("parking tower", "bicycle tower")];

/// What is read back: the towns, and the roads with whose door is where, if they were written down.
pub type Read = (Vec<Town>, Option<(Vec<Link>, Vec<usize>)>);

/// And read it again, whatever has been added to the tables since.
pub fn read(b: &[u8]) -> Result<Read, String> {
    let v = lz4_flex::decompress_size_prepended(b).map_err(|e| format!("the map of the towns cannot be read: {e}"))?;
    let a: Atlas = serde_json::from_slice(&v).map_err(|e| format!("the map of the towns cannot be read: {e}"))?;
    let now = |old: &[String], find: &dyn Fn(&str) -> Option<u16>| -> Vec<Option<u16>> { old.iter().map(|n| find(n)).collect() };
    let arches = now(&a.arches, &|n| {
        let n = ONCE.iter().find(|o| o.0 == n).map_or(n, |o| o.1);
        ARCHES.iter().position(|x| x.name == n).map(|i| i as u16)
    });
    let props_ = now(&a.props, &|n| props::DEFS.iter().position(|x| x.name == n).map(|i| i as u16));
    let blocks = now(&a.blocks, &|n| block::by_name(n).map(block::id));
    let roads = (!a.doors.is_empty()).then(|| (a.roads.iter().map(|r| Link { a: r.0 as usize, b: r.1 as usize, half: r.2, culture: r.3, ya: r.4, yb: r.5 }).collect(), a.doors.iter().map(|d| *d as usize).collect()));
    let towns = a
        .towns
        .into_iter()
        .map(|t| {
            let lots = t
                .lots
                .into_iter()
                .map(|l| {
                    let gone = || format!("this world has a building in it that the game no longer knows: {}", a.arches.get(l.arch as usize).map_or("?", |s| s.as_str()));
                    let arch = arches.get(l.arch as usize).copied().flatten().ok_or_else(gone)?;
                    Ok(Lot {
                        order: Order { arch, culture: l.culture, tier: l.tier, seed: l.seed, attached: l.attached, w: l.size.0, d: l.size.1, look: l.look, wear: l.wear, fit: l.fit.and_then(|(b, at, dir)| Some(super::plan::Fit { bench: blocks.get(b as usize).copied().flatten()?, at, dir })), form: l.form.0, face: l.form.1, high: l.form.2 },
                        stand: l.stand,
                        spots: l
                            .spots
                            .iter()
                            .map(|(at, dir, k, n, r, unit)| Spot {
                                at: *at,
                                dir: *dir,
                                // (a bench of a sort nobody makes any more is somewhere to sit)
                                what: match k { 0 => SpotKind::Bed(*n as u8), 1 => blocks.get(*n as usize).copied().flatten().map_or(SpotKind::Seat, SpotKind::Bench), _ => SpotKind::Seat },
                                room: a.rooms.get(*r as usize).map_or("", |s| known(s)),
                                unit: *unit,
                            })
                            .collect(),
                        entry: l.entry,
                        mass: l.mass.iter().map(|(lo, hi, w, r, taper, windows, glow)| Mass { lo: *lo, hi: *hi, wall: Rgb(w[0], w[1], w[2]), roof: Rgb(r[0], r[1], r[2]), taper: *taper, windows: *windows, glow: *glow }).collect(),
                        plot: l.plot,
                        geared: l.geared,
                        marked: l.marked,
                    })
                })
                .collect::<Result<Vec<Lot>, String>>()?;
            let mut lots = lots;
            super::own::mill::afresh(&mut lots, a.mills);
            let mut town = Town {
                place: t.place,
                culture: t.culture,
                wealth: t.wealth,
                kind: t.kind,
                x0: t.corner.0,
                z0: t.corner.1,
                n: t.n,
                tile: unroll(&t.tile).map(|v| v as u8).collect(),
                h2: unroll(&t.h2).map(|v| v as i16).collect(),
                hold: unroll(&t.hold).map(|v| v as u8).collect(),
                wet: unroll(&t.wet).map(|v| v != 0).collect(),
                lots: lots.into(),
                streets: t.streets.iter().enumerate().map(|(k, (a, b, half, walk))| Street { a: *a, b: *b, half: *half, walk: *walk, name: t.called.get(k).copied().unwrap_or(0), rank: t.sorts.get(k).map_or(0, |s| s.0), sort: t.sorts.get(k).map_or(0, |s| s.1) }).collect(),
                kit: t.kit.into_iter().filter_map(|(k, x, z, f)| Some((props_.get(k as usize).copied().flatten()?, x, z, f))).collect(),
                trees: t.trees.into(),
                radius: t.radius,
                seed: t.seed,
                wards: t.wards.into(),
                chart: super::grow::Field::all(0, 0),
                ways: t.ways.into(),
                runs: t.runs.into(),
            };
            town.chart = if t.chart.is_empty() { super::ward::chart(&town) } else { unroll(&t.chart).map(|v| v as u8).collect() };
            super::lately::streets(&mut town);
            Ok(town)
        })
        .collect::<Result<Vec<Town>, String>>()?;
    Ok((towns, roads))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::society::tests::world;

    #[test]
    fn towns_come_back_street_for_street() {
        let s = world(5);
        let t0 = std::time::Instant::now();
        let b = write(&Survey::of(&s.land)).expect("written");
        let t1 = std::time::Instant::now();
        let (v, roads) = read(&b).expect("read");
        eprintln!("{} towns in {} KB; {:?} to write, {:?} to read", v.len(), b.len() / 1024, t1 - t0, t1.elapsed());
        assert_eq!(v.len(), s.land.towns.len());
        for (a, b) in s.land.towns.iter().zip(&v) {
            assert!((a.place, a.kind, a.x0, a.z0, a.n, a.seed, a.radius.to_bits()) == (b.place, b.kind, b.x0, b.z0, b.n, b.seed, b.radius.to_bits()));
            assert!(a.tile == b.tile && a.h2 == b.h2 && a.hold == b.hold && a.wet == b.wet && a.trees == b.trees && a.kit == b.kit && a.streets.len() == b.streets.len() && a.wards == b.wards && a.chart == b.chart && a.ways == b.ways && a.runs == b.runs);
            assert_eq!(a.lots.len(), b.lots.len());
            for (x, y) in a.lots.iter().zip(b.lots.iter()) {
                let said = |l: &Lot| format!("{} {:?} {:?} {:?} {:?}", ARCHES[l.order.arch as usize].name, l.order, l.stand, l.entry, (l.plot, l.geared, l.marked));
                assert_eq!(said(x), said(y));
                assert!(x.spots.len() == y.spots.len() && x.spots.iter().zip(&y.spots).all(|(p, q)| p.at == q.at && p.what == q.what && p.room == q.room && p.unit == q.unit && p.dir == q.dir));
                assert_eq!(x.mass.len(), y.mass.len());
            }
        }
        // the roads are where they were, and so are the bridges
        let (links, doors) = roads.expect("roads");
        assert!(doors.iter().enumerate().all(|(i, d)| s.land.roads.door(i) == *d));
        let r = crate::civ::land::Roads::of(&s.land.map, links.into_iter(), doors);
        assert!(r.links.len() == s.land.roads.links.len() && r.near == s.land.roads.near);
        assert!(r.links.iter().zip(s.land.roads.links.iter()).all(|(a, b)| (a.a, a.b, a.half, a.culture, a.ya, a.yb) == (b.a, b.b, b.half, b.culture, b.ya, b.yb)));
    }

    /// Something new in the middle of a table does not turn a bakery into a gallows.
    #[test]
    fn names_and_not_numbers() {
        let s = world(5);
        let t = &s.land.towns[0];
        let b = write(&Survey { towns: vec![(t.clone(), t.lots.len())], links: vec![], doors: vec![] }).expect("written");
        let raw = lz4_flex::decompress_size_prepended(&b).expect("squeezed");
        let mut a: Atlas = serde_json::from_slice(&raw).expect("text");
        // as it would have been written by a game with one kind of building fewer, near the top
        let gone = ARCHES.len() as u16 / 3;
        if a.towns[0].lots.iter().any(|l| l.arch == gone) {
            return;
        }
        a.arches.remove(gone as usize);
        a.towns[0].lots.iter_mut().filter(|l| l.arch > gone).for_each(|l| l.arch -= 1);
        let b = lz4_flex::compress_prepend_size(&serde_json::to_vec(&a).expect("text"));
        let v = read(&b).expect("read").0;
        assert!(t.lots.iter().zip(v[0].lots.iter()).all(|(x, y)| x.order.arch == y.order.arch));
        // and one that has been taken out altogether is named, not guessed at
        a.arches[a.towns[0].lots[0].arch as usize] = "house of cards".into();
        let b = lz4_flex::compress_prepend_size(&serde_json::to_vec(&a).expect("text"));
        assert!(read(&b).err().is_some_and(|e| e.contains("house of cards")));
    }
}
