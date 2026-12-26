//! Animals, built from jointed boxes and painted by their genes.

use super::props::{Quad, M, W};
use crate::color::Rgb;
use crate::genome::Coat;
use crate::life::beast::*;
use glam::Vec3;

/// What a piece of an animal does when it moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint { Body, Head, Leg(u8), Tail, Wing(i8) }

/// One rigid piece. Its quads are measured from its own joint; `at` is where that joint
/// sits on the standing animal. Texels, front toward -z.
pub struct Piece {
    pub joint: Joint,
    pub at: Vec3,
    pub quads: Vec<Quad>,
}

#[derive(Clone, Copy, PartialEq)]
enum Horn { None, Antler, Curl, Bull, Tusk }

struct Build {
    trunk: [f32; 3],
    leg: [f32; 2],
    /// length, and pitch above level in degrees
    neck: [f32; 2],
    head: [f32; 3],
    snout: [f32; 3],
    /// width, height, how far they stick out sideways
    ear: [f32; 3],
    tail: [f32; 2],
    horn: Horn,
    tex: &'static str,
}

fn plan(k: u8) -> Build {
    let b = |trunk, leg, neck, head, snout, ear, tail, horn, tex| Build { trunk, leg, neck, head, snout, ear, tail, horn, tex };
    match k {
        DEER => b([12.0, 13.0, 30.0], [20.0, 3.4], [13.0, 56.0], [7.0, 7.0, 9.0], [4.4, 4.4, 6.0], [3.0, 6.0, 0.5], [5.0, 3.0], Horn::Antler, "fur"),
        BOAR => b([14.0, 15.0, 28.0], [9.0, 4.4], [4.0, 6.0], [11.0, 11.0, 12.0], [6.0, 6.0, 8.0], [4.0, 4.4, 0.2], [6.0, 1.4], Horn::Tusk, "fur"),
        RABBIT => b([5.0, 5.6, 8.0], [3.0, 1.8], [1.4, 30.0], [4.4, 4.4, 5.0], [2.4, 2.0, 1.2], [1.6, 6.4, 0.0], [2.4, 2.4], Horn::None, "fur"),
        FOX => b([7.0, 7.0, 16.0], [8.0, 2.2], [4.0, 34.0], [6.6, 6.0, 7.0], [3.0, 2.8, 5.0], [3.0, 4.2, 0.0], [14.0, 5.4], Horn::None, "fur"),
        WOLF => b([10.0, 11.0, 25.0], [14.0, 3.4], [6.0, 28.0], [8.6, 8.0, 9.0], [4.4, 4.0, 7.0], [3.0, 4.6, 0.0], [14.0, 4.4], Horn::None, "fur"),
        BEAR => b([23.0, 24.0, 42.0], [14.0, 8.0], [5.0, 4.0], [15.0, 14.0, 14.0], [8.0, 7.0, 7.0], [4.4, 4.0, 0.0], [3.0, 3.0], Horn::None, "fur"),
        GOAT => b([10.0, 12.0, 22.0], [13.0, 3.0], [7.0, 50.0], [6.4, 7.0, 9.0], [4.0, 4.0, 4.0], [4.0, 2.4, 1.0], [4.0, 2.4], Horn::Curl, "fur"),
        SHEEP => b([15.0, 15.0, 25.0], [10.0, 3.2], [4.0, 30.0], [7.0, 8.0, 9.0], [5.0, 4.4, 3.0], [4.0, 2.4, 1.0], [4.0, 4.0], Horn::None, "fleece"),
        COW => b([22.0, 22.0, 46.0], [20.0, 5.4], [8.0, 14.0], [11.0, 11.0, 13.0], [9.0, 7.0, 6.0], [5.0, 3.0, 1.0], [20.0, 1.8], Horn::Bull, "fur"),
        PIG => b([15.0, 14.0, 30.0], [8.0, 4.4], [2.0, 4.0], [11.0, 11.0, 11.0], [6.0, 5.0, 4.0], [4.4, 5.0, 0.3], [4.0, 1.2], Horn::None, "fur"),
        HORSE => b([16.0, 18.0, 46.0], [27.0, 4.6], [20.0, 50.0], [8.0, 9.0, 16.0], [6.6, 6.6, 6.0], [2.4, 4.4, 0.0], [20.0, 4.0], Horn::None, "fur"),
        DOG => b([8.6, 9.0, 20.0], [11.0, 2.8], [4.0, 34.0], [8.0, 7.6, 8.0], [4.0, 3.8, 5.0], [3.0, 5.0, 0.4], [9.0, 2.2], Horn::None, "fur"),
        CAT => b([5.0, 5.4, 12.0], [6.0, 1.8], [2.0, 28.0], [5.6, 5.0, 5.0], [2.6, 2.0, 1.4], [2.0, 2.4, 0.0], [11.0, 1.6], Horn::None, "fur"),
        HEN => b([6.6, 7.0, 9.0], [5.0, 1.2], [4.0, 72.0], [3.6, 4.0, 4.0], [1.6, 1.2, 2.0], [0.0; 3], [5.0, 4.0], Horn::None, "plume"),
        _ => b([4.4, 4.4, 8.0], [3.0, 0.8], [1.4, 30.0], [3.2, 3.0, 3.4], [1.2, 1.2, 3.0], [0.0; 3], [5.0, 3.0], Horn::None, "plume"),
    }
}

