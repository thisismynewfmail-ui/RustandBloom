//! The book of beasts: for each kind the numbers its body is built from, and its colours.
//!
//! Lengths are texels, 32 to a metre, of a grown female in summer. What a male has that she has not
//! hangs on a bone of its own and is drawn in when it is a she; how much larger he is, is under
//! `nature` in `life/beast/nature.rs`.

use super::four::*;
use super::odd::*;
use super::pelt::*;
use super::shop::Reg;
use super::wing::*;
use crate::color::Rgb;
use crate::life::beast::*;

/// What a body is built from.
#[derive(Clone, Copy)]
pub enum Plan {
    Four(Four),
    Bird(Bird),
    Fish(Fish),
    Snake(Snake),
    Bug(Bug),
    Swarm(Swarm),
    /// fineness, width of the bell, length of what hangs from it
    Jelly(f32, f32, f32),
    /// fineness, length, width, shell
    Snail(f32, f32, f32, f32),
    /// made of iron, and by somebody else
    Machine,
}

const BLACK: u32 = 0x1C1816;
const WHITE: u32 = 0xF2EEE4;

fn hexed(c: Rgb, k: u32, t: f32) -> Rgb {
    c.lerp(hx(k), t)
}

// ---- marks that only one kind, or one family, has

fn deer(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Head if a.f.y < -0.45 && a.f.z > 1.2 => hx(WHITE),
        Reg::Tail if a.n.z > 0.2 || a.n.y < -0.2 => hx(WHITE),
        // in velvet until they are grown
        Reg::Horn if l.age == 0 => hexed(c, 0x6A5038, 0.7),
        _ => c,
    }
}
fn boar(a: &At, l: &Look, c: Rgb) -> Rgb {
    if l.age == 0 && matches!(a.reg, Reg::Coat | Reg::Neck) && a.hi > 0.25 {
        // piglets run in stripes
        return if (a.p.y * 0.62 + lumps(a.p * 0.2, l.seed)).rem_euclid(1.6) < 0.7 { hx(0xD8B888) } else { hx(0x7A5230) };
    }
    c
}
fn fleece(a: &At, l: &Look, c: Rgb) -> Rgb {
    if matches!(a.reg, Reg::Coat | Reg::Neck) { c.scale(0.80 + 0.34 * lumps(a.p * 0.62, l.seed)) } else { c }
}
fn wolf(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Coat if a.hi > 0.62 && a.z < 0.30 => hexed(c, 0x3A3836, 0.35 + 0.4 * lumps(a.p * 0.3, l.seed)),
        Reg::Head if a.f.y < -0.05 && a.f.z > 0.55 => hexed(c, 0xD8D0C4, 0.7),
        Reg::Head if a.f.y > 0.3 && a.f.z > 0.6 => hexed(c, 0x5A5450, 0.5),
        _ => c,
    }
}
fn fox(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Head if a.f.y < -0.05 && a.f.z > 0.2 => hx(0xF2EADC),
        Reg::Head if (0.9..1.25).contains(&a.f.z) && a.f.y < 0.3 && a.f.x.abs() > 0.25 => hexed(c, 0x5A3018, 0.6),
        Reg::Neck if a.n.y < -0.3 => hx(0xF2EADC),
        Reg::Ear if a.n.z > 0.2 => hx(BLACK),
        _ => c,
    }
}
fn badger(a: &At, _: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Head {
        let x = a.f.x.abs();
        return if a.f.z < -0.5 { c } else if (0.22..0.72).contains(&x) && a.f.y > -0.35 { hx(BLACK) } else { hx(0xF0ECE2) };
    }
    if matches!(a.reg, Reg::Coat | Reg::Leg | Reg::Neck) && (a.hi < 0.34 || a.reg == Reg::Leg) { hx(0x1E1A18) } else { c }
}
fn wolverine(a: &At, _: &Look, c: Rgb) -> Rgb {
    let band = a.hi + a.z * a.z * 1.6;
    if a.reg == Reg::Coat && (0.56..0.80).contains(&band) && a.n.x.abs() > 0.3 { hx(0xC89A5A) } else if a.reg == Reg::Head && a.f.y > 0.25 && a.f.z < 0.9 { hexed(c, 0xB89868, 0.6) } else { c }
}
fn chamois(a: &At, _: &Look, c: Rgb) -> Rgb {
    if a.reg != Reg::Head { return c }
    if a.f.z > 0.05 && a.f.x.abs() > 0.30 && (a.f.y - 0.12 + a.f.z * 0.22).abs() < 0.22 { hx(0x2A1E18) } else { hexed(c, 0xEADCC4, 0.7) }
}
fn gazelle(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Coat if (0.30..0.46).contains(&a.hi) && a.z < 0.34 && a.n.x.abs() > 0.2 => hx(0x2E1E16),
        Reg::Coat if a.hi < 0.30 => hx(WHITE),
        Reg::Head if a.f.x.abs() > 0.25 && (a.f.y + a.f.z * 0.30 - 0.32).abs() < 0.16 && a.f.z > 0.4 => hx(0x3A2418),
        Reg::Head if a.f.y > 0.1 && a.f.z > 0.3 => hexed(c, 0xEADCC4, 0.55),
        _ => c,
    }
}
fn oryx(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Head => {
            let blaze = a.f.y > 0.25 && a.f.z > 0.2 && a.f.x.abs() < 0.55;
            let cheek = a.f.x.abs() > 0.3 && (a.f.y - 0.45 + a.f.z * 0.42).abs() < 0.24;
            if blaze || cheek { hx(BLACK) } else { hx(WHITE) }
        }
        Reg::Coat if (0.16..0.27).contains(&a.hi) && a.n.x.abs() > 0.2 => hx(0x2E241E),
        Reg::Leg if (0.52..0.86).contains(&a.leg) => hx(0x2A211C),
        _ => c,
    }
}
fn zebra(a: &At, _: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Mane { return if (a.p.y * 0.55 - a.p.z * 0.35).rem_euclid(1.6) < 0.8 { hx(BLACK) } else { hx(WHITE) } }
    c
}
fn tapir(a: &At, l: &Look, c: Rgb) -> Rgb {
    if l.age == 0 { return c }
    // a sheet thrown over the back half
    if a.reg == Reg::Coat && a.z > -0.08 && a.hi > 0.12 { hx(0xE8E4DA) } else { c }
}
fn moose(a: &At, _: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Leg && a.leg < 0.86 { hx(0xA89A86) } else { c }
}
fn giraffe(a: &At, _: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Leg && a.leg < 0.45 { hx(0xE8D8B4) } else { c }
}
fn hide(a: &At, l: &Look, c: Rgb) -> Rgb {
    // skin in folds, deepest where it bends
    let f = lumps(glam::Vec3::new(a.p.x * 0.14, a.p.y * 0.55, a.p.z * 0.24), l.seed);
    let g = lumps(a.p * 0.9, l.seed ^ 3);
    if a.reg == Reg::Horn || a.reg == Reg::Tooth { c } else { c.scale(0.80 + 0.26 * f + 0.12 * g - if f < 0.22 { 0.14 } else { 0.0 }) }
}
fn lynx(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Mane => if a.v > 0.7 { hx(BLACK) } else { hx(0xD8C8AE) },
        Reg::Head if a.f.y < -0.1 && a.f.z > 0.4 => hx(WHITE),
        _ => c,
    }
}
fn cat(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Head if a.f.y < -0.12 && a.f.z > 0.6 => hexed(c, WHITE, 0.8),
        Reg::Head if a.f.x.abs() > 0.2 && (a.f.x.abs() - 0.22 - (1.0 - a.f.z) * 0.1).abs() < 0.09 && (0.8..1.6).contains(&a.f.z) => hexed(c, BLACK, 0.7),
        Reg::Ear if a.n.z > 0.2 && a.v > 0.35 => hx(BLACK),
        _ => c,
    }
}
fn tiger(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Head if a.f.y < 0.0 && a.f.z > 0.5 => hexed(c, WHITE, 0.85),
        Reg::Head if a.f.y > 0.25 && (0.25..0.6).contains(&a.f.z) && a.f.x.abs() > 0.25 => hx(WHITE),
        Reg::Ear if a.n.z > 0.2 => if (0.45..0.7).contains(&a.v) { hx(WHITE) } else { hx(BLACK) },
        _ => cat(a, l, c),
    }
}
fn lion(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Mane => hexed(c, 0x2E1C12, a.v * 0.8 * lumps(a.p * 0.3, l.seed)),
        Reg::Ear if a.n.z > 0.2 => hx(BLACK),
        Reg::Head if a.f.y < -0.12 && a.f.z > 0.6 => hexed(c, 0xEADCC0, 0.7),
        _ => c,
    }
}
fn hyena(a: &At, _: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Head && a.f.z > 0.7 { hexed(c, 0x2A211C, 0.75) } else { c }
}
fn otter(a: &At, _: &Look, c: Rgb) -> Rgb {
    if matches!(a.reg, Reg::Head | Reg::Neck) && (a.f.y < -0.12 || a.n.y < -0.2) { hx(0xD0C0A8) } else { c }
}
fn beaver(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Tooth => hx(0xD87A24),
        // the tail is a paddle of slates
        Reg::Scale => { let (d, b, _) = cells(a.p / 1.3, l.seed); hx(0x3A3230).scale(if b - d < 0.2 { 0.6 } else { 1.0 }) }
        _ => c,
    }
}
fn shell(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg != Reg::Shell { return if a.reg == Reg::Plate { hexed(c, 0xB89A5A, if (a.p.z / 3.4).rem_euclid(1.0) < 0.5 { 0.6 } else { 0.1 }) } else { c } }
    let q = glam::Vec3::new(a.p.x, a.p.y * 0.8, a.p.z) / 6.4;
    let (d, b, _) = cells(q, l.seed & 3);
    // a year to a ring
    if b - d < 0.07 { hx(0x241A12) } else if (d * 7.0).rem_euclid(1.0) < 0.28 { hx(0x4A341E) } else { hexed(hx(0x8A6A36), 0xC8A052, (1.0 - d * 2.0).max(0.0)) }
}
fn croc(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Coat && a.hi > 0.45 {
        // keeled plates in rows along the back
        let (x, z) = ((a.p.x / 2.6).rem_euclid(1.0), (a.p.z / 3.0).rem_euclid(1.0));
        return if x < 0.14 || z < 0.12 { c.scale(0.55) } else if (0.45..0.68).contains(&x) { c.scale(1.22) } else { c.scale(0.92 + 0.16 * lumps(a.p * 0.5, l.seed)) };
    }
    if a.reg == Reg::Head && a.f.y < -0.1 && a.f.z > 1.3 && (a.f.z * 6.0).rem_euclid(1.0) < 0.42 { return hx(0xE4DAC0) }
    c
}
fn monitor(a: &At, l: &Look, c: Rgb) -> Rgb {
    let b = (a.p.z / 4.6 + lumps(a.p * 0.2, l.seed) * 0.3).rem_euclid(1.0) < 0.26;
    if b && matches!(a.reg, Reg::Coat | Reg::Scale | Reg::Neck | Reg::Tail) && a.hi > 0.2 { hexed(c, 0xC8B468, 0.55) } else { c }
}
fn adder(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg != Reg::Scale || a.n.y < -0.2 { return c }
    // a zigzag
    let k = (a.p.z / 4.0).rem_euclid(1.0);
    let x = if k < 0.5 { k * 4.0 - 1.0 } else { 3.0 - k * 4.0 };
    let w = 1.0;
    let _ = l;
    if (a.p.x - x * 0.75).abs() < w * 0.62 && a.n.y > 0.1 { hx(0x201812) } else { c }
}
fn ember(a: &At, l: &Look, c: Rgb) -> Rgb {
    // black, and cracks with the fire behind them
    let (d, b, _) = cells(a.p / 7.0, l.seed);
    if b - d < 0.075 && a.n.y > -0.4 && matches!(a.reg, Reg::Coat | Reg::Neck | Reg::Head | Reg::Scale | Reg::Leg) { hx(0xF08A1E).lerp(hx(0xC83A10), lumps(a.p * 0.4, l.seed)) } else { c }
}
fn scorched(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg != Reg::Scale { return c }
    let z = (a.p.z / 5.0 + lumps(a.p * 0.3, l.seed) * 0.6).rem_euclid(1.0);
    if z < 0.34 && a.n.y > -0.3 { hx(0xD85A1A) } else if z < 0.42 { hx(0xF0B048) } else { c }
}
fn heron(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Head if a.f.y > 0.15 && a.f.z < 0.7 && a.f.x.abs() > 0.2 => hx(0x20242C),
        Reg::Head => hx(WHITE),
        Reg::Neck => if a.n.z < -0.3 && a.p.x.abs() > 0.35 && (a.p.y / 1.8).rem_euclid(1.0) < 0.5 { hx(0x2A2E38) } else { hexed(c, 0xE4E6E8, 0.75) },
        _ => c,
    }
}
fn crane(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Head if a.f.y > 0.4 => hx(0xC8202A),
        Reg::Head => if a.f.x.abs() > 0.4 && a.f.z < 0.3 { hx(WHITE) } else { hx(0x22242A) },
        Reg::Neck => if a.n.z > 0.1 { hx(WHITE) } else { hx(0x22242A) },
        _ => c,
    }
}
fn flamingo(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Beak => if a.v > 0.55 { hx(0x1C1618) } else { hx(0xF0D8D0) },
        Reg::Wing | Reg::Under if a.v > 0.6 => hx(0x1E1618),
        Reg::Wing => hexed(c, 0xE8405A, 0.5),
        _ => c,
    }
}
fn duck(a: &At, l: &Look, c: Rgb) -> Rgb {
    if !l.male || l.age == 0 {
        return if matches!(a.reg, Reg::Down | Reg::Neck | Reg::Head | Reg::Fold) && hash((a.p.x * 2.0) as i32, (a.p.y * 2.0) as i32, a.p.z as i32, l.seed) < 0.34 { hx(0x4A3424) } else if a.reg == Reg::Fold && (0.55..0.68).contains(&a.v) { hx(0x3A5AA8) } else { c };
    }
    match a.reg {
        Reg::Head => hx(0x1E5A3A).lerp(hx(0x2E7A5A), a.f.y.max(0.0)),
        Reg::Neck => if a.v < 0.42 { hx(0x6A3A24) } else if a.v < 0.55 { hx(WHITE) } else { hx(0x1E5A3A) },
        Reg::Down if a.z < -0.55 => hx(0x6A3A24),
        Reg::Down if a.z > 0.62 => hx(0x1C1A1C),
        Reg::Down | Reg::Fold => hexed(hx(0xB4B0A8), 0x7E7A74, lumps(a.p * 0.8, l.seed) * 0.6),
        Reg::Beak => hx(0xD0B040),
        _ => c,
    }
}
fn goose(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg { Reg::Neck => hexed(c, 0x3E342C, 0.75), Reg::Head => if a.f.y < 0.0 && a.f.z < 0.6 { hx(0xE8E0D4) } else { hx(0x2A2420) }, _ => c }
}
fn eagle(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg { Reg::Head | Reg::Neck if a.n.z > -0.2 || a.n.y > 0.0 => hexed(c, 0xC89A50, 0.65), Reg::Fan if a.v < 0.55 && l.age == 0 => hx(WHITE), _ => c }
}
fn vulture(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg { Reg::Down if a.z < -0.75 => hx(0xD8CCB8), Reg::Under => if a.v < 0.4 { hexed(c, 0xB8A890, 0.6) } else { c }, _ => c }
}
fn owl(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Head && a.f.z > 0.35 {
        // two dishes for a face
        let d = glam::Vec2::new(a.f.x.abs() - 0.48, a.f.y - 0.05).length();
        return if d < 0.44 { hexed(hx(0xE4D4B4), 0xA88A5E, (d * 5.0).rem_euclid(1.0) * 0.6) } else if d < 0.56 { hx(0x4A3420) } else { c };
    }
    if matches!(a.reg, Reg::Down | Reg::Fold) && ((a.p.y + a.p.z) * 0.9 + lumps(a.p, l.seed)).rem_euclid(2.4) < 0.7 { return hexed(c, 0x4A3420, 0.6) }
    c
}
fn grouse(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Head && a.f.y > 0.5 && a.f.x.abs() > 0.25 && l.male { return hx(0xC82A20) }
    if l.winter { return if a.reg == Reg::Fan { hx(BLACK) } else { hx(0xF0F0F0) } }
    if matches!(a.reg, Reg::Down | Reg::Fold | Reg::Neck) && (a.p.z * 1.1 + a.p.y * 0.4 + lumps(a.p, l.seed) * 1.4).rem_euclid(1.8) < 0.7 { hx(0x3E2618) } else { c }
}
fn starling(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Down { let k = hash((a.p.x * 4.0) as i32, (a.p.y * 4.0) as i32, (a.p.z * 4.0) as i32, l.seed); return if k < 0.12 { hx(0xD8D0C0) } else if k < 0.5 { hx(0x1E3A34) } else { hx(0x2A2038) } }
    c
}
fn finch(a: &At, l: &Look, c: Rgb) -> Rgb {
    // no two in the flock alike
    let who = (a.p.x / 12.0).floor() as i32;
    let k = hash(who, 0, 0, l.seed);
    let (b, w) = if k < 0.25 { (0xC85A3A, 0x6A5A50) } else if k < 0.5 { (0xE0B83A, 0x3A4A3A) } else if k < 0.75 { (0x5A86B8, 0x2E3E50) } else { (0xB89A70, 0x5A4630) };
    match a.reg { Reg::Down if a.n.y < 0.2 => hx(b), Reg::Down | Reg::Wing | Reg::Fan => hx(w), _ => c }
}
fn trout(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg != Reg::Scale { return c }
    if a.hi > 0.40 && a.z < 0.36 { let (d, _, id) = cells(a.p / 1.5, l.seed); if d < 0.26 { return if id < 0.25 && a.hi < 0.72 { hx(0xC83A2A) } else { hx(0x2A2A20) } } }
    if (0.36..0.52).contains(&a.hi) { hexed(c, 0xD88A8A, 0.45) } else { c }
}
fn pike(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Scale && (0.25..0.85).contains(&a.hi) { let (d, _, id) = cells(glam::Vec3::new(a.p.x, a.p.y, a.p.z * 0.6) / 2.0, l.seed); if d < 0.30 && id < 0.8 { return hx(0xD0C878) } }
    c
}
fn mackerel(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Scale && a.n.y > 0.05 && (a.p.z * 1.6 + lumps(a.p * 1.2, l.seed)).rem_euclid(1.0) < 0.42 { hx(0x14282E) } else { c }
}
fn shark(a: &At, _: &Look, c: Rgb) -> Rgb {
    // gills
    if a.reg == Reg::Scale && a.n.x.abs() > 0.5 && (-0.24..-0.15).contains(&a.z) && (a.z * 60.0).rem_euclid(1.0) < 0.35 && (0.3..0.75).contains(&a.hi) { c.scale(0.45) } else { c }
}
fn medusa(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg { Reg::Silk => if (a.u * 8.0).rem_euclid(1.0) < 0.12 || a.v > 0.86 { hx(0xA03A5A) } else { c }, Reg::Under => hx(0xC8708A), _ => c }
}
fn crab(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Shell && a.n.y > 0.3 { c.scale(0.80 + 0.4 * lumps(a.p * 0.9, l.seed)) } else { c }
}
fn frog(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Coat && a.n.y > 0.3 { if a.p.x.abs() < 0.24 { return hx(0xB8C85A) } if cells(a.p * 1.1, l.seed).0 < 0.3 { return hx(0x2E3A18) } }
    if a.reg == Reg::Leg && (a.v * 6.0).rem_euclid(1.0) < 0.35 { hexed(c, 0x2E3A18, 0.6) } else { c }
}
fn bee(a: &At, _: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Coat { if (a.p.z * 3.2).rem_euclid(1.0) < 0.45 { hx(0x2A1E12) } else { hx(0xD89A26) } } else { c }
}
fn flutter(a: &At, l: &Look, c: Rgb) -> Rgb {
    let who = (a.p.x / 7.5).floor() as i32;
    let k = hash(who, 1, 0, l.seed);
    if !matches!(a.reg, Reg::Wing | Reg::Under) { return c }
    let base = if k < 0.22 { 0xE8902A } else if k < 0.44 { 0xF0EEE4 } else if k < 0.62 { 0x4A7AC8 } else if k < 0.8 { 0xE8D04A } else { 0x7A2A20 };
    let edge = (a.u - 0.5).abs() > 0.38 || a.v > 0.80;
    let spot = glam::Vec2::new(a.u - 0.5, a.v - 0.58).length() < 0.13;
    if edge || spot { hx(0x1E1612) } else { hx(base) }
}
fn moth(a: &At, l: &Look, c: Rgb) -> Rgb {
    if !matches!(a.reg, Reg::Wing | Reg::Under) { return c }
    let w = (a.v * 5.0 + (a.u * 14.0).sin() * 0.25).rem_euclid(1.0);
    let eye = glam::Vec2::new(a.u - 0.5, (a.v - 0.55) * 1.2).length();
    if eye < 0.09 { hx(0x14100E) } else if eye < 0.16 { hx(0xD8B878) } else if w < 0.22 { hx(0x5A4634) } else { hexed(hx(0xA08A6C), 0x7A6650, lumps(a.p * 1.5, l.seed)) }
}
/// Skulls on the wings, and the wings the colour of an old bandage.
fn tears(a: &At, l: &Look, c: Rgb) -> Rgb {
    if !matches!(a.reg, Reg::Wing | Reg::Under) { return c }
    let q = glam::Vec2::new((a.u - 0.5) * 2.0, (a.v - 0.5) * 2.0);
    let d = q.length();
    let vein = ((q.x.atan2(q.y)) * 6.0).rem_euclid(1.0) < 0.10;
    if (q.x.abs() - 0.22).abs() < 0.13 && (q.y + 0.10).abs() < 0.16 { return hx(0x120C0E) }
    if d < 0.52 { return hx(0xD8CEBA).scale(0.86 + 0.2 * lumps(a.p, l.seed)) }
    if d < 0.60 { return hx(0x4A1A20) }
    if vein { hx(0x7A3A40) } else { hexed(hx(0xB8A898), 0x8A6A68, lumps(a.p * 0.6, l.seed)) }
}
/// Flesh that has never had a hide: veins, and the muscle under them.
pub fn flayed(a: &At, l: &Look, c: Rgb) -> Rgb {
    if matches!(a.reg, Reg::Tooth | Reg::Claw | Reg::Beak | Reg::Horn) { return c }
    let f = lumps(glam::Vec3::new(a.p.x * 0.5, a.p.y * 0.5, a.p.z * 0.16), l.seed);
    let (d, b, _) = cells(a.p / 8.0 + glam::Vec3::splat(lumps(a.p * 0.2, l.seed ^ 8)), l.seed);
    if b - d < 0.035 { hexed(c, 0x4A2238, 0.75) } else { c.scale(0.80 + 0.36 * f) }
}
fn lancet(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg { Reg::Beak => if a.v > 0.72 { hx(0x5A1218) } else { hx(0xD8CAA8) }, Reg::Wing | Reg::Fold | Reg::Fan => hexed(c, 0x6A3034, 0.4 * lumps(a.p * 0.5, l.seed)), _ => flayed(a, l, c) }
}
fn tick(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg {
        // the bag is drum-tight, and one can see that it is full
        Reg::Skin => { let v = cells(a.p / 6.5, l.seed); if v.1 - v.0 < 0.05 { hx(0x3A1016) } else { hexed(c, 0xB86A70, a.n.y.max(0.0) * 0.4) } }
        Reg::Shell => c.scale(0.8 + 0.4 * lumps(a.p * 0.7, l.seed)),
        _ => c,
    }
}
fn sexton(a: &At, l: &Look, c: Rgb) -> Rgb {
    // black, with two bands the colour of what it lives on
    if a.reg == Reg::Plate { let t = (a.v * 3.1 + (a.u * 9.0).sin() * 0.12).rem_euclid(1.55); if (0.40..0.86).contains(&t) { return hx(0xC84A1A).scale(0.9 + 0.2 * lumps(a.p, l.seed)) } }
    c
}
fn slough(a: &At, l: &Look, c: Rgb) -> Rgb {
    if a.reg == Reg::Scale && a.n.y < 0.2 && (a.p.z / 4.2).rem_euclid(1.0) < 0.22 && a.hi < 0.55 { hx(0xE0B8B0) } else { flayed(a, l, c) }
}
fn ossifrage(a: &At, l: &Look, c: Rgb) -> Rgb {
    // it bathes in rust, and nobody has seen why
    match a.reg { Reg::Head if a.f.x.abs() > 0.25 && a.f.z > 0.25 && a.f.y > -0.1 => hx(BLACK), Reg::Head | Reg::Neck => hexed(hx(0xD8A060), 0xB8501E, lumps(a.p * 0.6, l.seed)), Reg::Down if a.n.y < 0.2 => hexed(hx(0xD0823A), 0xA8441A, lumps(a.p * 0.5, l.seed)), _ => c }
}
fn solifuge(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg { Reg::Skin => if (a.v * 9.0).rem_euclid(1.0) < 0.24 { c.scale(0.55) } else { c.scale(0.9 + 0.2 * lumps(a.p, l.seed)) }, Reg::Claw => hx(0x3A1A10), _ => c }
}
fn pitjaw(a: &At, l: &Look, c: Rgb) -> Rgb {
    if matches!(a.reg, Reg::Skin | Reg::Shell) { hexed(c, 0x3A2E22, (lumps(a.p * 0.8, l.seed) - 0.3).max(0.0) * 1.2) } else { c }
}
fn nails(a: &At, l: &Look, c: Rgb) -> Rgb {
    // its own quills, and whatever it has found to go with them
    if a.reg == Reg::Horn { let k = hash((a.p.x * 0.5) as i32, 0, (a.p.z * 0.35) as i32, l.seed); return if k < 0.45 { hx(0x8A5230).lerp(hx(0x4E3022), a.v) } else if k < 0.6 { hx(0x9AA0A8) } else if (a.v * 4.0).rem_euclid(1.0) < 0.5 { hx(0xE4DCC8) } else { hx(0x2A211C) } }
    c
}
fn iron(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg {
        Reg::Plate => hexed(hx(0x3E3A38), 0x8A4A22, if a.v > 0.55 { 0.7 } else { lumps(a.p, l.seed) * 0.5 }),
        Reg::Shell => { let r = lumps(a.p * 0.45, l.seed); if (a.v * 40.0).rem_euclid(1.0) < 0.22 { hx(0x2A2422) } else { hexed(hx(0x5E5650), 0xA85A26, r * r * 1.4) } }
        _ => c,
    }
}
fn ventcrab(a: &At, l: &Look, c: Rgb) -> Rgb {
    match a.reg { Reg::Silk => hexed(hx(0xE4DCC0), 0xC8B048, a.v), Reg::Claw => hx(0x4A3A34), _ => c.scale(0.84 + 0.28 * lumps(a.p * 0.8, l.seed)) }
}
fn cysts(a: &At, l: &Look, c: Rgb) -> Rgb {
    if matches!(a.reg, Reg::Coat | Reg::Neck | Reg::Head | Reg::Leg) {
        let (d, b, id) = cells(a.p / 9.0, l.seed);
        if id < 0.45 && d < 0.32 { return if d < 0.10 { hx(0xE8D890) } else { hexed(hx(0xC87A70), 0x8A2E36, d * 2.4) } }
        if b - d < 0.025 { return hx(0x6A3440) }
    }
    flayed(a, l, c)
}
fn rat(a: &At, _: &Look, c: Rgb) -> Rgb {
    match a.reg { Reg::Tooth => hx(0xB85A1E), Reg::Tail => hx(0xB88078), _ => c }
}
fn seal(a: &At, l: &Look, c: Rgb) -> Rgb {
    if l.age == 0 { hx(0xEDEAE0) } else if a.reg == Reg::Fin { hx(0x4A4844) } else { c }
}

