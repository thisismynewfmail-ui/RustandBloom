//! What the town has put over it.
//!
//! Nobody wants to look at the works from their kitchen, and so the council has had it clad: in the brick of the street in Meridian, in the panels and the
//! colours of the block in Kurogane, each town in its own. It is a sheet a hand thick on the outside of the walls and no more. Not one stone of the house itself
//! has been moved for it, and indoors everything is as it was. Where something has run down for long enough it has come through, and the chest on the roof and the
//! bones over the door nobody has been able to cover: whatever they fix to those has come off again by the morning.
//!
//! (Only on works that have been put up since towns have designs of their own, `guild::gene`: an old one is what it was. And never on the two great ones.)

use super::numbers::House;
use crate::civ::canvas::*;
use crate::civ::guild::gene::{Gene, Of};
use crate::civ::own::kit::Work;
use crate::noise::fbm2;
use crate::world::block::*;

/// What it is clad in: the wall in two sorts, the piers and the courses, the foot of it as high as somebody reaches, and the roof.
struct Cloth {
    wall: [Id; 2],
    trim: Id,
    foot: Id,
    roof: Id,
    /// a strip of light along the top of the front, where they have such things
    strip: Option<Id>,
}
const fn cloth(wall: [Id; 2], trim: Id, foot: Id, roof: Id, strip: Option<Id>) -> Cloth {
    Cloth { wall, trim, foot, roof, strip }
}
const MERIDIAN: &[Cloth] = &[
    cloth([RED_BRICK, BRICK_LONG], LIMESTONE_BRICK, RUSTIC_GREY, ROOF_ZINC, None),
    cloth([BROWN_BRICK, RED_BRICK], STONE_TRIM, GRANITE, ROOF_SLATE, None),
    cloth([YELLOW_BRICK, BRICK_IVORY], STONE_TRIM, RUSTIC, ROOF_PATINA, None),
    cloth([DARK_BRICK, BROWN_BRICK], CONCRETE, CONCRETE_DARK, ROOF_ZINC, None),
    cloth([BOARD_CONCRETE, CONCRETE], STEEL_DARK, GRANITE, ROOF_SLATE, None),
];
const KUROGANE: &[Cloth] = &[
    cloth([CONCRETE_PANEL, CONCRETE], CLAD_RED, TILE_SLATE, ROOF_ZINC, Some(NEON_BAR_PINK)),
    cloth([CONCRETE_DARK, CORRUGATED], STEEL_DARK, TILE_SLATE, ROOF_ZINC, Some(NEON_BAR_CYAN)),
    cloth([BATTEN_TAR, BATTEN_DARK], RED_LACQUER, NAMAKO, ROOF_BLACK, Some(NEON_BAR_AMBER)),
    cloth([CONCRETE_WHITE, CONCRETE_PANEL], CLAD_BLACK, TILE_SLATE, ROOF_ASH, Some(NEON_BAR_VIOLET)),
    cloth([CLAD_BLACK, CONCRETE_DARK], COPPER, TILE_SLATE, ROOF_TEAL, Some(NEON_BAR_GREEN)),
];

#[derive(Clone, Copy, PartialEq)]
enum What { Wall, Iron, Tile }
/// What of it can be covered: the burnt brick, the plates, the tiles with something in them. (Words, windows, doors, pipes and bones are what they are.)
fn what(s: State) -> Option<What> {
    if s == KEEP || meta(s) != 0 { return None }
    Some(match id(s) {
        BURNT | BURNT_RUN | UMBER | UMBER_RUN | HIDE_BLACK | SLAG => What::Wall,
        IRON_WEEP | IRON_FOOT | IRON_PATCH | IRON_NUMBER | IRON_NUMBER2 | IRON_NUMBER3 => What::Iron,
        TEETH | TEETH_FOOT | TEETH_RUN | TEETH_TOP | BILE | BILE_FOOT | BILE_RUN | BILE_TOP | JET | JET_FOOT | JET_RUN => What::Tile,
        _ => return None,
    })
}

