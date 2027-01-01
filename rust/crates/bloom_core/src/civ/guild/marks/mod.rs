//! Buildings of which there is one to a town.
//!
//! A station, a hospital, a power house, a place where the meat comes from: what a town has to have, large, and what it is
//! known by. All of it is there because somebody needed it, and looks the way it does because of what goes on inside. Each
//! people has a table here, a line to each: what it is, its ground and its storeys, its rooms, who works there, what it
//! counts as when somebody asks what it is good for, how many people want one, where in a town it stands, who draws it.
//!
//! They are drawn with the tools for drawing by hand (`own::kit`); and what is, after all, a house is raised as these people
//! raise houses (`built`), with whatever is different about it.

use super::{raise_as, Twist};
use crate::civ::arch::Arch;
use crate::civ::own::Work;
use crate::world::block::*;
use crate::world::props::p;

pub(super) mod cloth;
pub mod common;
pub mod crown;
pub mod deep;
pub mod floors;
pub mod grau;
pub mod hearth;
pub mod kuro;
pub mod metro;
pub mod ossu;
pub mod salt;
pub mod yuki;

/// Structures, one to a line: constant, name, category, width and depth, storeys, classes, front, height of the ground floor,
/// rooms there and above, staff; what it is like, how many want it, where it stands, who draws it.
macro_rules! marks {
    ($at:expr, $who:expr; $($id:ident $n:literal $cat:ident ($w:literal, $d:literal) $f:literal $t:tt $front:ident $tall:literal $g:literal $u:literal, $staff:literal, $like:ident $want:tt $site:ident $draw:ident;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u16)]
        enum Mx { $($id,)* COUNT }
        $(#[allow(dead_code)] pub const $id: u16 = $at + Mx::$id as u16;)*
        pub const SIZE: usize = Mx::COUNT as usize;
        /// Where the next people's begin.
        pub const END: u16 = $at + SIZE as u16;
        pub const TABLE: [crate::civ::arch::Arch; SIZE] = [$(crate::civ::arch::Arch {
            name: $n, cat: crate::civ::arch::Cat::$cat, w: ($w, $w), d: ($d, $d), floors: ($f, $f), tier: $t, mass: &[crate::civ::arch::Mass::Special], front: crate::civ::shell::Front::$front, tall: $tall,
            roof: None, ground: $g, upper: $u, staff: $staff, feat: "", yard: (0, 0, 0), who: $crate::civ::guild::marks::mask($who),
            own: Some(crate::civ::arch::Own { like: crate::civ::arch::$like, want: $want, site: crate::civ::arch::Site::$site, draw: $draw }),
        }),*];
    };
}
pub(crate) use marks;

/// Who builds it, if all of them do.
pub(super) const ANYBODY: u8 = 99;
pub(super) const fn mask(who: u8) -> u16 {
    if who >= 16 { 0x1FF } else { 1 << who }
}

/// Where the numbers of them begin: behind everything there was before.
pub const START: u16 = crate::civ::own::nest::END;
pub const TABLES: [&[Arch]; 10] = [&metro::TABLE, &crown::TABLE, &hearth::TABLE, &grau::TABLE, &yuki::TABLE, &kuro::TABLE, &deep::TABLE, &salt::TABLE, &ossu::TABLE, &common::TABLE];
/// One past the last of them.
pub const END: u16 = common::END;
/// Is it one of these?
pub fn is_mark(a: u16) -> bool {
    a >= START
}

/// Raise it as these people raise a house, with this much about it that is different; what is drawn by hand comes after that.
pub(super) fn built(k: &mut Work, tw: Twist) {
    let p = raise_as(&k.o, (k.w, k.d), &tw);
    (k.c, k.storeys, k.bulk) = (p.c, p.storeys, p.bulk);
}

// ---------------------------------------------------------------- what several of them have