/// The page on a kind.
pub fn entry(k: u8) -> (Plan, Pelt) {
    use Plan as P;
    let f = |b: Four, p: Pelt| (P::Four(b), p);
    let b = |b: Bird, p: Pelt| (P::Bird(b), p);
    match k {
        // ------------------------------------------------------------- hoofs
        DEER => f(Four { horn: (Horn::Antler(3), 12.0), ..HOOFED }, Pelt { rump: (WHITE, 4.4), young: Pat::Spots(WHITE, 2.4, 0.62), winter: Some((0x6E5E4E, 0xCFC4B2)), muzzle: 0x4A3626, ring: 0xD8C4A0, mark: deer, ..FUR }),
        ELK => f(
            Four { leg: 27.0, deep: 21.0, wide: 15.0, long: 47.0, neck: [19.0, 50.0, 17.5, 10.0], skull: [9.0, 9.4, 11.0], snout: [5.6, 5.8, 9.6, 0.8], droop: 26.0, limb: [9.6, 4.2, 14.5, 4.6], ear: [4.4, 8.6, 54.0], tail: (Tail::Stub, 5.0, 4.0), horn: (Horn::Antler(6), 33.0), mane: (Mane::Throat, 5.5), eye: 1.7, ..HOOFED },
            Pelt { back: 0x9A7448, side: 0xB08A5A, belly: 0x5A4430, low: 0.12, leg: 0x4E3A2A, sock: 0.95, face: 0x5E4632, muzzle: 0x3A2A20, mane: 0x4A3526, rump: (0xE8D4A8, 7.4), tail: 0xE8D4A8, tip: 0xE8D4A8, young: Pat::Spots(WHITE, 2.8, 0.6), winter: Some((0x7E6A54, 0x5A4430)), ..FUR },
        ),
        MOOSE => f(
            Four { leg: 37.0, deep: 26.0, wide: 18.0, long: 52.0, rump: 0.80, hump: 6.0, slope: 5.0, neck: [12.0, 20.0, 19.0, 13.0], slim: 0.60, skull: [10.5, 11.5, 14.0], snout: [9.6, 9.0, 14.0, 3.0], droop: 32.0, limb: [12.5, 5.0, 18.0, 5.6], ear: [5.4, 10.0, 48.0], tail: (Tail::Stub, 3.0, 3.0), horn: (Horn::Palm, 30.0), mane: (Mane::Bell, 10.0), eye: 1.7, ..HOOFED },
            Pelt { back: 0x3E2E24, side: 0x4E3A2C, belly: 0x5A483A, leg: 0xA89A86, sock: 0.86, face: 0x4A382C, muzzle: 0x6A5848, mane: 0x3A2A20, tail: 0x3E2E24, tip: 0x3E2E24, horn: 0xC8AE84, ear: 0x9A8468, winter: Some((0x5A4A3E, 0x6A5A4C)), mark: moose, ..FUR },
        ),
        REINDEER => f(
            Four { leg: 20.0, deep: 17.0, wide: 12.5, long: 40.0, neck: [12.0, 14.0, 13.5, 8.4], skull: [7.6, 7.8, 9.0], snout: [5.4, 5.2, 6.4, 0.4], droop: 16.0, limb: [8.0, 3.9, 11.5, 4.0], ear: [3.4, 5.0, 56.0], tail: (Tail::Stub, 4.0, 3.4), horn: (Horn::Rein, 28.0), mane: (Mane::Throat, 6.0), eye: 1.6, ..HOOFED },
            Pelt { back: 0x5E4C3E, side: 0x7A6450, belly: 0xD8D0C2, low: 0.30, leg: 0x4A3C32, sock: 0.9, face: 0x5A4A3E, muzzle: 0xB8AC9C, mane: 0xD8D0C2, rump: (WHITE, 6.0), tail: WHITE, tip: WHITE, horn: 0xA88A66, winter: Some((0x9A8C7C, 0xE4DED2)), grain: 0.26, ..FUR },
        ),
        IBEX => f(
            Four { leg: 15.5, deep: 15.0, wide: 11.5, long: 32.0, neck: [9.0, 46.0, 11.5, 7.4], skull: [6.2, 7.0, 7.4], snout: [4.2, 4.4, 5.2, 0.3], limb: [7.6, 3.6, 10.0, 3.8], ear: [2.6, 4.6, 62.0], tail: (Tail::Stub, 4.0, 2.4), horn: (Horn::Scimitar, 27.0), mane: (Mane::Beard, 5.0), ..HOOFED },
            Pelt { back: 0x6E5A48, side: 0x8A7258, belly: 0xD8CCB8, low: 0.16, leg: 0x3A2C24, sock: 0.86, face: 0x8A7258, muzzle: 0x6A5644, line: (0x3A2C24, 2.0), horn: 0x5E5040, tail: 0x3A2C24, tip: 0x2A201A, mane: 0x5A4836, winter: Some((0x5A4A3E, 0xC8BCA8)), ..FUR },
        ),
        CHAMOIS => f(
            Four { leg: 15.0, deep: 12.4, wide: 8.8, long: 27.0, neck: [10.0, 54.0, 9.0, 5.8], skull: [5.6, 6.0, 6.8], snout: [3.4, 3.6, 4.8, 0.3], limb: [6.2, 2.8, 8.8, 3.0], ear: [2.4, 5.6, 34.0], tail: (Tail::Stub, 3.0, 2.2), horn: (Horn::Hook, 7.6), ..HOOFED },
            Pelt { back: 0x7A5636, side: 0x9A7048, belly: 0xE0CCA8, leg: 0x33251C, sock: 0.8, face: 0xD8C4A0, muzzle: 0xE4D6BC, line: (0x33251C, 1.6), horn: 0x1E1A18, rump: (0xEADCC4, 3.0), tail: 0x2A201A, tip: 0x2A201A, winter: Some((0x33281F, 0xC8B898)), mark: chamois, ..FUR },
        ),
        BISON => f(
            Four { leg: 23.0, deep: 27.0, wide: 23.0, long: 58.0, loin: 0.70, rump: 0.70, hump: 12.0, slope: 5.0, neck: [6.0, -8.0, 27.0, 21.0], slim: 0.72, skull: [16.0, 17.0, 14.0], snout: [9.6, 9.6, 7.0, 1.6], droop: 40.0, limb: [13.0, 5.8, 15.0, 5.4], ear: [3.4, 4.4, 80.0], tail: (Tail::Tuft, 16.0, 2.0), horn: (Horn::Bull, 10.0), mane: (Mane::Shag, 11.0), eye: 1.7, ..HOOFED },
            Pelt { back: 0x5E4028, side: 0x6E4C30, belly: 0x3E2C20, low: 0.10, leg: 0x33251C, sock: 0.95, face: 0x33251C, muzzle: 0x2A1F1A, mane: 0x3A281C, horn: 0x3A322C, tail: 0x4A3424, tip: 0x241A14, young: Pat::Plain, winter: Some((0x4A3424, 0x33251C)), grain: 0.30, ..FUR },
        ),
        TARPAN => f(
            Four { leg: 26.0, deep: 19.0, wide: 15.0, long: 45.0, loin: 0.88, rump: 0.92, neck: [17.0, 44.0, 17.0, 10.6], slim: 0.52, skull: [8.4, 10.4, 12.0], snout: [6.4, 7.0, 9.4, 0.6], droop: 42.0, limb: [9.6, 4.6, 14.5, 4.9], knee: [0.48, 0.54], foot: Foot::Solid, ear: [2.6, 5.0, 14.0], tail: (Tail::Hair, 21.0, 4.0), mane: (Mane::Crest, 3.8), eye: 1.7, ..HOOFED },
            Pelt { back: 0xA8855A, side: 0xBE9C6C, belly: 0xE4D6B8, leg: 0x33281F, sock: 0.55, face: 0xB08E60, muzzle: 0xE8DCC4, line: (0x33251C, 2.0), mane: 0x2A201A, tail: 0xA8855A, tip: 0x2A201A, pat: Pat::Plain, winter: Some((0xB8A07A, 0xE4DAC4)), nose: 0x3A302C, ..FUR },
        ),
        HORSE => f(
            Four { leg: 27.0, deep: 18.5, wide: 15.5, long: 46.0, loin: 0.90, rump: 0.95, neck: [21.0, 50.0, 18.0, 10.0], slim: 0.50, skull: [8.0, 9.8, 12.0], snout: [6.2, 6.6, 9.6, 0.6], droop: 42.0, limb: [10.0, 4.6, 15.5, 5.0], knee: [0.48, 0.54], foot: Foot::Solid, ear: [2.4, 4.8, 12.0], tail: (Tail::Hair, 23.0, 4.4), mane: (Mane::Hang, 7.0), eye: 1.7, ..HOOFED },
            Pelt { back: 0x6E4226, side: 0x7E4E2C, belly: 0x7A5030, leg: 0x2A201A, sock: 0.6, face: 0x74482A, muzzle: 0x4A3024, mane: 0x241A14, tail: 0x6E4226, tip: 0x241A14, pat: Pat::Patch(WHITE), vary: 0.72, nose: 0x33281F, grain: 0.12, ..FUR },
        ),
        COW => f(
            Four { leg: 21.0, deep: 23.0, wide: 20.0, long: 50.0, loin: 0.96, rump: 0.92, round: 0.16, neck: [10.0, 18.0, 18.0, 13.0], slim: 0.60, skull: [10.4, 11.0, 12.6], snout: [8.4, 7.4, 7.6, 0.6], droop: 30.0, limb: [9.6, 5.2, 13.0, 5.4], ear: [4.6, 6.4, 86.0], tail: (Tail::Tuft, 23.0, 1.9), horn: (Horn::Bull, 9.0), eye: 1.8, ..HOOFED },
            Pelt { back: 0x8A5A36, side: 0x9A6640, belly: 0xD8C4A4, leg: 0x9A6640, sock: 0.1, face: 0x9A6640, muzzle: 0xD0A090, tail: 0x8A5A36, tip: 0x33251C, pat: Pat::Patch(0xF0EADC), vary: 0.86, nose: 0xC89A8C, horn: 0xD8CCB0, grain: 0.12, ..FUR },
        ),
        SHEEP => f(
            Four { leg: 12.0, deep: 16.0, wide: 15.0, long: 28.0, loin: 1.0, rump: 0.98, round: 0.30, neck: [5.0, 34.0, 13.0, 9.4], slim: 0.86, skull: [6.4, 7.0, 7.4], snout: [4.6, 4.6, 4.6, 0.3], droop: 26.0, limb: [6.6, 3.0, 8.0, 3.0], ear: [2.8, 4.8, 86.0], tail: (Tail::Stub, 5.0, 4.0), horn: (Horn::Curl, 12.0), ..HOOFED },
            Pelt { back: 0xEDE6D6, side: 0xEDE6D6, belly: 0xD8CEBA, leg: 0x3A302A, sock: 0.62, face: 0x3A302A, muzzle: 0x2E2622, tail: 0xEDE6D6, tip: 0xEDE6D6, horn: 0xB8A682, vary: 0.10, grain: 0.10, mark: fleece, ..FUR },
        ),
        GOAT => f(
            Four { leg: 14.0, deep: 13.0, wide: 10.4, long: 27.0, neck: [9.0, 48.0, 9.6, 6.2], skull: [5.8, 6.6, 7.4], snout: [4.0, 4.2, 4.8, 0.3], limb: [5.8, 2.9, 8.0, 3.0], ear: [2.8, 5.4, 80.0], tail: (Tail::Stub, 4.0, 2.6), horn: (Horn::Goat, 11.0), mane: (Mane::Beard, 4.6), ..HOOFED },
            Pelt { back: 0xB8A486, side: 0xC8B89C, belly: 0xEAE2D2, leg: 0x6A5644, sock: 0.4, face: 0xB8A486, muzzle: 0xE0D4C0, mane: 0xE4DAC8, pat: Pat::Patch(0xF2ECDE), horn: 0x8A7A62, vary: 0.60, slit: Slit::Flat, eye: 0xB08A3A, ..FUR },
        ),
        PIG => f(
            Four { leg: 9.0, deep: 16.0, wide: 14.5, long: 34.0, loin: 1.0, rump: 1.0, round: 0.28, neck: [4.0, 4.0, 14.0, 11.6], slim: 0.86, skull: [9.8, 10.0, 9.4], snout: [5.6, 5.0, 5.0, 0.4], droop: 12.0, limb: [6.4, 3.6, 9.0, 3.6], ear: [4.6, 5.6, 34.0], tail: (Tail::Whip, 6.0, 1.2), eye: 1.2, ..HOOFED },
            Pelt { back: 0xE0A090, side: 0xE8AC9C, belly: 0xF0C0B0, leg: 0xD89888, sock: 0.3, face: 0xE0A090, muzzle: 0xD88878, tail: 0xE0A090, tip: 0xE0A090, nose: 0xC87868, hoof: 0x6A4A40, pat: Pat::Patch(0x3A302C), vary: 0.20, grain: 0.10, ..FUR },
        ),
        BOAR => f(
            Four { leg: 11.0, deep: 16.5, wide: 12.5, long: 33.0, loin: 0.82, rump: 0.78, hump: 2.0, slope: 2.6, neck: [4.0, 2.0, 15.5, 12.4], slim: 0.74, skull: [8.4, 9.8, 10.6], snout: [4.6, 5.0, 9.6, 1.2], droop: 20.0, limb: [6.8, 3.2, 9.4, 3.2], ear: [3.4, 5.0, 22.0], tail: (Tail::Tuft, 8.0, 1.4), horn: (Horn::Boar, 4.6), mane: (Mane::Crest, 3.6), eye: 1.2, ..HOOFED },
            Pelt { back: 0x33281F, side: 0x4A3A2E, belly: 0x5A483A, leg: 0x241C16, sock: 0.7, face: 0x40322A, muzzle: 0x5A483C, mane: 0x241C16, tail: 0x3A2E24, tip: 0x241C16, nose: 0x4A3634, grain: 0.34, winter: Some((0x2E2620, 0x4A3E34)), mark: boar, ..FUR },
        ),
        GAZELLE => f(
            Four { leg: 15.0, deep: 10.6, wide: 7.6, long: 24.0, neck: [11.0, 56.0, 7.6, 4.8], skull: [5.0, 5.2, 6.2], snout: [3.0, 3.0, 4.6, 0.2], limb: [5.0, 2.1, 7.4, 2.3], ear: [2.6, 6.2, 34.0], tail: (Tail::Tuft, 6.0, 1.0), horn: (Horn::Lyre, 11.0), eye: 1.5, flex: 0.5, ..HOOFED },
            Pelt { back: 0xB07A44, side: 0xC48E54, belly: WHITE, low: 0.40, soft: 0.04, leg: 0xC09060, sock: 0.6, face: 0xB07A44, muzzle: 0xEADCC4, rump: (WHITE, 3.6), tail: 0x2A201A, tip: 0x2A201A, horn: 0x33281F, grain: 0.10, mark: gazelle, ..FUR },
        ),
        GIRAFFE => f(
            Four { fine: 1.5, leg: 58.0, deep: 33.0, wide: 23.0, long: 54.0, loin: 0.80, rump: 0.72, hump: 5.0, slope: 13.0, neck: [62.0, 62.0, 27.0, 12.0], slim: 0.56, skull: [9.0, 10.0, 13.0], snout: [6.8, 6.8, 12.0, 0.8], droop: 22.0, limb: [16.0, 7.0, 19.0, 7.2], ear: [4.0, 8.6, 66.0], tail: (Tail::Tuft, 34.0, 2.2), horn: (Horn::Knob, 7.0), mane: (Mane::Crest, 4.0), eye: 2.0, ..HOOFED },
            Pelt { back: 0x9A5E2E, side: 0xA8683A, belly: 0xE8D8B4, low: 0.04, soft: 0.06, leg: 0xE8D8B4, sock: 0.34, face: 0xB88A58, muzzle: 0x8A6A4A, mane: 0x7A4A28, tail: 0xC89A68, tip: BLACK, pat: Pat::Net(0xEADCBC, 8.6), horn: 0xB88A58, grain: 0.08, mark: giraffe, ..FUR },
        ),
        ELEPHANT => f(
            Four { fine: 1.25, leg: 44.0, deep: 48.0, wide: 42.0, long: 84.0, loin: 0.98, rump: 0.92, hump: 0.0, slope: 4.0, round: 0.26, neck: [6.0, 12.0, 38.0, 34.0], slim: 0.80, skull: [28.0, 34.0, 26.0], snout: [16.0, 15.0, 8.0, 2.0], droop: 14.0, limb: [21.0, 14.0, 23.0, 14.0], knee: [0.46, 0.44], foot: Foot::Pad, ear: [36.0, 42.0, 0.0], tail: (Tail::Tuft, 34.0, 3.0), horn: (Horn::Tusk(false), 30.0), eye: 2.6, trunk: 62.0, flex: 0.1, ..HOOFED },
            Pelt { back: 0x7E7670, side: 0x857C76, belly: 0x8A807A, leg: 0x766E68, sock: 0.3, face: 0x807872, muzzle: 0x857C76, skin: 0x7E7670, ear: 0xA08C86, tail: 0x766E68, tip: 0x241E1C, nose: 0xA88A84, hoof: 0xB0A698, grain: 0.06, vary: 0.02, mark: hide, ..FUR },
        ),
        MAMMOTH => f(
            Four { fine: 1.25, leg: 46.0, deep: 50.0, wide: 44.0, long: 82.0, loin: 0.92, rump: 0.80, hump: 9.0, slope: 13.0, round: 0.26, neck: [6.0, 16.0, 40.0, 36.0], slim: 0.80, skull: [28.0, 38.0, 25.0], snout: [16.0, 15.0, 8.0, 2.0], droop: 12.0, limb: [22.0, 15.0, 24.0, 15.0], knee: [0.46, 0.44], foot: Foot::Pad, ear: [11.0, 14.0, 0.0], tail: (Tail::Tuft, 20.0, 3.4), horn: (Horn::Tusk(true), 74.0), mane: (Mane::Skirt, 26.0), eye: 2.6, trunk: 60.0, flex: 0.1, ..HOOFED },
            Pelt { back: 0x4A2E1C, side: 0x5E3C24, belly: 0x3A2418, leg: 0x4A2E1C, sock: 0.9, face: 0x54361F, muzzle: 0x54361F, skin: 0x5E4434, ear: 0x6A4A38, mane: 0x5A3820, tail: 0x4A2E1C, tip: 0x2A1A10, nose: 0x7A5A4C, hoof: 0x8A7C6C, grain: 0.42, vary: 0.05, ..FUR },
        ),
        ORYX => f(
            Four { leg: 23.0, deep: 17.0, wide: 13.0, long: 43.0, loin: 0.92, neck: [14.0, 44.0, 14.5, 8.6], skull: [7.2, 8.0, 9.6], snout: [4.8, 5.0, 7.4, 0.4], droop: 30.0, limb: [8.2, 3.8, 11.5, 4.0], ear: [3.4, 6.4, 74.0], tail: (Tail::Tuft, 19.0, 1.8), horn: (Horn::Spear, 36.0), mane: (Mane::Crest, 1.8), eye: 1.6, ..HOOFED },
            Pelt { back: 0xD0C4B0, side: 0xDCD0BE, belly: WHITE, low: 0.16, soft: 0.02, leg: WHITE, sock: 0.52, face: WHITE, muzzle: WHITE, mane: 0x4A3A2E, line: (0x3A2E26, 1.6), tail: 0xD0C4B0, tip: 0x2A211C, horn: 0x2A2420, grain: 0.10, mark: oryx, ..FUR },
        ),
        BUFFALO => f(
            Four { fine: 1.5, leg: 22.0, deep: 27.0, wide: 23.0, long: 58.0, loin: 0.92, rump: 0.86, hump: 2.0, slope: 1.0, neck: [9.0, 8.0, 21.0, 16.0], slim: 0.62, skull: [12.0, 13.0, 14.0], snout: [9.6, 8.6, 8.6, 0.8], droop: 24.0, limb: [12.0, 6.4, 15.5, 6.2], ear: [4.6, 7.4, 92.0], tail: (Tail::Tuft, 24.0, 2.0), horn: (Horn::Sweep, 24.0), eye: 1.8, ..HOOFED },
            Pelt { back: 0x33302E, side: 0x3E3A38, belly: 0x4A4442, leg: 0x4A4644, sock: 0.4, face: 0x33302E, muzzle: 0x2A2726, tail: 0x33302E, tip: 0x1E1B1A, horn: 0x2E2A28, nose: 0x1E1B1A, grain: 0.10, vary: 0.05, mark: hide, ..FUR },
        ),
        ZEBRA => f(
            Four { leg: 25.0, deep: 19.0, wide: 15.0, long: 44.0, loin: 0.92, rump: 0.94, neck: [17.0, 46.0, 17.0, 10.4], slim: 0.52, skull: [8.2, 10.0, 11.6], snout: [6.2, 6.8, 9.2, 0.6], droop: 40.0, limb: [9.4, 4.5, 14.0, 4.8], knee: [0.48, 0.54], foot: Foot::Solid, ear: [3.4, 6.0, 20.0], tail: (Tail::Tuft, 20.0, 2.2), mane: (Mane::Crest, 4.4), eye: 1.7, ..HOOFED },
            Pelt { back: 0xEDE8DC, side: 0xF0ECE2, belly: 0xF2EEE6, leg: 0xEDE8DC, sock: 0.06, face: 0xEDE8DC, muzzle: 0x241E1C, tail: 0xEDE8DC, tip: BLACK, pat: Pat::Bars(0x1E1A18, 5.0, 0.50, 0.8), nose: 0x1E1A18, vary: 0.0, grain: 0.06, mark: zebra, ..FUR },
        ),
        CAMEL => f(
            Four { leg: 36.0, deep: 24.0, wide: 18.0, long: 44.0, loin: 0.74, rump: 0.76, slope: 1.0, neck: [28.0, 38.0, 16.0, 10.0], slim: 0.62, bow: 8.0, skull: [8.4, 9.6, 11.0], snout: [6.4, 6.6, 8.4, 1.2], droop: 10.0, limb: [11.0, 5.8, 14.0, 5.6], foot: Foot::Pad, ear: [2.8, 3.8, 40.0], tail: (Tail::Tuft, 15.0, 2.0), mane: (Mane::Throat, 4.0), eye: 1.8, fat: 12.0, ..HOOFED },
            Pelt { back: 0xA87E4E, side: 0xBE9462, belly: 0xD0AE80, leg: 0xB08A5A, sock: 0.4, face: 0xB88E5C, muzzle: 0xD8BC92, mane: 0x8A6238, tail: 0xA87E4E, tip: 0x6A4A2C, hoof: 0x6A5644, winter: Some((0x8A6440, 0xA8845A)), grain: 0.22, ..FUR },
        ),
        TAPIR => f(
            Four { leg: 14.0, deep: 19.0, wide: 16.0, long: 40.0, loin: 1.0, rump: 0.98, slope: -1.6, round: 0.30, neck: [6.0, 10.0, 17.0, 12.6], slim: 0.70, skull: [9.0, 10.6, 10.6], snout: [5.0, 5.4, 9.6, 3.0], droop: 24.0, limb: [8.4, 4.8, 11.0, 4.8], foot: Foot::Bear, ear: [3.6, 4.8, 28.0], tail: (Tail::Stub, 3.0, 2.2), eye: 1.3, ..HOOFED },
            Pelt { back: 0x201C1C, side: 0x241F1F, belly: 0x2A2424, leg: 0x1E1A1A, sock: 0.9, face: 0x241F1F, muzzle: 0x2E2828, ear_tip: WHITE, tail: 0x241F1F, tip: 0x241F1F, young: Pat::Spots(0xE4DCC8, 2.6, 0.7), grain: 0.10, mark: tapir, ..FUR },
        ),
        // ------------------------------------------------------------- paws
        WOLF => f(Four { mane: (Mane::Ruff, 2.0), ..PAWED }, Pelt { back: 0x5A5652, side: 0x86807A, belly: 0xD0C8BC, low: 0.30, leg: 0xB8AE9E, sock: 0.8, face: 0x7E7872, muzzle: 0xC8C0B4, mane: 0x8A847C, tail: 0x7A746E, tip: 0x2A2624, tip_at: 0.82, eye: 0xC89A2E, grain: 0.34, winter: Some((0x8A8680, 0xE0DCD4)), mark: wolf, ..FUR }),
        FOX => f(
            Four { fine: 3.0, leg: 8.0, deep: 6.6, wide: 5.2, long: 17.0, neck: [5.0, 34.0, 6.2, 5.0], skull: [5.6, 4.9, 5.2], snout: [2.3, 2.3, 4.6, 0.2], limb: [3.0, 1.8, 4.8, 1.8], ear: [2.9, 4.4, 12.0], tail: (Tail::Brush, 14.0, 4.8), eye: 0.9, ..PAWED },
            Pelt { back: 0xB8561E, side: 0xCC6A2A, belly: 0xF2EADC, low: 0.24, leg: 0x241C18, sock: 0.62, face: 0xCC6A2A, muzzle: 0xC8662A, ear: 0xE8DCC8, tail: 0xC05E24, tip: WHITE, tip_at: 0.76, eye: 0xC88A2A, slit: Slit::Tall, winter: None, grain: 0.22, mark: fox, ..FUR },
        ),
        JACKAL => f(
            Four { fine: 3.0, leg: 10.4, deep: 7.2, wide: 5.4, long: 18.0, loin: 0.60, neck: [6.0, 36.0, 6.4, 5.0], skull: [5.4, 5.0, 5.6], snout: [2.4, 2.4, 5.0, 0.2], limb: [3.2, 1.9, 5.0, 1.9], ear: [3.2, 5.6, 12.0], tail: (Tail::Brush, 11.0, 3.2), eye: 0.9, ..PAWED },
            Pelt { back: 0x4A4038, side: 0xB8925E, belly: 0xE4D4B4, low: 0.24, leg: 0xB08450, sock: 0.8, face: 0xB08450, muzzle: 0xC8A878, ear: 0xE4D4B4, tail: 0xA8804E, tip: BLACK, eye: 0xB8862A, pat: Pat::Fleck(0x33281F, 0.10), ..FUR },
        ),
        HYENA => f(
            Four { leg: 17.0, deep: 14.0, wide: 10.4, long: 29.0, loin: 0.76, rump: 0.74, hump: 2.4, slope: 4.6, neck: [11.0, 36.0, 14.0, 10.0], slim: 0.74, skull: [8.8, 8.4, 8.4], snout: [5.2, 5.0, 5.4, 0.4], droop: 6.0, limb: [6.4, 3.5, 8.0, 3.2], ear: [4.4, 5.0, 24.0], tail: (Tail::Brush, 9.0, 2.6), mane: (Mane::Crest, 2.8), ..PAWED },
            Pelt { back: 0x8A7048, side: 0xA88A5C, belly: 0xC0A880, leg: 0x5E4A34, sock: 0.6, face: 0x8A7048, muzzle: 0x2E241E, mane: 0x4A3A28, tail: 0x5E4A34, tip: 0x241C18, pat: Pat::Spots(0x33271E, 3.0, 0.62), eye: 0x4A3018, grain: 0.26, mark: hyena, ..FUR },
        ),
        LYNX => f(
            Four { leg: 13.0, deep: 9.0, wide: 7.2, long: 22.0, loin: 0.74, rump: 0.90, slope: -1.6, neck: [4.6, 34.0, 8.0, 7.0], slim: 0.86, skull: [7.4, 6.8, 5.6], snout: [4.4, 3.5, 1.3, 0.2], droop: 6.0, limb: [4.8, 3.4, 7.4, 3.4], ear: [2.9, 4.4, 14.0], tail: (Tail::Stub, 4.6, 2.8), mane: (Mane::Ruff, 3.0), eye: 1.4, flex: 1.0, ..PAWED },
            Pelt { back: 0x9A7E5C, side: 0xB89A74, belly: 0xE8DCC8, low: 0.24, leg: 0xB89A74, sock: 0.3, face: 0xB89A74, muzzle: 0xE4D8C4, mane: 0xD0C0A8, ear: 0xE4D8C4, ear_tip: BLACK, tail: 0xB89A74, tip: BLACK, tip_at: 0.5, pat: Pat::Spots(0x4A3626, 2.2, 0.55), eye: 0xC8A23A, winter: Some((0xA8A094, 0xEAE6DC)), mark: lynx, ..FUR },
        ),
        SNOW_LEOPARD => f(
            Four { leg: 10.4, deep: 10.4, wide: 8.8, long: 29.0, loin: 0.80, rump: 0.92, neck: [5.0, 26.0, 9.4, 7.8], slim: 0.90, skull: [8.2, 7.2, 6.2], snout: [5.2, 4.1, 1.7, 0.2], droop: 6.0, limb: [5.8, 4.0, 8.4, 4.0], ear: [2.8, 2.6, 26.0], tail: (Tail::Brush, 27.0, 5.0), eye: 1.4, flex: 1.0, ..PAWED },
            Pelt { back: 0xB0ACA4, side: 0xC8C4BC, belly: 0xF0EDE6, low: 0.26, leg: 0xC8C4BC, sock: 0.2, face: 0xC0BCB4, muzzle: 0xE8E4DC, tail: 0xC8C4BC, tip: 0x33302E, tip_at: 0.88, pat: Pat::Rings(0x3A3634, 0xA49E94, 4.8), young: Pat::Spots(0x3A3634, 2.6, 0.7), eye: 0xA8C0A0, grain: 0.18, mark: cat, ..FUR },
        ),
        LEOPARD => f(
            Four { leg: 11.6, deep: 11.0, wide: 9.0, long: 30.0, loin: 0.78, rump: 0.90, neck: [5.6, 28.0, 9.8, 8.0], slim: 0.88, skull: [8.4, 7.4, 6.6], snout: [5.4, 4.3, 2.0, 0.2], droop: 6.0, limb: [6.0, 3.8, 8.6, 3.8], ear: [2.8, 2.8, 26.0], tail: (Tail::Brush, 26.0, 2.8), eye: 1.4, flex: 1.0, ..PAWED },
            Pelt { back: 0xB07A36, side: 0xC89448, belly: 0xF0E6D0, low: 0.24, leg: 0xC89448, sock: 0.2, face: 0xC08C44, muzzle: 0xEADCC0, tail: 0xC08C44, tip: BLACK, tip_at: 0.88, pat: Pat::Rings(0x241A14, 0xA86E2C, 3.8), young: Pat::Spots(0x2A1E16, 2.0, 0.75), eye: 0xA8B04A, grain: 0.10, mark: cat, ..FUR },
        ),
        TIGER => f(
            Four { leg: 17.0, deep: 16.0, wide: 13.0, long: 46.0, loin: 0.84, rump: 0.92, neck: [7.0, 24.0, 14.4, 11.6], slim: 0.88, skull: [12.0, 10.6, 9.0], snout: [7.8, 6.3, 3.2, 0.4], droop: 8.0, limb: [8.8, 5.6, 12.6, 5.6], ear: [3.8, 3.6, 28.0], tail: (Tail::Brush, 32.0, 3.4), mane: (Mane::Ruff, 3.0), eye: 1.6, flex: 0.9, ..PAWED },
            Pelt { back: 0xC0641E, side: 0xD8782A, belly: 0xF4EEE0, low: 0.28, leg: 0xD8782A, sock: 0.2, face: 0xD07026, muzzle: 0xF0E4D0, mane: 0xF0E8D8, tail: 0xD8782A, tip: BLACK, tip_at: 0.92, pat: Pat::Bars(0x1C1614, 5.4, 0.34, 1.0), eye: 0xD8B43A, grain: 0.10, vary: 0.03, mark: tiger, ..FUR },
        ),
        LION => f(
            Four { leg: 18.0, deep: 16.0, wide: 12.6, long: 44.0, loin: 0.80, rump: 0.90, neck: [7.6, 30.0, 14.4, 11.6], slim: 0.84, skull: [11.8, 10.8, 9.2], snout: [7.8, 6.6, 3.9, 0.4], droop: 8.0, limb: [8.6, 5.4, 12.0, 5.4], ear: [3.8, 3.6, 30.0], tail: (Tail::Tuft, 28.0, 2.4), mane: (Mane::Lion, 6.4), eye: 1.6, flex: 0.9, ..PAWED },
            Pelt { back: 0xA87E46, side: 0xBE9456, belly: 0xE0CCA4, leg: 0xBE9456, sock: 0.3, face: 0xB88E52, muzzle: 0xD8C096, mane: 0x6E4424, tail: 0xB48A50, tip: 0x2A1C14, young: Pat::Spots(0x8A6032, 2.6, 0.5), eye: 0xC8923A, grain: 0.12, vary: 0.06, his: true, mark: lion, ..FUR },
        ),
        BEAR => f(
            Four { leg: 15.0, deep: 22.0, wide: 19.0, long: 46.0, loin: 0.94, rump: 0.88, hump: 3.6, slope: 1.0, round: 0.28, neck: [7.0, 6.0, 19.0, 14.6], slim: 0.82, skull: [13.4, 12.4, 11.0], snout: [6.8, 5.9, 6.0, 0.6], droop: 10.0, limb: [11.0, 7.2, 13.6, 7.0], foot: Foot::Bear, ear: [4.0, 3.6, 30.0], tail: (Tail::Stub, 2.6, 3.4), eye: 1.2, flex: 0.45, ..PAWED },
            Pelt { back: 0x4A3222, side: 0x5E4230, belly: 0x4A3426, leg: 0x33241A, sock: 0.7, face: 0x5A3E2C, muzzle: 0x8A6A4C, ear: 0x6A4E38, tail: 0x4A3222, tip: 0x4A3222, eye: 0x33200F, grain: 0.34, vary: 0.22, ..FUR },
        ),
        ICE_BEAR => f(
            Four { leg: 18.0, deep: 24.0, wide: 21.0, long: 58.0, loin: 0.98, rump: 0.96, slope: -2.0, round: 0.28, neck: [13.0, 12.0, 20.0, 13.0], slim: 0.82, skull: [12.4, 11.4, 13.0], snout: [6.6, 6.0, 8.6, 0.6], droop: 12.0, limb: [12.0, 8.4, 15.0, 8.2], foot: Foot::Bear, ear: [3.4, 3.0, 34.0], tail: (Tail::Stub, 3.0, 4.0), eye: 1.2, flex: 0.45, ..PAWED },
            Pelt { back: 0xE8E0CC, side: 0xEEE8D8, belly: 0xE4DAC2, leg: 0xEEE8D8, sock: 0.3, face: 0xEEE8D8, muzzle: 0xE4DCC8, ear: 0xD8CEB8, tail: 0xE8E0CC, tip: 0xE8E0CC, eye: 0x1E1612, grain: 0.12, vary: 0.0, ..FUR },
        ),
        BADGER => f(
            Four { fine: 3.0, leg: 4.6, deep: 8.0, wide: 9.4, long: 21.0, loin: 1.0, rump: 0.98, round: 0.30, neck: [3.0, 6.0, 7.4, 6.0], slim: 0.92, skull: [6.0, 5.2, 6.4], snout: [2.6, 2.4, 4.0, 0.2], droop: 8.0, limb: [3.6, 2.7, 4.6, 2.5], foot: Foot::Bear, ear: [1.8, 1.6, 40.0], tail: (Tail::Stub, 4.6, 2.8), eye: 0.8, ..PAWED },
            Pelt { back: 0x8A8680, side: 0x9A958E, belly: 0x1E1A18, low: 0.30, soft: 0.06, leg: 0x1E1A18, sock: 1.0, face: 0xF0ECE2, muzzle: 0xF0ECE2, ear_tip: WHITE, tail: 0xA8A49C, tip: 0xC8C4BC, pat: Pat::Fleck(0x4A4642, 0.22), eye: 0x1A120E, grain: 0.30, vary: 0.02, mark: badger, ..FUR },
        ),
        WOLVERINE => f(
            Four { fine: 3.0, leg: 7.0, deep: 8.6, wide: 8.4, long: 22.0, loin: 0.98, rump: 0.98, round: 0.30, neck: [3.6, 10.0, 8.2, 6.8], slim: 0.90, skull: [6.8, 5.8, 6.4], snout: [3.4, 3.0, 3.4, 0.2], droop: 8.0, limb: [4.2, 3.2, 5.4, 3.0], foot: Foot::Bear, ear: [2.2, 1.8, 36.0], tail: (Tail::Brush, 8.0, 4.4), eye: 0.9, ..PAWED },
            Pelt { back: 0x33251C, side: 0x3E2C20, belly: 0x2A1E16, leg: 0x1E1612, sock: 0.8, face: 0x3A2A20, muzzle: 0x241A14, tail: 0x33251C, tip: 0x1E1612, eye: 0x33200F, grain: 0.36, vary: 0.05, mark: wolverine, ..FUR },
        ),
        OTTER => f(
            Four { fine: 3.0, leg: 3.8, deep: 6.0, wide: 6.0, long: 21.0, loin: 0.98, rump: 1.0, round: 0.32, neck: [4.0, 10.0, 5.6, 5.0], slim: 0.98, skull: [5.4, 4.0, 5.0], snout: [3.2, 2.4, 2.2, 0.1], droop: 4.0, limb: [2.8, 1.9, 3.6, 1.9], foot: Foot::Web, ear: [1.4, 1.2, 50.0], tail: (Tail::Taper, 14.0, 3.4), eye: 0.8, flex: 1.0, ..PAWED },
            Pelt { back: 0x4A3424, side: 0x5A402C, belly: 0x9A8468, low: 0.24, leg: 0x4A3424, sock: 0.6, face: 0x5A402C, muzzle: 0xB8A488, eye: 0x1A120E, wet: true, grain: 0.18, mark: otter, ..FUR },
        ),
        BEAVER => f(
            Four { fine: 3.0, leg: 3.4, deep: 9.4, wide: 9.6, long: 18.0, loin: 1.0, rump: 1.06, slope: -1.6, round: 0.34, neck: [2.0, 8.0, 8.4, 7.2], slim: 0.92, skull: [6.4, 6.0, 6.2], snout: [4.0, 3.6, 2.4, 0.2], droop: 6.0, limb: [2.8, 1.9, 4.6, 2.3], foot: Foot::Web, ear: [1.6, 1.6, 50.0], tail: (Tail::Paddle, 11.0, 8.0), horn: (Horn::Sabre, 1.8), eye: 0.8, hunts: false, flex: 0.3, ..PAWED },
            Pelt { back: 0x4E3422, side: 0x5E4028, belly: 0x6E5238, leg: 0x33281F, sock: 0.9, face: 0x5E4028, muzzle: 0x6A4C34, tail: 0x3A3230, tip: 0x3A3230, eye: 0x1A120E, grain: 0.28, mark: beaver, ..FUR },
        ),
        RABBIT => f(
            Four { fine: 4.0, leg: 3.4, deep: 5.4, wide: 4.8, long: 10.0, loin: 1.06, rump: 1.14, slope: -1.2, round: 0.30, neck: [1.6, 40.0, 4.4, 3.6], slim: 0.94, skull: [4.0, 4.2, 4.4], snout: [2.4, 2.2, 1.4, 0.1], droop: 10.0, limb: [2.0, 1.4, 3.6, 1.5], knee: [0.46, 0.30], ear: [1.9, 6.0, 12.0], tail: (Tail::Stub, 2.0, 2.4), eye: 0.8, hunts: false, flex: 1.0, ..PAWED },
            Pelt { back: 0x7A6850, side: 0x9A8468, belly: 0xE8E0D0, leg: 0x9A8468, sock: 0.2, face: 0x9A8468, muzzle: 0xB8A488, ear: 0xD8A898, tail: 0x8A765C, tip: WHITE, tip_at: 0.4, pat: Pat::Fleck(0x4A3C2C, 0.16), eye: 0x2A1A12, vary: 0.40, ..FUR },
        ),
        HARE => f(
            Four { fine: 4.0, leg: 6.0, deep: 5.8, wide: 4.8, long: 13.0, loin: 0.94, rump: 1.14, slope: -2.2, round: 0.28, neck: [2.6, 44.0, 4.8, 3.8], slim: 0.88, skull: [4.0, 4.4, 5.0], snout: [2.5, 2.4, 1.8, 0.1], droop: 12.0, limb: [2.0, 1.3, 4.0, 1.5], knee: [0.46, 0.32], ear: [2.0, 9.4, 10.0], tail: (Tail::Stub, 2.2, 2.4), eye: 0.9, hunts: false, flex: 1.0, ..PAWED },
            Pelt { back: 0x8A6A42, side: 0xA8845A, belly: 0xEAE0CC, leg: 0xA8845A, sock: 0.2, face: 0xA8845A, muzzle: 0xC0A47C, ear: 0xD8B8A0, ear_tip: BLACK, tail: 0x3A2E24, tip: WHITE, tip_at: 0.4, pat: Pat::Fleck(0x4A3826, 0.18), eye: 0xB8862E, winter: Some((0xF0EEE8, 0xF6F4F0)), ..FUR },
        ),
        SQUIRREL => f(
            Four { fine: 5.0, leg: 1.9, deep: 2.8, wide: 2.6, long: 6.4, loin: 0.96, rump: 1.1, slope: -0.4, round: 0.30, neck: [1.0, 36.0, 2.5, 2.2], slim: 0.96, skull: [2.5, 2.5, 2.7], snout: [1.3, 1.2, 1.0, 0.1], droop: 10.0, limb: [1.1, 0.7, 1.9, 0.8], ear: [0.9, 1.5, 14.0], tail: (Tail::Brush, 7.4, 3.0), eye: 0.5, hunts: false, flex: 1.0, ..PAWED },
            Pelt { back: 0x9A4A20, side: 0xB05A28, belly: WHITE, low: 0.30, leg: 0xA8562A, sock: 0.4, face: 0xB05A28, muzzle: 0xC07A4A, tail: 0xA04E22, tip: 0x7A3A1A, eye: 0x140E0C, winter: Some((0x7A6A62, 0xF0ECE4)), vary: 0.14, ..FUR },
        ),
        MARMOT => f(
            Four { fine: 3.0, leg: 3.2, deep: 7.0, wide: 7.2, long: 14.0, loin: 1.04, rump: 1.06, round: 0.32, neck: [1.6, 20.0, 6.4, 5.4], slim: 0.94, skull: [5.0, 4.6, 5.0], snout: [3.0, 2.8, 1.8, 0.1], droop: 6.0, limb: [2.4, 1.7, 3.2, 1.7], foot: Foot::Bear, ear: [1.4, 1.2, 50.0], tail: (Tail::Brush, 5.4, 2.4), horn: (Horn::Sabre, 1.2), eye: 0.8, hunts: false, ..PAWED },
            Pelt { back: 0x7A6448, side: 0xA08458, belly: 0xC89A5C, leg: 0x8A6E48, sock: 0.6, face: 0x5E4C3A, muzzle: 0xC8B898, tail: 0x6A543C, tip: 0x33281F, tip_at: 0.6, pat: Pat::Fleck(0x4A3A2A, 0.2), eye: 0x140E0C, ..FUR },
        ),
        DOG => f(
            Four { leg: 11.4, deep: 9.0, wide: 7.2, long: 21.0, neck: [6.4, 36.0, 8.4, 6.6], skull: [6.8, 6.2, 6.8], snout: [3.4, 3.4, 4.8, 0.3], limb: [4.4, 2.6, 6.2, 2.6], ear: [3.0, 4.8, 58.0], tail: (Tail::Brush, 11.0, 2.4), eye: 1.2, ..PAWED },
            Pelt { back: 0x8A6440, side: 0x9A7048, belly: 0xE0D0B4, leg: 0x9A7048, sock: 0.3, face: 0x8A6440, muzzle: 0xC8B090, tail: 0x8A6440, tip: 0xE0D0B4, tip_at: 0.85, pat: Pat::Patch(0xF0EADC), vary: 0.86, eye: 0x4A2E16, ..FUR },
        ),
        CAT => f(
            Four { fine: 4.0, leg: 5.6, deep: 4.8, wide: 4.2, long: 12.6, loin: 0.86, rump: 0.96, neck: [2.6, 34.0, 4.2, 3.7], slim: 0.94, skull: [4.2, 3.8, 3.4], snout: [2.5, 1.9, 0.7, 0.1], droop: 6.0, limb: [2.1, 1.3, 3.2, 1.3], ear: [1.9, 2.3, 16.0], tail: (Tail::Brush, 11.0, 1.5), eye: 0.9, flex: 1.0, ..PAWED },
            Pelt { back: 0x7A6450, side: 0x8E7860, belly: 0xE0D4C0, leg: 0x8E7860, sock: 0.2, face: 0x84705A, muzzle: 0xE0D4C0, tail: 0x8E7860, tip: 0x33281F, tip_at: 0.86, pat: Pat::Bars(0x3E3026, 2.2, 0.36, 1.0), eye: 0x8AAA3A, slit: Slit::Tall, vary: 0.70, ..FUR },
        ),
        SEAL => f(
            Four { leg: 0.8, deep: 14.0, wide: 14.0, long: 40.0, loin: 0.74, rump: 0.52, slope: 5.0, round: 0.34, neck: [5.0, 26.0, 12.0, 9.4], slim: 0.98, skull: [8.8, 8.0, 8.0], snout: [5.2, 4.6, 3.2, 0.3], droop: 6.0, limb: [4.0, 2.6, 3.6, 2.4], splay: 0.7, foot: Foot::Flipper, ear: [0.0, 0.0, 0.0], tail: (Tail::Stub, 3.0, 3.0), eye: 1.9, hunts: false, flex: 0.9, ..PAWED },
            Pelt { back: 0x5E5E60, side: 0x7E7E80, belly: 0xB8B6B0, low: 0.34, leg: 0x4A4A4C, sock: 0.8, face: 0x7A7A7C, muzzle: 0x9A9894, tail: 0x5E5E60, tip: 0x4A4A4C, pat: Pat::Spots(0x3A3A3C, 3.0, 0.45), eye: 0x0E0A0A, wet: true, grain: 0.06, vary: 0.03, mark: seal, ..FUR },
        ),
        // ------------------------------------------------------------- cold blood
        TORTOISE => f(
            Four { fine: 3.0, leg: 4.0, deep: 7.0, wide: 12.0, long: 19.0, loin: 0.98, rump: 0.96, round: 0.34, neck: [5.0, 16.0, 4.6, 3.6], slim: 0.98, skull: [4.0, 3.6, 4.4], snout: [2.8, 2.4, 1.4, 0.2], droop: 0.0, limb: [4.0, 3.4, 4.4, 3.4], splay: 0.55, foot: Foot::Pad, ear: [0.0, 0.0, 0.0], tail: (Tail::Stub, 2.6, 2.0), eye: 0.8, shell: 9.0, flex: 0.0, ..HOOFED },
            Pelt { back: 0x6A6440, side: 0x6E6844, belly: 0x8A7E54, leg: 0x5E5A3C, sock: 0.2, face: 0x7A7450, muzzle: 0x5E5636, tail: 0x5E5A3C, tip: 0x5E5A3C, pat: Pat::Scale(1.4), hoof: 0x4A4430, nose: 0x4A4430, eye: 0x1A120E, grain: 0.06, vary: 0.0, mark: shell, ..FUR },
        ),
        MONITOR => f(
            Four { fine: 3.0, leg: 3.8, deep: 5.4, wide: 7.4, long: 21.0, loin: 1.04, rump: 0.9, round: 0.32, neck: [6.0, 8.0, 5.0, 4.2], slim: 1.0, skull: [4.6, 3.6, 5.2], snout: [3.2, 2.5, 5.0, 0.2], droop: 4.0, limb: [3.0, 2.3, 3.8, 2.4], splay: 0.85, foot: Foot::Lizard, ear: [0.0, 0.0, 0.0], tail: (Tail::Taper, 32.0, 4.8), eye: 0.8, flex: 0.9, ..PAWED },
            Pelt { back: 0x4A4632, side: 0x5E583C, belly: 0xA89C6C, leg: 0x5E583C, sock: 0.1, face: 0x4E4A34, muzzle: 0x6A6444, tail: 0x4A4632, tip: 0x4A4632, pat: Pat::Scale(1.1), horn: 0x2A2620, nose: 0x3A3628, eye: 0xC89A3A, grain: 0.05, vary: 0.0, mark: monitor, ..FUR },
        ),
        CROCODILE => f(
            Four { leg: 5.4, deep: 11.0, wide: 17.0, long: 48.0, loin: 1.0, rump: 0.86, round: 0.30, neck: [7.0, 2.0, 11.0, 9.4], slim: 1.2, skull: [11.0, 7.0, 9.6], snout: [7.2, 4.2, 20.0, 0.6], droop: 2.0, limb: [6.0, 4.4, 7.6, 4.6], splay: 0.80, foot: Foot::Lizard, ear: [0.0, 0.0, 0.0], tail: (Tail::Croc, 52.0, 10.6), eye: 1.4, flex: 0.8, ..PAWED },
            Pelt { back: 0x3A3C28, side: 0x4E5034, belly: 0xB8AE80, low: 0.26, leg: 0x44462E, sock: 0.1, face: 0x44462E, muzzle: 0x4A4C32, tail: 0x3A3C28, tip: 0x3A3C28, pat: Pat::Scale(2.4), horn: 0x4A4636, nose: 0x2E2E20, eye: 0xC8B03A, slit: Slit::Tall, grain: 0.05, vary: 0.0, wet: true, mark: croc, ..FUR },
        ),
        FROG => f(
            Four { fine: 8.0, leg: 0.35, deep: 1.7, wide: 2.5, long: 3.4, loin: 0.9, rump: 0.7, slope: 0.2, round: 0.32, neck: [0.2, 14.0, 1.5, 1.4], slim: 1.3, skull: [2.2, 1.3, 1.5], snout: [1.7, 0.9, 0.7, 0.05], droop: 4.0, limb: [0.5, 0.34, 0.9, 0.42], splay: 0.9, foot: Foot::Web, ear: [0.0, 0.0, 0.0], tail: (Tail::None, 0.0, 0.0), eye: 0.45, hunts: false, flex: 0.2, ..PAWED },
            Pelt { back: 0x5A7A2E, side: 0x6E8A38, belly: 0xE4E0B8, low: 0.36, leg: 0x5E7A32, sock: 0.0, face: 0x5E7E30, muzzle: 0x6E8A3A, nose: 0x5A7A30, eye: 0xD8A83A, slit: Slit::Flat, wet: true, grain: 0.08, vary: 0.0, mark: frog, ..FUR },
        ),
        VIPER => (P::Snake(Snake { fine: 4.0, long: 30.0, thick: 1.9, head: [2.2, 1.6, 2.8], fin: 0.0, maw: false }), Pelt { back: 0x8A7A5A, side: 0x9A8A68, belly: 0x4A4438, low: 0.16, pat: Pat::Scale(0.8), eye: 0xC83A1E, slit: Slit::Tall, grain: 0.06, vary: 0.0, mark: adder, ..FUR }),
        // ------------------------------------------------------------- birds
        HEN => b(
            Bird { body: [6.6, 7.6, 9.6], stand: 14.0, neck: [3.6, 4.6, 3.0, 66.0], skull: [2.9, 3.1, 3.4], beak: [1.8, 1.2, 1.1], leg: [4.8, 0.9, 3.0], wing: [11.0, 6.4], tail: [5.0, 5.0], crest: (Crest::Comb, 1.9), eye: 0.7, ..BIRD },
            Pelt { back: 0xA85E2A, side: 0xC07434, belly: 0xD89A5A, leg: 0xD0A040, face: 0xC07434, tail: 0x6A3A20, tip: 0x33241A, skin: 0xC8242A, horn: 0xD8B048, pat: Pat::Row(0x5A3018, 1.8), eye: 0xC86A1E, vary: 0.45, mark: |a, l, c| if l.male && matches!(a.reg, Reg::Tuft | Reg::Fan) { hx(0x1A3A2E) } else if l.male && a.reg == Reg::Neck { hexed(c, 0xE0902A, 0.6) } else { c }, ..FUR },
        ),
        CROW => b(
            Bird { fine: 4.0, body: [4.4, 4.6, 8.6], stand: 24.0, neck: [1.4, 3.4, 2.9, 40.0], skull: [2.9, 2.9, 3.5], beak: [2.6, 1.1, 1.0], leg: [2.7, 0.6, 2.2], wing: [15.0, 5.4], tip: Tip::Fingers, tail: [5.6, 3.8], eye: 0.6, ..BIRD },
            Pelt { back: 0x1C1C24, side: 0x20202A, belly: 0x24242C, leg: 0x1A1A1E, face: 0x1E1E28, tail: 0x18181E, tip: 0x14141A, horn: 0x1A1A1E, pat: Pat::Row(0x2E2E3E, 1.4), eye: 0x0E0C0C, wet: true, grain: 0.08, vary: 0.0, ..FUR },
        ),
        HERON => b(
            Bird { body: [6.0, 7.0, 13.0], stand: 26.0, neck: [16.0, 3.8, 2.3, 62.0], skull: [2.8, 2.9, 4.6], beak: [6.4, 1.3, 1.1], bill: Bill::Dagger, leg: [15.0, 0.8, 3.8], wing: [27.0, 9.6], tip: Tip::Fingers, tail: [4.6, 4.4], crest: (Crest::Plume, 5.0), eye: 0.8, ..BIRD },
            Pelt { back: 0x7E8894, side: 0x98A2AC, belly: 0xE8EAEA, low: 0.40, leg: 0x7A7448, face: WHITE, tail: 0x7E8894, tip: 0x2A2E38, horn: 0xD8A83A, eye: 0xE8C83A, grain: 0.06, vary: 0.0, mark: heron, ..FUR },
        ),
        CRANE => b(
            Bird { body: [8.0, 8.8, 16.0], stand: 16.0, neck: [21.0, 4.8, 2.7, 68.0], skull: [3.2, 3.3, 5.0], beak: [5.4, 1.4, 1.2], bill: Bill::Dagger, leg: [22.0, 1.0, 3.8], wing: [36.0, 12.0], tip: Tip::Fingers, tail: [6.6, 6.6], eye: 0.8, ..BIRD },
            Pelt { back: 0x9AA0A4, side: 0xAEB4B6, belly: 0xB8BCBC, leg: 0x24242A, face: 0x22242A, tail: 0x8A9094, tip: 0x22242A, tip_at: 0.4, horn: 0x9A9474, eye: 0xD8502A, grain: 0.06, vary: 0.0, mark: crane, ..FUR },
        ),
        FLAMINGO => b(
            Bird { body: [6.0, 6.6, 11.6], stand: 14.0, neck: [22.0, 2.9, 1.9, 70.0], skull: [2.5, 2.5, 3.6], beak: [3.8, 1.5, 1.4], bill: Bill::Bent, leg: [22.0, 0.7, 2.8], web: true, wing: [22.0, 7.4], tip: Tip::Point, tail: [3.6, 3.6], eye: 0.6, ..BIRD },
            Pelt { back: 0xF09AA4, side: 0xF4A8AE, belly: 0xF6C4C4, leg: 0xE8707E, face: 0xF4A8AE, tail: 0xF09AA4, tip: 0xE8506A, horn: 0xF0D0C8, pat: Pat::Row(0xF6C8C8, 1.8), eye: 0xE8D04A, grain: 0.05, vary: 0.0, mark: flamingo, ..FUR },
        ),
        DUCK => b(
            Bird { fine: 4.0, body: [6.0, 5.4, 11.0], stand: 6.0, neck: [3.0, 3.3, 2.7, 58.0], skull: [2.9, 3.0, 3.7], beak: [2.8, 1.3, 1.7], bill: Bill::Flat, leg: [2.2, 0.7, 2.6], web: true, wing: [13.6, 4.4], tip: Tip::Point, tail: [3.0, 3.2], eye: 0.6, ..BIRD },
            Pelt { back: 0x6E5438, side: 0x8A6C48, belly: 0xB89A70, leg: 0xE07A2A, face: 0x7E6040, tail: 0xC8BCA8, tip: 0x8A7A64, horn: 0xC88A3A, eye: 0x140E0C, grain: 0.10, vary: 0.0, mark: duck, ..FUR },
        ),
        GOOSE => b(
            Bird { body: [8.6, 8.4, 17.0], stand: 8.0, neck: [9.0, 5.0, 3.2, 66.0], skull: [3.5, 3.7, 4.8], beak: [2.9, 1.8, 1.7], bill: Bill::Flat, leg: [4.8, 1.0, 3.6], web: true, wing: [23.0, 7.4], tip: Tip::Point, tail: [4.6, 5.0], eye: 0.7, ..BIRD },
            Pelt { back: 0x6A5E52, side: 0x8A7E70, belly: 0xC8C0B2, leg: 0xD87A3A, face: 0x4A3E36, tail: 0x3A322C, tip: 0x4A4038, horn: 0xD87A3A, pat: Pat::Row(0xB8AEA0, 2.4), eye: 0x140E0C, grain: 0.06, vary: 0.0, mark: goose, ..FUR },
        ),
        GULL => b(
            Bird { fine: 4.0, body: [5.0, 4.8, 9.6], stand: 8.0, neck: [2.0, 3.5, 2.9, 42.0], skull: [2.9, 2.9, 3.7], beak: [2.5, 1.0, 0.9], leg: [3.0, 0.6, 2.2], web: true, wing: [18.0, 4.8], tip: Tip::Point, tail: [3.8, 3.8], eye: 0.6, ..BIRD },
            Pelt { back: 0xA0A8B0, side: 0xF0F0EE, belly: 0xF4F4F2, low: 0.62, soft: 0.05, leg: 0xE0A0A0, face: 0xF4F4F2, tail: 0xF0F0EE, tip: 0x22242A, tip_at: 0.9, horn: 0xE0B83A, eye: 0xE8D86A, grain: 0.04, vary: 0.0, ..FUR },
        ),
        EAGLE => b(
            Bird { body: [8.4, 8.8, 15.0], stand: 46.0, neck: [2.6, 6.2, 5.0, 46.0], skull: [4.4, 4.3, 5.4], beak: [3.2, 2.5, 1.7], bill: Bill::Hook, leg: [5.0, 1.5, 3.8], wing: [35.0, 12.4], tip: Tip::Fingers, tail: [9.6, 7.6], eye: 1.0, ..BIRD },
            Pelt { back: 0x3E2A1C, side: 0x4E3624, belly: 0x5A402A, leg: 0xD8B040, face: 0x7A5430, tail: 0x4A3422, tip: 0x2A1C14, horn: 0x33302E, pat: Pat::Row(0x7A5A3A, 2.2), eye: 0xE0A82E, grain: 0.12, vary: 0.05, mark: eagle, ..FUR },
        ),
        VULTURE => b(
            Bird { body: [9.6, 10.0, 16.0], stand: 40.0, neck: [8.0, 4.4, 3.4, 30.0], skull: [3.8, 3.8, 5.2], beak: [3.4, 2.6, 1.7], bill: Bill::Hook, leg: [6.0, 1.4, 3.6], wing: [39.0, 14.4], tip: Tip::Fingers, tail: [7.6, 7.6], crest: (Crest::Ruff, 3.4), eye: 0.9, ..BIRD },
            Pelt { back: 0x5A4636, side: 0x6E5844, belly: 0x5E4A3A, leg: 0x8A8478, face: 0xC89A90, muzzle: 0xC89A90, skin: 0xC8948A, tail: 0x3A2E24, tip: 0x241C18, horn: 0x5A5650, pat: Pat::Row(0x8A7260, 2.4), eye: 0x33200F, grain: 0.12, vary: 0.0, mark: vulture, ..FUR },
        ),
        OWL => b(
            Bird { body: [7.4, 9.0, 9.4], stand: 62.0, neck: [0.8, 6.6, 6.0, 74.0], skull: [6.4, 6.0, 5.2], beak: [1.3, 1.4, 1.0], bill: Bill::Hook, leg: [2.8, 1.2, 2.8], wing: [21.0, 9.0], tail: [4.6, 5.6], crest: (Crest::Tufts, 2.6), eye: 1.7, owl: true, ..BIRD },
            Pelt { back: 0x6A4E32, side: 0x8A6A46, belly: 0xD0B88E, leg: 0xC8AE84, face: 0x8A6A46, tail: 0x7A5C3C, tip: 0x4A3422, horn: 0x2E2A26, pat: Pat::Fleck(0x33241A, 0.22), eye: 0xF0A01E, grain: 0.14, vary: 0.05, mark: owl, ..FUR },
        ),
        GROUSE => b(
            Bird { fine: 4.0, body: [6.4, 6.6, 9.6], stand: 16.0, neck: [2.4, 3.8, 2.8, 58.0], skull: [2.7, 2.7, 3.2], beak: [1.4, 1.1, 1.0], leg: [3.2, 0.8, 2.4], wing: [11.6, 5.4], tail: [4.6, 4.2], eye: 0.6, ..BIRD },
            Pelt { back: 0x6A4A2E, side: 0x8A6440, belly: 0x5A402A, leg: 0xC8BCA8, face: 0x7A5636, tail: 0x3A2A1E, tip: 0x241A14, horn: 0x33302E, eye: 0x140E0C, winter: Some((0xF0F0F0, 0xF6F6F6)), grain: 0.14, vary: 0.04, mark: grouse, ..FUR },
        ),
        STARLING => (P::Swarm(Swarm { fine: 4.0, kind: Mite::Bird, n: 13, size: 6.4 }), Pelt { back: 0x201C2A, side: 0x24202E, belly: 0x2A2634, tail: 0x201C22, tip: 0x181418, horn: 0xD8B040, grain: 0.10, vary: 0.0, mark: starling, ..FUR }),
        FINCH => (P::Swarm(Swarm { fine: 5.0, kind: Mite::Bird, n: 7, size: 4.0 }), Pelt { back: 0x7A6448, side: 0x9A8058, belly: 0xD8C8A0, tail: 0x5A4834, tip: 0x3A2E24, horn: 0x4A443C, grain: 0.10, vary: 0.0, mark: finch, ..FUR }),
        BAT => (P::Swarm(Swarm { fine: 4.0, kind: Mite::Bat, n: 9, size: 4.4 }), Pelt { back: 0x33241C, side: 0x3E2C22, belly: 0x5A4434, skin: 0x33201C, face: 0x33241C, ear: 0x5A3A30, tip: 0x241814, nose: 0x5A3A34, grain: 0.2, vary: 0.0, ..FUR }),
        // ------------------------------------------------------------- water
        TROUT => (P::Fish(Fish { fine: 4.0, long: 16.0, deep: 4.0, wide: 2.3, thick_at: 0.36, tail: [4.4, 3.0, 0.25], back: [0.42, 0.14, 1.9], breast: 1.9, jaw: 0.13, shark: false }), Pelt { back: 0x4A5A34, side: 0x9A9A6A, belly: 0xE4DEC4, low: 0.30, tip: 0x8A7A4A, eye: 0xC8A83A, wet: true, grain: 0.05, vary: 0.0, mark: trout, ..FUR }),
        PIKE => (P::Fish(Fish { fine: 4.0, long: 31.0, deep: 4.8, wide: 3.1, thick_at: 0.50, tail: [5.6, 3.6, 0.45], back: [0.72, 0.12, 2.6], breast: 2.2, jaw: 0.22, shark: false }), Pelt { back: 0x3E4A24, side: 0x66743A, belly: 0xD8D4AE, low: 0.22, tip: 0x8A5A2E, eye: 0xD8B83A, wet: true, grain: 0.05, vary: 0.0, mark: pike, ..FUR }),
        CARP => (P::Fish(Fish { fine: 4.0, long: 19.0, deep: 6.6, wide: 3.5, thick_at: 0.36, tail: [5.6, 3.8, 0.4], back: [0.36, 0.34, 2.1], breast: 2.3, jaw: 0.10, shark: false }), Pelt { back: 0x5E4C26, side: 0xA8843A, belly: 0xE0CC90, low: 0.24, tip: 0x8A5A30, pat: Pat::Scale(1.2), eye: 0xD8A83A, wet: true, grain: 0.05, vary: 0.0, ..FUR }),
        MACKEREL => (P::Swarm(Swarm { fine: 3.0, kind: Mite::Fry, n: 13, size: 11.0 }), Pelt { back: 0x2A5A62, side: 0x9AB0B4, belly: 0xE8ECEA, low: 0.42, tip: 0x5A7074, eye: 0xD8D8C8, wet: true, grain: 0.05, vary: 0.0, mark: mackerel, ..FUR }),
        MINNOW => (P::Swarm(Swarm { fine: 6.0, kind: Mite::Fry, n: 18, size: 3.0 }), Pelt { back: 0x5A6A4A, side: 0xB8C0A8, belly: 0xE8EADA, low: 0.40, tip: 0x9AA08A, eye: 0xD8D8C8, wet: true, grain: 0.05, vary: 0.0, ..FUR }),
        EEL => (P::Snake(Snake { fine: 4.0, long: 29.0, thick: 2.3, head: [2.2, 2.0, 3.0], fin: 1.0, maw: false }), Pelt { back: 0x2E3020, side: 0x4A4A2C, belly: 0xC8B870, low: 0.24, tip: 0x33341F, eye: 0xC8A83A, wet: true, grain: 0.05, vary: 0.0, ..FUR }),
        SHARK => (P::Fish(Fish { fine: 1.5, long: 92.0, deep: 19.0, wide: 15.0, thick_at: 0.34, tail: [27.0, 13.0, 0.5], back: [0.38, 0.11, 12.0], breast: 17.0, jaw: 0.12, shark: true }), Pelt { back: 0x4A545C, side: 0x5E6A72, belly: 0xE4E6E4, low: 0.36, soft: 0.05, tip: 0x4A545C, eye: 0x0E0C0C, wet: true, grain: 0.05, vary: 0.0, mark: shark, ..FUR }),
        JELLYFISH => (P::Jelly(3.0, 11.0, 17.0), Pelt { skin: 0xD8A8C0, tip: 0xC86A8A, belly: 0xE8C8D4, back: 0xD8A8C0, side: 0xD8A8C0, wet: true, grain: 0.04, vary: 0.0, mark: medusa, ..FUR }),
        CRAB => (P::Bug(Bug { fine: 4.0, body: [9.0, 3.2, 6.4], tail: [0.0, 0.0, 0.0], head: [4.0, 1.8, 1.2], pairs: 4, leg: [3.6, 4.2, 1.1], ride: 1.6, jaws: (Jaws::Pincers, 4.6), stalk: 0.9, feelers: 0.0, crab: true, hair: 0.0, cased: false }), Pelt { back: 0x8A4A2A, side: 0xA85A34, belly: 0xE0C8A0, leg: 0xA85A34, horn: 0x2E1E18, eye: 0x0E0A0A, wet: true, grain: 0.10, vary: 0.0, mark: crab, ..FUR }),
        // ------------------------------------------------------------- small and many
        BEES => (P::Swarm(Swarm { fine: 8.0, kind: Mite::Bee, n: 13, size: 1.1 }), Pelt { skin: 0xD8DCE0, eye: 0x140E0C, grain: 0.05, vary: 0.0, mark: bee, ..FUR }),
        BUTTERFLY => (P::Swarm(Swarm { fine: 6.0, kind: Mite::Butterfly, n: 6, size: 2.5 }), Pelt { back: 0x2A2018, side: 0x2A2018, belly: 0x3A2E24, leg: 0x1E1612, grain: 0.05, vary: 0.0, mark: flutter, ..FUR }),
        FIREFLY => (P::Swarm(Swarm { fine: 8.0, kind: Mite::Spark, n: 13, size: 1.1 }), Pelt { leg: 0x241C16, skin: 0xD8F06A, grain: 0.0, vary: 0.0, ..FUR }),
        MOTH => (P::Swarm(Swarm { fine: 6.0, kind: Mite::Moth, n: 6, size: 2.4 }), Pelt { back: 0x8A765C, side: 0x9A866A, belly: 0xA8967A, skin: 0x9A866A, grain: 0.2, vary: 0.0, mark: moth, ..FUR }),
        // ------------------------------------------------------------- the bad places
        RASPER => f(
            Four { leg: 15.0, deep: 11.4, wide: 7.8, long: 30.0, loin: 0.56, rump: 0.72, hump: 1.6, slope: 1.6, neck: [11.0, 14.0, 9.6, 7.4], slim: 0.82, skull: [6.4, 6.4, 6.4], snout: [6.2, 6.4, 3.6, -0.6], droop: 6.0, limb: [4.8, 2.4, 7.4, 2.4], ear: [0.0, 0.0, 0.0], tail: (Tail::Whip, 17.0, 1.7), eye: 0.7, flex: 0.9, ..PAWED },
            Pelt { back: 0x9A6A64, side: 0xB88078, belly: 0xD8A89C, leg: 0x9A625C, sock: 0.6, face: 0xA8706A, muzzle: 0x7A2A2E, tail: 0x9A6A64, tip: 0x6A3A3A, nose: 0x4A0E14, eye: 0xD8D0C0, horn: 0x33201C, wet: true, maw: true, grain: 0.05, vary: 0.0, mark: flayed, ..FUR },
        ),
        TICK => (P::Bug(Bug { fine: 2.0, body: [14.0, 7.0, 14.0], tail: [21.0, 14.0, 19.0], head: [6.0, 4.0, 4.0], pairs: 4, leg: [10.0, 13.0, 2.7], ride: 6.4, jaws: (Jaws::Snout, 6.4), stalk: 0.0, feelers: 0.0, crab: false, hair: 0.0, cased: false }), Pelt { back: 0x3A1E16, side: 0x4A2A1C, belly: 0x5A3A2A, leg: 0x4E2C1C, skin: 0x7A3A44, horn: 0x241612, eye: 0x0E0A0A, wet: true, grain: 0.10, vary: 0.0, mark: tick, ..FUR }),
        SEXTON => (P::Bug(Bug { fine: 3.0, body: [8.4, 5.0, 6.4], tail: [10.4, 6.8, 12.6], head: [5.8, 4.0, 4.4], pairs: 3, leg: [5.6, 7.0, 1.5], ride: 2.8, jaws: (Jaws::Sickles, 3.8), stalk: 0.0, feelers: 4.6, crab: false, hair: 1.6, cased: true }), Pelt { back: 0x16140F, side: 0x1C1A16, belly: 0x33281C, leg: 0x1A1814, skin: 0xB08A4A, horn: 0x140F0C, eye: 0x4A3A2A, wet: true, grain: 0.08, vary: 0.0, mark: sexton, ..FUR }),
        LANCET => b(
            Bird { fine: 2.0, body: [9.6, 11.0, 19.0], stand: 22.0, neck: [30.0, 5.4, 3.2, 64.0], skull: [4.4, 4.4, 7.4], beak: [15.0, 2.3, 1.7], bill: Bill::Lance, leg: [32.0, 1.5, 6.4], wing: [30.0, 13.0], tip: Tip::Skin, tail: [0.0, 0.0], eye: 1.1, ..BIRD },
            Pelt { back: 0xA8706A, side: 0xB87E74, belly: 0xD0A090, leg: 0x7A4A44, face: 0xA86E66, skin: 0x8A4A4A, tail: 0x8A4A4A, tip: 0x6A2A30, horn: 0xD8CAA8, eye: 0xF0E4C8, wet: true, grain: 0.05, vary: 0.0, mark: lancet, ..FUR },
        ),
        TEAR_MOTH => (P::Swarm(Swarm { fine: 3.0, kind: Mite::Moth, n: 3, size: 14.0 }), Pelt { back: 0x7A6A62, side: 0x8E7E74, belly: 0xA8988C, skin: 0x9A8A7E, grain: 0.3, vary: 0.0, mark: tears, ..FUR }),
        SLOUGH_EEL => (P::Snake(Snake { fine: 3.0, long: 58.0, thick: 6.4, head: [6.6, 6.0, 5.0], fin: 0.0, maw: true }), Pelt { back: 0x8A5A5E, side: 0xA8706E, belly: 0xD0A098, skin: 0xB87E78, low: 0.3, eye: 0x33181A, wet: true, grain: 0.05, vary: 0.0, mark: slough, ..FUR }),
        OSSIFRAGE => b(
            Bird { body: [9.6, 10.4, 19.0], stand: 34.0, neck: [5.4, 7.0, 5.0, 42.0], skull: [4.9, 4.6, 6.2], beak: [4.6, 3.0, 2.0], bill: Bill::Hook, leg: [6.4, 1.7, 4.4], wing: [45.0, 13.4], tip: Tip::Fingers, tail: [15.0, 8.6], eye: 1.2, ..BIRD },
            Pelt { back: 0x2A2624, side: 0x33302C, belly: 0xC87A38, low: 0.5, leg: 0x8A7E70, face: 0xD8A868, tail: 0x24201E, tip: 0x1A1716, horn: 0x4A443E, pat: Pat::Row(0x5E564C, 2.4), eye: 0xD81E1A, grain: 0.10, vary: 0.0, mark: ossifrage, ..FUR },
        ),
        SOLIFUGE => (P::Bug(Bug { fine: 2.0, body: [9.6, 7.4, 13.0], tail: [12.0, 8.4, 21.0], head: [11.0, 8.4, 7.4], pairs: 4, leg: [11.0, 15.0, 2.3], ride: 6.0, jaws: (Jaws::Shears, 9.6), stalk: 0.0, feelers: 19.0, crab: false, hair: 3.0, cased: false }), Pelt { back: 0xA87A3E, side: 0xB88A4A, belly: 0xD8B47A, leg: 0xB88848, skin: 0xC8A064, horn: 0x33160E, eye: 0x0E0A0A, grain: 0.14, vary: 0.0, mark: solifuge, ..FUR }),
        PITJAW => (P::Bug(Bug { fine: 2.0, body: [12.0, 7.4, 9.6], tail: [21.0, 13.0, 23.0], head: [10.0, 5.0, 8.4], pairs: 3, leg: [6.4, 8.4, 2.3], ride: 3.0, jaws: (Jaws::Sickles, 15.0), stalk: 0.0, feelers: 0.0, crab: false, hair: 3.4, cased: false }), Pelt { back: 0x7A6448, side: 0x8A7254, belly: 0xA88E68, leg: 0x7A6448, skin: 0x8E7658, horn: 0x4A2616, eye: 0x140E0C, grain: 0.24, vary: 0.0, mark: pitjaw, ..FUR }),
        CRACKER => f(
            Four { leg: 21.0, deep: 20.0, wide: 15.0, long: 40.0, loin: 0.70, rump: 0.68, hump: 4.0, slope: 7.0, neck: [11.0, 26.0, 20.0, 16.0], slim: 0.80, skull: [15.0, 14.0, 13.0], snout: [9.6, 9.0, 8.0, 0.6], droop: 8.0, limb: [9.6, 5.0, 11.4, 4.6], ear: [4.4, 4.0, 40.0], tail: (Tail::Stub, 6.0, 3.0), mane: (Mane::Crest, 4.0), eye: 1.1, ..PAWED },
            Pelt { back: 0x8A8072, side: 0xA89C8A, belly: 0xC8BCA8, leg: 0x5A4E42, sock: 0.7, face: 0xB8AC98, muzzle: 0x6A2A24, mane: 0x4A4036, tail: 0x5A4E42, tip: 0x33291F, pat: Pat::Bars(0x5A4E42, 7.0, 0.22, 1.2), eye: 0xE4DCC8, grain: 0.24, vary: 0.0, mark: hyena, ..FUR },
        ),
        NAILBACK => f(
            Four { leg: 5.4, deep: 11.6, wide: 12.0, long: 23.0, loin: 1.04, rump: 1.02, round: 0.32, neck: [3.4, 10.0, 9.6, 7.4], slim: 0.90, skull: [6.8, 6.8, 7.4], snout: [4.6, 4.2, 3.4, 0.3], droop: 12.0, limb: [4.6, 3.2, 5.6, 3.2], foot: Foot::Bear, ear: [2.0, 1.8, 60.0], tail: (Tail::Stub, 4.6, 3.0), horn: (Horn::Sabre, 2.4), mane: (Mane::Quill, 13.0), eye: 0.9, hunts: false, flex: 0.2, ..PAWED },
            Pelt { back: 0x2E241E, side: 0x3A2E26, belly: 0x4A3C30, leg: 0x241C18, sock: 0.8, face: 0x3A2E26, muzzle: 0x5A4A3C, horn: 0xE4DCC8, tail: 0x3A2E26, tip: 0xE4DCC8, eye: 0x140E0C, grain: 0.30, vary: 0.0, mark: nails, ..FUR },
        ),
        IRON_SNAIL => (P::Snail(2.0, 36.0, 15.0, 22.0), Pelt { back: 0x7A5A50, side: 0x8A665A, belly: 0xA8806E, skin: 0x8E5E54, eye: 0x140E0C, wet: true, grain: 0.10, vary: 0.0, mark: iron, ..FUR }),
        RUST_RAT => f(
            Four { fine: 3.0, leg: 3.2, deep: 5.6, wide: 5.2, long: 13.0, loin: 1.04, rump: 1.06, round: 0.30, neck: [2.0, 14.0, 5.0, 4.2], slim: 0.94, skull: [4.0, 3.9, 4.6], snout: [2.1, 2.0, 2.8, 0.1], droop: 6.0, limb: [1.9, 1.3, 2.9, 1.3], ear: [2.0, 2.2, 42.0], tail: (Tail::Whip, 13.0, 0.9), horn: (Horn::Sabre, 1.7), eye: 0.8, hunts: false, flex: 0.7, ..PAWED },
            Pelt { back: 0x4E3428, side: 0x6A4632, belly: 0x9A6E52, leg: 0xA87A6A, sock: 0.4, face: 0x5E3E2E, muzzle: 0x8A6250, ear: 0xC89086, tail: 0xB88078, tip: 0xB88078, pat: Pat::Fleck(0x9A5226, 0.18), eye: 0xC82A1A, grain: 0.34, vary: 0.0, mark: rat, ..FUR },
        ),
        CINDER_ADDER => (P::Snake(Snake { fine: 3.0, long: 48.0, thick: 3.6, head: [4.4, 3.0, 5.0], fin: 0.0, maw: false }), Pelt { back: 0x24201E, side: 0x2E2826, belly: 0x5A2A18, low: 0.2, pat: Pat::Scale(1.1), eye: 0xF0C83A, slit: Slit::Tall, grain: 0.08, vary: 0.0, mark: scorched, ..FUR }),
        SALAMANDER => f(
            Four { leg: 4.6, deep: 11.0, wide: 15.0, long: 34.0, loin: 1.0, rump: 0.88, round: 0.34, neck: [3.6, 2.0, 10.6, 9.6], slim: 1.3, skull: [15.0, 7.4, 11.0], snout: [12.0, 5.6, 4.6, 0.3], droop: 2.0, limb: [5.2, 4.0, 6.2, 4.2], splay: 0.85, foot: Foot::Web, ear: [0.0, 0.0, 0.0], tail: (Tail::Taper, 32.0, 8.6), eye: 1.0, hunts: false, flex: 0.9, ..PAWED },
            Pelt { back: 0x1C1816, side: 0x24201C, belly: 0x33241C, leg: 0x24201C, sock: 0.1, face: 0x201C1A, muzzle: 0x2A2420, nose: 0x140F0C, tail: 0x1C1816, tip: 0x1C1816, eye: 0xF0A81E, wet: true, grain: 0.10, vary: 0.0, mark: ember, ..FUR },
        ),
        VENT_CRAB => (P::Bug(Bug { fine: 2.0, body: [21.0, 8.4, 15.0], tail: [0.0, 0.0, 0.0], head: [10.0, 4.6, 3.4], pairs: 4, leg: [9.6, 11.0, 3.0], ride: 4.6, jaws: (Jaws::Pincers, 13.0), stalk: 0.0, feelers: 7.4, crab: true, hair: 5.4, cased: false }), Pelt { back: 0xD8CCB4, side: 0xE0D6C0, belly: 0xEDE6D4, leg: 0xD8CCB4, skin: 0xE4DCC0, horn: 0x5A4A40, eye: 0xD8B8A8, wet: true, grain: 0.10, vary: 0.0, mark: ventcrab, ..FUR }),
        CYST_SOW => f(
            Four { fine: 1.5, leg: 13.0, deep: 25.0, wide: 22.0, long: 50.0, loin: 1.12, rump: 0.92, hump: 5.0, slope: 4.0, round: 0.30, neck: [5.0, -4.0, 23.0, 18.0], slim: 0.84, skull: [14.0, 15.0, 14.0], snout: [7.8, 8.0, 11.0, 1.6], droop: 22.0, limb: [10.4, 5.0, 13.0, 5.0], ear: [6.4, 9.6, 84.0], tail: (Tail::Whip, 9.0, 1.8), horn: (Horn::Boar, 10.0), eye: 1.2, ..HOOFED },
            Pelt { back: 0xA87068, side: 0xB87E74, belly: 0xD0988A, leg: 0x8A5850, sock: 0.7, face: 0xA86E66, muzzle: 0x9A5E58, nose: 0x7A3A3A, tail: 0xA87068, tip: 0x8A5850, eye: 0xE4DCC8, wet: true, grain: 0.06, vary: 0.0, mark: cysts, ..FUR },
        ),
        _ => (P::Machine, FUR),
    }
}