/// The colours a kind goes by, moved toward what its genes say.
fn paint(k: u8, c: &Coat) -> (Rgb, Rgb) {
    let own = Rgb(c.base[0], c.base[1], c.base[2]);
    let white = Rgb(c.patch[0], c.patch[1], c.patch[2]);
    let (wild, share, belly) = match k {
        DEER => (0xA8703E, 0.25, 0xE8D8BC),
        BOAR => (0x4E3C30, 0.25, 0x5E4A3C),
        RABBIT => (0x9A8468, 0.55, 0xE8E0D0),
        FOX => (0xD0692A, 0.12, 0xF2EADC),
        WOLF => (0x7E7A76, 0.25, 0xC8C2B8),
        BEAR => (0x4A3222, 0.25, 0x5E4230),
        GOAT => (0xC8B89C, 0.6, 0xEAE2D2),
        SHEEP => (0xF2ECDE, 0.12, 0xF2ECDE),
        PIG => (0xE8A898, 0.22, 0xF0BCAC),
        HEN => (0xC87A3A, 0.55, 0xF2E6CC),
        CROW => (0x22222A, 0.05, 0x2A2A34),
        HORSE => (0x7A4A2A, 0.75, 0x8A5A36),
        _ => (0x9A7048, 0.9, 0xEDE4D2),
    };
    // even a black coat has a sheen, or there is nothing to see but a hole
    let base = Rgb::hex(wild).mix(own, share).mix(Rgb::hex(0xC8B4A4), 0.16);
    (base, Rgb::hex(belly).mix(white, 0.3))
}