/// Put it on.
pub(super) fn clad(k: &mut Work, h: &House) {
    if h.great || k.o.form == 0 { return }
    let g = Gene(k.o.form);
    let c = g.pick(Of::Hue, if h.kuro { &[0usize, 1, 2, 3, 4] } else { &[0, 1, 2, 3, 4] });
    let c = &if h.kuro { KUROGANE } else { MERIDIAN }[c];
    let (w, d, high) = (k.c.w, k.c.d, k.c.h);
    let seed = (k.o.seed & 0xFFFF) as u32;
    let front = h.intake.1;
    // how high one has to go in each place to have nothing over one's head
    let mut sky = vec![0i32; (w * d) as usize];
    for z in 0..d { for x in 0..w { sky[(z * w + x) as usize] = (1..high).rev().find(|y| { let s = k.c.get(x, *y, z); s != KEEP && s != AIR && full_opaque(s) }).unwrap_or(0); } }
    let open = |s: State| s == KEEP || s == AIR;
    let material = |x: i32, y: i32, z: i32, q: What| -> Option<Id> {
        // where something has run down it for years it has come through; more of it low down, and by the yard
        if fbm2(seed ^ 0xC1AD, (x + z) as f32 * 0.37, y as f32 * 0.09, 2) > 0.31 { return None }
        if y > h.eaves + 1 && y < h.eaves + 12 && q == What::Iron { return Some(c.roof) }
        Some(match q {
            What::Tile => if y < 5 { c.foot } else { c.wall[0] },
            What::Iron => if y < 5 { c.foot } else { c.trim },
            What::Wall => c.wall[(fbm2(seed ^ 0xC1AE, (x - z) as f32 * 0.16, y as f32 * 0.21, 2) > 0.12) as usize],
        })
    };
    let mut put: Vec<(i32, i32, i32, State)> = vec![];
    let mut swap: Vec<(i32, i32, i32, Id, usize)> = vec![];
    for y in 1..high - 1 {
        for z in 0..d {
            for x in 0..w {
                let Some(q) = what(k.c.get(x, y, z)) else { continue };
                for (f, (a, b)) in DIR.iter().enumerate() {
                    let (px, pz) = (x + a, z + b);
                    if px < 0 || pz < 0 || px >= w || pz >= d {
                        // (it stands at the very edge of its ground: there the stone itself is another, and indoors a sheet of the old one is before it)
                        if let Some(m) = material(x, y, z, q) { swap.push((x, y, z, m, f)); }
                        continue;
                    }
                    if !open(k.c.get(px, y, pz)) || y <= sky[(pz * w + px) as usize] && pz >= front { continue }
                    if let Some(m) = material(x, y, z, q) { put.push((px, y, pz, st(m, shape::PLATE + ((f + 2) % 4) as u16))); }
                }
                // ---- and the roof, as far as one sees it from a window over the road
                if y > 9 && y == sky[(z * w + x) as usize] && open(k.c.get(x, y + 1, z)) && material(x, y, z, What::Wall).is_some() { put.push((x, y + 1, z, st(c.roof, shape::CARPET))); }
            }
        }
    }
    for (x, y, z, s) in put { if open(k.c.get(x, y, z)) { k.c.put(x, y, z, s); } }
    for (x, y, z, m, f) in swap {
        let was = k.c.get(x, y, z);
        let (a, b) = DIR[(f + 2) % 4];
        if k.c.get(x + a, y, z + b) == AIR { k.c.put(x + a, y, z + b, st(id(was), shape::PLATE + f as u16)); }
        k.c.put(x, y, z, m);
    }
    // ---- and along the top of the front a light, where the whole street has one
    if let Some(l) = c.strip {
        for (x0, x1) in [(h.intake.0, h.intake.2), (h.store.0, h.store.2)] { for x in x0..=x1 { if open(k.c.get(x, 12, front)) { k.c.put(x, 12, front, st(l, shape::SLAB)); } } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::own::machina::{RECLAIM_YARD, RECYCLER};
    use crate::civ::plan::{build, Order};
    use crate::civ::style::{KURO, METRO};

    /// Indoors nothing is otherwise than it was: every rack, bench, door and way is where it is in a house that nobody has clad. And from the street one sees it.
    #[test]
    fn it_is_only_the_outside() {
        for (arch, culture) in [(RECYCLER, METRO), (RECLAIM_YARD, KURO)] {
            for seed in 0..4u64 {
                let o = Order { arch, culture, tier: (seed % 4) as u8, seed: seed * 91 + 5, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 };
                let (was, now) = (build(&o), build(&Order { form: Gene::of(culture, seed + 1).0, ..o }));
                assert_eq!(was.c.props.len(), now.c.props.len());
                // (what hangs on the outside of it hangs on the new wall now, a hand further out)
                assert!(was.c.props.iter().zip(&now.c.props).all(|(a, b)| a.kind == b.kind && a.yaw == b.yaw && a.seed == b.seed && (a.pos == b.pos || a.pos[1] == b.pos[1] && (a.pos[0] - b.pos[0]).abs() + (a.pos[2] - b.pos[2]).abs() < 0.2)));
                assert!(was.c.marks.len() == now.c.marks.len() && was.c.movers.len() == now.c.movers.len() && was.c.rooms.len() == now.c.rooms.len() && was.c.below == now.c.below);
                let (mut sheets, mut shut) = (0, 0);
                for (a, b) in was.c.b.iter().zip(&now.c.b).filter(|(a, b)| a != b) {
                    sheets += 1;
                    shut += ((*a == KEEP || passable(*a)) && !passable(*b)) as i32;
                }
                // (only the light along the top of the front stands where there was nothing)
                assert!(shut <= if culture == KURO { now.c.w } else { 0 }, "{shut} cells are shut that were open");
                assert!(sheets > 900, "one sees hardly any of it: {sheets}");
                for y in -now.c.below..1 { for z in 0..now.c.d { for x in 0..now.c.w { assert_eq!(was.c.get(x, y, z), now.c.get(x, y, z), "under the street nothing has changed"); } } }
            }
        }
    }
}