/// Flags with a joint every so many blocks, over the ground of a rectangle that nobody has built on.
pub(super) fn flags(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), m: Id, joint: Id, every: i32) {
    for z in z0..=z1 {
        for x in x0..=x1 {
            if k.free(x, 0, z) { k.put(x, 0, z, if x.rem_euclid(every) == 0 || z.rem_euclid(every) == 0 { joint } else { m }); }
        }
    }
}
/// Lamps on posts.
pub(super) fn lamps(k: &mut Work, at: &[(i32, i32)], face: f32) {
    for (x, z) in at { k.prop(p::STREET_LAMP, *x as f32 + 0.5, 1.0, *z as f32 + 0.5, face); }
}
/// A tree in a square of earth, with an iron grating round it.
pub(super) fn street_tree(k: &mut Work, x: i32, z: i32, rim: Id) {
    for b in -1..=1 { for a in -1..=1 { k.put(x + a, 0, z + b, if (a, b) == (0, 0) { DIRT } else { rim }); } }
    let t = k.native();
    k.tree(t, x, 1, z);
}
/// A railway carriage along z, or along x: so long, five across with its walls, its floor at the height of the platform. For
/// what stands still: one can get in.
pub(super) fn carriage(k: &mut Work, (x, y, z): (i32, i32, i32), along_x: bool, long: i32, body: Id, band: Id, doors: i32) {
    let at = |i: i32, c: i32| if along_x { (x + i, z + c) } else { (x + c, z + i) };
    for i in 0..long {
        let end = i == 0 || i == long - 1;
        for c in 0..5 {
            let (px, pz) = at(i, c);
            let side = c == 0 || c == 4;
            k.put(px, y - 1, pz, if i % 9 < 3 || i % 9 > 6 { STEEL_DARK } else { st(STEEL_DARK, shape::SLAB_TOP) });
            k.put(px, y, pz, if side || end { band } else { CARPET_GREY });
            for h in 1..=3 {
                // a door in every wall every eight, and windows between
                let door = side && !end && i % 8 == doors;
                let v = if !side && !end { AIR } else if door { if h < 3 { AIR } else { body } } else if h == 2 && (end || i % 4 != 0) { st(GLASS_DARK, shape::PANE) } else if h == 1 { band } else { body };
                k.put(px, y + h, pz, v);
            }
            k.put(px, y + 4, pz, if side { st(body, shape::SLAB) } else { body });
            if !side && !end {
                if i % 6 == 2 { k.soft(px, y + 3, pz, st(LAMP_TUBE, shape::CEIL)); }
            }
        }
        // benches along both walls
        if !end && i % 8 != doors && i % 4 != 1 {
            for c in [1, 3] {
                let (px, pz) = at(i, c);
                let d = match (along_x, c == 1) { (true, true) => S, (true, _) => N, (_, true) => E, _ => W };
                k.put(px, y + 1, pz, st(CARPET_BROWN, shape::PANEL + ((d + 2) % 4) as u16));
            }
        }
    }
}
/// The same as something that moves: nobody gets into that.
pub(super) fn rolling(along_x: bool, long: i32, body: Id, band: Id) -> Vec<([i16; 3], State)> {
    let mut b = vec![];
    for i in 0..long {
        let end = i == 0 || i == long - 1;
        for c in -1..=1 {
            for h in 0..=4 {
                let side = c != 0;
                let s = match h {
                    0 => if i % 9 < 3 || i % 9 > 6 { STEEL_DARK } else { continue },
                    1 | 3 => if side || end { if h == 1 { band } else { body } } else { continue },
                    2 => if side || end { if i % 4 == 0 && !end { body } else { GLASS_DARK } } else { continue },
                    _ => if side { st(body, shape::SLAB) } else { body },
                };
                b.push((if along_x { [i as i16, h as i16, c as i16] } else { [c as i16, h as i16, i as i16] }, s));
            }
        }
    }
    b
}
/// Two rails on sleepers in a bed of gravel, five across, its surface at `y`: along z, or along x.
pub(super) fn track(k: &mut Work, (x, y, z): (i32, i32, i32), along_x: bool, long: i32) {
    for i in 0..long {
        for c in 0..5 {
            let (px, pz) = if along_x { (x + i, z + c) } else { (x + c, z + i) };
            k.put(px, y - 1, pz, CONCRETE_DARK);
            k.put(px, y, pz, if i % 3 == 0 && (1..4).contains(&c) { DARK_OAK } else { GRAVEL });
            k.put(px, y + 1, pz, if c == 1 || c == 3 { st(STEEL, if along_x { shape::CARPET } else { shape::CARPET }) } else { AIR });
            for h in 2..=5 { if k.c.get(px, y + h, pz) != KEEP { k.put(px, y + h, pz, AIR); } }
        }
    }
}
use crate::civ::canvas::KEEP;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::arch::{Cat, ARCHES};
    use crate::civ::canvas::MarkKind;
    use crate::civ::guild::gene::Gene;
    use crate::civ::plan::{build, Order};
    use crate::civ::ways;
    use crate::world::props::Use;

    fn order(arch: u16, tier: u8, seed: u64) -> Order {
        let culture = (0..9u8).find(|c| ARCHES[arch as usize].who >> c & 1 == 1).expect("somebody's");
        Order { arch, culture, tier, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: Gene::of(culture, seed).0, face: 0, high: 0 }
    }

    /// Nobody is called what somebody else is called: a saved town knows a building by its name.
    #[test]
    fn every_name_is_ones_own() {
        for (i, a) in ARCHES.iter().enumerate() {
            assert!(ARCHES[..i].iter().all(|b| b.name != a.name), "two of them are called {}", a.name);
        }
    }

    /// Each of them stands on its ground, can be walked into, has something to work at and nowhere that nobody can get to.
    #[test]
    fn all_of_them_are_in_use() {
        let v: Vec<Order> = (START..END).flat_map(|a| { let t = ARCHES[a as usize].tier; [order(a, t.0, 3), order(a, t.1, 8)] }).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let bad = std::sync::Mutex::new(vec![]);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| loop {
                    let Some(o) = v.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { return };
                    let t0 = std::time::Instant::now();
                    let p = build(o);
                    let ms = t0.elapsed().as_millis();
                    let a = &ARCHES[o.arch as usize];
                    let mut say = |t: String| bad.lock().expect("the list").push(format!("{}, tier {}: {t}", a.name, o.tier));
                    if (p.c.w, p.c.d) != (a.w.0, a.d.0) { say(format!("{} x {}", p.c.w, p.c.d)) }
                    if !p.c.marks.iter().any(|m| m.kind == MarkKind::Entry) { say("no way in".into()) }
                    let lost = ways::lost(&p.c);
                    if !lost.is_empty() { say(format!("nobody gets to {} places, such as {:?}", lost.len(), &lost[..lost.len().min(6)])) }
                    let bench = p.c.b.iter().filter(|s| **s != KEEP && fast()[id(**s) as usize].kind == Kind::Model).count();
                    if bench == 0 && a.cat != Cat::Home { say("nothing to work at".into()) }
                    let beds = p.c.props.iter().filter(|q| matches!(q.def().what, Use::Sleep(_))).count();
                    if a.cat == Cat::Home && beds == 0 { say("no beds".into()) }
                    // (what has fifty storeys may take a little longer)
                    if ms > 4000 + a.floors.1 as u128 * 170 { say(format!("takes {ms} ms to draw")) }
                    eprintln!("{:28} tier {} {:3} x {:3}: {ms:5} ms, {:4} rooms, {beds:4} beds, {bench:4} benches, {} things", a.name, o.tier, p.c.w, p.c.d, p.c.rooms.len(), p.c.props.len());
                });
            }
        });
        let bad = bad.into_inner().expect("the list");
        bad.iter().for_each(|b| eprintln!("{b}"));
        assert!(bad.is_empty(), "{} of them are not in order", bad.len());
    }
}