pub fn build(k: u8, coat: &Coat, male: bool) -> Vec<Piece> {
    let p = plan(k);
    let (base, pale) = paint(k, coat);
    let spotted = coat.white > 0.35 && matches!(k, COW | GOAT | HORSE | DOG | CAT | PIG | RABBIT);
    let bird = matches!(k, HEN | CROW);
    let mut out = vec![];
    let [tw, th, tl] = p.trunk;
    let [lh, lt] = p.leg;
    let fluff = if coat.long || k == SHEEP { 1.12 } else { 1.0 };
    let new = || M::fresh(0, 2, 1);

    // ---- trunk, about its own middle
    let mid = Vec3::new(0.0, lh + th * 0.5, 0.0);
    let mut m = new();
    let (w, h, l) = (tw * fluff, th * fluff, tl * if k == SHEEP { 1.04 } else { 1.0 });
    m.t(0.0, -h * 0.5, 0.0, w, h, l, p.tex, base);
    // deeper in front, tucked behind
    m.t(0.0, -h * 0.56, -l * 0.22, w * 0.94, h * 0.9, l * 0.5, p.tex, base.scale(0.97));
    m.t(0.0, -h * 0.5 - 0.3, l * 0.05, w * 0.72, h * 0.3, l * 0.82, p.tex, if k == SHEEP { base } else { pale });
    if spotted {
        for (i, (x, y, z)) in [(0.52, 0.1, -0.3), (-0.52, 0.2, 0.15), (0.52, -0.05, 0.3), (-0.52, -0.1, -0.2), (0.1, 0.52, 0.1)].into_iter().enumerate() {
            if (i as f32) < coat.white * 7.0 {
                let s = 0.26 + 0.3 * coat.white;
                let top = y > 0.5;
                m.t(x * (w + 0.3), y * h - if top { 0.4 } else { h * s * 0.5 }, z * l, if top { w * s * 1.4 } else { 0.8 }, if top { 0.8 } else { h * s }, l * s, p.tex, pale);
            }
        }
    }
    match k {
        BOAR => m.t(0.0, h * 0.44, -l * 0.12, w * 0.3, 3.4, l * 0.7, p.tex, base.scale(0.6)),
        BEAR => m.t(0.0, h * 0.36, -l * 0.26, w * 0.7, 5.0, l * 0.34, p.tex, base.scale(0.92)),
        COW if !male => m.t(0.0, -h * 0.5 - 4.0, l * 0.26, 9.0, 5.0, 9.0, "fur", Rgb::hex(0xE8A8A0)),
        _ => {}
    }
    out.push(Piece { joint: Joint::Body, at: mid, quads: m.q });

    // ---- head and neck, about the root of the neck
    let mut m = new();
    let a = p.neck[1].to_radians();
    let nl = p.neck[0];
    let dir = Vec3::new(0.0, a.sin(), -a.cos());
    let [hw, hh, hl] = p.head;
    let end = dir * nl;
    if nl > 1.0 {
        let t = if k == HORSE { hw * 0.92 } else { hw * 0.72 };
        let c = dir * nl * 0.45;
        m.r(c.x, c.y, c.z, t * fluff, t * 1.15 * fluff, nl + 4.0, [p.neck[1], 0.0, 0.0], p.tex, base);
        if matches!(k, HORSE) {
            m.r(c.x, c.y + t * 0.62 * a.cos(), c.z + t * 0.62 * a.sin(), 1.8, 4.0, nl + 5.0, [p.neck[1], 0.0, 0.0], "fur", base.scale(0.45));
        }
        if k == WOLF {
            m.r(c.x, c.y, c.z, t * 1.35, t * 1.3, nl * 0.7, [p.neck[1], 0.0, 0.0], p.tex, base.scale(0.93));
        }
    }
    let face = if k == SHEEP { Rgb::hex(0x3A302A).mix(pale, coat.white * 0.9) } else { base };
    let hc = end + Vec3::new(0.0, hh * 0.18, -hl * 0.32);
    m.t(hc.x, hc.y - hh * 0.5, hc.z, hw, hh, hl, if k == SHEEP { "fur" } else { p.tex }, face);
    if k == SHEEP {
        m.t(0.0, hc.y + hh * 0.30, hc.z + 1.0, hw * 1.1, hh * 0.4, hl * 0.7, "fleece", base);
    }
    let [sw, sh, sl] = p.snout;
    let sy = hc.y - hh * 0.5 + if k == PIG { hh * 0.18 } else { 0.4 };
    let sz = hc.z - hl * 0.5 - sl * 0.5;
    let muzzle = match k { PIG => Rgb::hex(0xD88878), COW => Rgb::hex(0xE0B0A0), HEN | CROW => Rgb::hex(if k == HEN { 0xE8B030 } else { 0x1A1A1E }), FOX | WOLF | DOG | CAT | RABBIT => pale, _ => face.scale(0.86) };
    m.t(0.0, sy, sz, sw, sh, sl, if bird { "plaster_white" } else { "fur" }, muzzle);
    if !bird {
        m.t(0.0, sy + sh * 0.55, sz - sl * 0.5, sw * 0.5, sh * 0.42, 0.7, "plaster_white", if k == PIG { Rgb::hex(0xA85848) } else { Rgb::hex(0x1E1618) });
    }
    // eyes: hunters' face forward and catch the light
    let hunts = matches!(k, WOLF | FOX | BEAR | CAT);
    for s in [-1.0, 1.0] {
        let (ex, ez) = if hunts || k == DOG { (s * hw * 0.27, hc.z - hl * 0.5 - 0.2) } else { (s * (hw * 0.5 + 0.1), hc.z - hl * 0.18) };
        let (w0, d0) = if hunts || k == DOG { (hw * 0.18, 0.6) } else { (0.6, hl * 0.2) };
        let ey = hc.y + hh * 0.06;
        if hunts {
            m.glow(ex, ey, ez, w0, hh * 0.15, d0, "plaster_white", Rgb::hex(if k == CAT { 0x6E9C36 } else { 0xA87E26 }));
            m.t(ex, ey, ez - 0.2, w0 * 0.4, hh * 0.16, d0, "plaster_white", Rgb::hex(0x14100E));
        } else {
            m.t(ex, ey, ez, w0, hh * 0.18, d0, "plaster_white", Rgb::hex(0x1A1212));
            m.t(ex + s * 0.05, ey + hh * 0.10, ez - 0.1, w0 * 1.1, hh * 0.06, d0 * 0.5, "plaster_white", W);
        }
        let [ew, eh, out_] = p.ear;
        if ew > 0.0 {
            let x = s * (hw * (0.32 + 0.2 * out_) + ew * 0.5 * out_);
            let tilt = s * (12.0 + 62.0 * out_);
            m.r(x, hc.y + hh * 0.5 + eh * 0.36 * (1.0 - out_ * 0.7), hc.z + hl * 0.18, ew, eh, 1.4, [0.0, 0.0, -tilt], "fur", face.scale(0.9));
            m.r(x, hc.y + hh * 0.5 + eh * 0.34 * (1.0 - out_ * 0.7), hc.z + hl * 0.18 - 0.7, ew * 0.55, eh * 0.7, 0.4, [0.0, 0.0, -tilt], "fur", Rgb::hex(0xD8A098));
        }
        // ---- horn
        let bone = Rgb::hex(0xD8CCB0);
        let top = hc.y + hh * 0.5;
        match p.horn {
            Horn::Antler if male => {
                m.r(s * 3.4, top + 4.0, hc.z + 2.0, 1.4, 9.0, 1.4, [-14.0, 0.0, -s * 26.0], "bio_bone", bone);
                m.r(s * 7.0, top + 9.6, hc.z + 2.0, 1.2, 9.0, 1.2, [10.0, 0.0, -s * 14.0], "bio_bone", bone);
                m.r(s * 5.2, top + 7.6, hc.z - 1.6, 1.0, 6.0, 1.0, [48.0, 0.0, -s * 8.0], "bio_bone", bone);
                m.r(s * 8.6, top + 13.4, hc.z + 4.6, 1.0, 6.0, 1.0, [-44.0, 0.0, -s * 6.0], "bio_bone", bone);
            }
            Horn::Curl if coat.horn > 0.35 => {
                m.r(s * 2.2, top + 2.0, hc.z + 1.8, 2.0, 5.4 * coat.horn, 2.0, [-34.0, 0.0, -s * 12.0], "bio_bone", bone.scale(0.8));
                m.r(s * 3.0, top + 4.0, hc.z + 5.0, 1.7, 5.0 * coat.horn, 1.7, [-86.0, 0.0, -s * 16.0], "bio_bone", bone.scale(0.8));
            }
            Horn::Bull if coat.horn > 0.5 => {
                m.r(s * (hw * 0.5 + 2.4), top - 0.6, hc.z + 1.6, 6.0 * coat.horn, 2.0, 2.0, [0.0, 0.0, s * 18.0], "bio_bone", bone);
                m.r(s * (hw * 0.5 + 5.6), top + 2.0, hc.z + 1.2, 1.7, 4.4 * coat.horn, 1.7, [14.0, 0.0, 0.0], "bio_bone", bone);
            }
            Horn::Tusk => m.r(s * 3.2, sy + 1.6, sz - 1.0, 1.0, 4.4, 1.0, [22.0, 0.0, -s * 18.0], "bio_bone", bone),
            _ => {}
        }
    }
    if k == HEN {
        m.t(0.0, hc.y + hh * 0.5 - 0.3, hc.z, 0.8, if male { 2.4 } else { 1.4 }, 3.0, "plaster_white", Rgb::hex(0xD02A2A));
        m.t(0.0, sy - 1.6, hc.z - hl * 0.5 - 0.2, 0.9, 1.8, 0.8, "plaster_white", Rgb::hex(0xD02A2A));
    }
    if k == GOAT {
        m.t(0.0, sy - 3.4, sz + 1.0, 1.6, 3.6, 1.4, "fur", pale);
    }
    let up = if matches!(k, HEN | CROW) { 0.30 } else { 0.16 };
    out.push(Piece { joint: Joint::Head, at: Vec3::new(0.0, lh + th * (0.5 + up), -tl * 0.44), quads: m.q });

    // ---- legs, about the hip
    let n = if bird { 2 } else { 4 };
    for i in 0..n {
        let s = if i % 2 == 0 { -1.0 } else { 1.0 };
        let front = i < 2 && !bird;
        let mut m = new();
        let top = lh + th * 0.22;
        let foot = match k { DEER | GOAT | SHEEP | COW | PIG | HORSE | BOAR => Rgb::hex(0x2A211C), HEN | CROW => Rgb::hex(if k == HEN { 0xD89A30 } else { 0x1E1E22 }), _ => base.scale(0.82) };
        let low = match k { FOX => Rgb::hex(0x2A2220), SHEEP => face, HEN | CROW => foot, DEER | HORSE => base.scale(0.8), _ => base.scale(0.92) };
        let tx = if bird { "plaster_white" } else { "fur" };
        // thigh, shank, hoof
        if !bird {
            m.t(0.0, -top * 0.52, 0.0, lt * 1.5, top * 0.52, lt * if front { 1.5 } else { 1.9 }, p.tex, base.scale(0.96));
        }
        m.t(0.0, -top + 1.0, if front { 0.0 } else { lt * 0.12 }, lt, top * if bird { 0.9 } else { 0.56 }, lt, tx, low);
        m.t(0.0, -top, -lt * 0.18, lt * 1.2, (lt * 0.5).clamp(0.8, 3.0), lt * 1.5, tx, foot);
        let z = if bird { 0.0 } else if front { -tl * 0.36 } else { tl * 0.36 };
        out.push(Piece { joint: Joint::Leg(i as u8), at: Vec3::new(s * (tw * 0.5 - lt * 0.62).max(lt * 0.6), top, z), quads: m.q });
    }

    // ---- tail
    let [ta, tt] = p.tail;
    let mut m = new();
    match k {
        FOX => {
            m.t(0.0, -tt * 0.5, ta * 0.36, tt, tt, ta * 0.75, "fur", base);
            m.t(0.0, -tt * 0.42, ta * 0.86, tt * 0.8, tt * 0.84, ta * 0.3, "fur", pale);
        }
        COW => {
            m.t(0.0, -ta, 0.6, tt, ta, tt, "fur", base.scale(0.9));
            m.t(0.0, -ta - 3.0, 0.6, tt * 2.0, 5.0, tt * 2.0, "fur", base.scale(0.4));
        }
        HORSE => m.t(0.0, -ta, 1.4, tt, ta, tt * 0.8, "fur", base.scale(0.45)),
        HEN | CROW => m.r(0.0, 1.6, ta * 0.4, tt, 1.2, ta, [if k == HEN { -40.0 } else { 0.0 }, 0.0, 0.0], "plume", if male { base.scale(0.5) } else { base.scale(0.8) }),
        _ => m.t(0.0, -tt * 0.5, ta * 0.5, tt, tt, ta, p.tex, base.scale(0.95)),
    }
    out.push(Piece { joint: Joint::Tail, at: Vec3::new(0.0, lh + th * if bird { 0.7 } else { 0.86 }, tl * 0.48), quads: m.q });

    if bird {
        for s in [-1.0f32, 1.0] {
            let mut m = new();
            m.t(s * 0.5, -th * 0.62, tl * 0.05, 1.1, th * 0.66, tl * 0.78, "plume", base.scale(0.86));
            m.t(s * 0.6, -th * 0.72, tl * 0.34, 0.9, th * 0.4, tl * 0.5, "plume", base.scale(0.7));
            out.push(Piece { joint: Joint::Wing(s as i8), at: Vec3::new(s * tw * 0.5, lh + th * 0.86, -tl * 0.06), quads: m.q });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::{Genome, Population, BEAST};
    use crate::rng::Rng;

    #[test]
    fn every_animal_has_all_its_pieces() {
        let mut r = Rng::new(4);
        for (i, q) in KINDS.iter().enumerate().filter(|k| !k.1.machine) {
            for male in [false, true] {
                let c = Coat::of(&Genome::founder(&BEAST, &Population::default(), male, &mut r));
                let v = build(i as u8, &c, male);
                let legs = v.iter().filter(|p| matches!(p.joint, Joint::Leg(_))).count();
                assert_eq!(legs, if matches!(i as u8, HEN | CROW) { 2 } else { 4 }, "{}", q.name);
                let all = || v.iter().flat_map(|p| p.quads.iter().flat_map(move |q| q.p.map(|a| a + p.at)));
                let low = all().map(|p| p.y).fold(f32::MAX, f32::min);
                let long = all().map(|p| p.z).fold(f32::MIN, f32::max) - all().map(|p| p.z).fold(f32::MAX, f32::min);
                assert!(low.abs() < 0.6, "{} stands at {low}", q.name);
                let want = q.size[2] * 32.0;
                assert!((0.8..2.2).contains(&(long / want)), "{} is {long} long, not {want}", q.name);
            }
        }
    }
}
