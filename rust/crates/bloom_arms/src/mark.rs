//! What is stamped, stencilled and scratched on a weapon: whose make it is, the number it has in somebody's book, a
//! crest, a name. And what years in a holster do to it: bright chips along its edges.
//!
//! A mark goes where there is room for it: a bare place on a flank that nothing stands in front of. It can be read from
//! both sides.

use crate::dice::{at, Dice};
use crate::kit::Bench;
use crate::look::Look;
use crate::paint::{blend, lab, Facing, Mat, Rgba, Role, DRAWN};
use crate::parts::Slot;
use crate::skin::{lies, slot, Lie};
use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub enum What {
    /// letters as in `Look::ink`, a full stop leaves what is there
    Drawn(&'static [&'static str]),
    /// so many figures, in this ink; which, the dice say
    Number(u8, char),
    /// this, in this ink, in the little letters that every workshop has punches for
    Words(&'static str, char),
}
/// Something a maker, or whoever had it since, puts on a weapon.
#[derive(Clone, Copy, Debug)]
pub struct Stamp {
    pub what: What,
    pub weight: f32,
    /// the least grade it is found on
    pub least: u8,
    /// which parts it may be on: a bit for each `Slot`, tried in the order frame, stock, magazine, barrel, anything
    pub on: u16,
}
impl Stamp {
    pub const fn drawn(rows: &'static [&'static str]) -> Stamp {
        Stamp { what: What::Drawn(rows), weight: 1.0, least: 0, on: FLANKS }
    }
    pub const fn number(n: u8, ink: char) -> Stamp {
        Stamp { what: What::Number(n, ink), weight: 1.0, least: 0, on: FLANKS }
    }
    pub const fn words(s: &'static str, ink: char) -> Stamp {
        Stamp { what: What::Words(s, ink), weight: 1.0, least: 0, on: FLANKS }
    }
    pub const fn weight(self, v: f32) -> Stamp {
        Stamp { weight: v, ..self }
    }
    pub const fn least(self, v: u8) -> Stamp {
        Stamp { least: v, ..self }
    }
    pub const fn on(self, v: u16) -> Stamp {
        Stamp { on: v, ..self }
    }
    fn rows(&self, d: &mut Dice) -> Vec<String> {
        match self.what {
            What::Drawn(r) => r.iter().map(|r| r.to_string()).collect(),
            What::Number(n, ink) => written(&(0..n).map(|i| char::from(b'0' + if i == 0 { d.int(1, 9) } else { d.int(0, 9) } as u8)).collect::<String>(), ink),
            What::Words(s, ink) => written(s, ink),
        }
    }
}
pub const FLANKS: u16 = slot(Slot::Frame) | slot(Slot::Stock) | slot(Slot::Mag) | slot(Slot::Barrel);

/// Letters and figures, five squares high and three wide, except those that nobody could read then.
const PUNCHES: &[(char, [&str; 5])] = &[
    ('0', ["###", "#.#", "#.#", "#.#", "###"]), ('1', [".#.", "##.", ".#.", ".#.", "###"]), ('2', ["###", "..#", "###", "#..", "###"]), ('3', ["###", "..#", ".##", "..#", "###"]),
    ('4', ["#.#", "#.#", "###", "..#", "..#"]), ('5', ["###", "#..", "###", "..#", "###"]), ('6', ["###", "#..", "###", "#.#", "###"]), ('7', ["###", "..#", ".#.", ".#.", ".#."]),
    ('8', ["###", "#.#", "###", "#.#", "###"]), ('9', ["###", "#.#", "###", "..#", "###"]), ('A', [".#.", "#.#", "###", "#.#", "#.#"]), ('B', ["##.", "#.#", "##.", "#.#", "##."]),
    ('C', [".##", "#..", "#..", "#..", ".##"]), ('D', ["##.", "#.#", "#.#", "#.#", "##."]), ('E', ["###", "#..", "##.", "#..", "###"]), ('F', ["###", "#..", "##.", "#..", "#.."]),
    ('G', [".##", "#..", "#.#", "#.#", ".##"]), ('H', ["#.#", "#.#", "###", "#.#", "#.#"]), ('I', ["###", ".#.", ".#.", ".#.", "###"]), ('J', ["..#", "..#", "..#", "#.#", ".#."]),
    ('K', ["#.#", "#.#", "##.", "#.#", "#.#"]), ('L', ["#..", "#..", "#..", "#..", "###"]), ('M', ["#...#", "##.##", "#.#.#", "#...#", "#...#"]), ('N', ["#..#", "##.#", "#.##", "#..#", "#..#"]),
    ('O', [".#.", "#.#", "#.#", "#.#", ".#."]), ('P', ["##.", "#.#", "##.", "#..", "#.."]), ('Q', [".#.", "#.#", "#.#", "##.", ".##"]), ('R', ["##.", "#.#", "##.", "#.#", "#.#"]),
    ('S', [".##", "#..", ".#.", "..#", "##."]), ('T', ["###", ".#.", ".#.", ".#.", ".#."]), ('U', ["#.#", "#.#", "#.#", "#.#", "###"]), ('V', ["#.#", "#.#", "#.#", ".#.", ".#."]),
    ('W', ["#...#", "#...#", "#.#.#", "##.##", "#...#"]), ('X', ["#.#", "#.#", ".#.", "#.#", "#.#"]), ('Y', ["#.#", "#.#", ".#.", ".#.", ".#."]), ('Z', ["###", "..#", ".#.", "#..", "###"]),
    ('-', ["...", "...", "###", "...", "..."]), ('.', ["...", "...", "...", "...", ".#."]), ('!', [".#.", ".#.", ".#.", "...", ".#."]), ('+', ["...", ".#.", "###", ".#.", "..."]), (' ', ["..."; 5]),
];
/// Something written, as rows of an ink letter, a square between one sign and the next.
pub fn written(s: &str, ink: char) -> Vec<String> {
    (0..5).map(|y| {
        s.chars().filter_map(|c| PUNCHES.iter().find(|p| p.0 == c.to_ascii_uppercase())).map(|p| p.1[y].replace('#', &ink.to_string())).collect::<Vec<_>>().join(".")
    }).collect()
}

/// Is anything standing before this place, so that nobody would see what is written there?
fn hidden(b: &Bench, p: Vec3, n: Vec3) -> bool {
    // (a thin band is in the way as well as a thick one)
    [0.12, 0.35].iter().any(|d| {
        let q = p + n * *d;
        b.lumps.iter().any(|l| (l.lo + 0.05).cmple(q).all() && (l.hi - 0.05).cmpge(q).all())
    })
}
/// Where one block stands on another, all that can be seen of the lower one's top is a rim as thin as a hair; and since a top
/// is what the light falls on, that is a bright dotted line round everything. So it is dark there, as it is wherever two things meet.
pub fn seat(b: &mut Bench) {
    let lies = lies(b);
    for (i, l) in lies.iter().enumerate() {
        let Some(l) = l.as_ref().filter(|l| !l.thin && l.n.y > 0.9 && b.tiles[i].way == Facing::Top) else { continue };
        let (w, h) = (b.tiles[i].w, b.tiles[i].h);
        let under: Vec<(i32, i32)> = (0..w * h).map(|q| (q % w, q / w)).filter(|(u, v)| hidden(b, l.at + l.along * (*u as f32 + 0.5) + l.down * (*v as f32 + 0.5), l.n)).collect();
        under.iter().for_each(|(u, v)| b.tiles[i].lift(*u, *v, -2));
    }
}
/// Where on a painting there are so many squares together that are still the material's own, as near to its middle as may be.
fn room(b: &Bench, i: usize, l: &Lie, w: i32, h: i32) -> Option<(i32, i32)> {
    let t = &b.tiles[i];
    if t.w < w + 2 || t.h < h + 2 {
        return None;
    }
    // (what is all of one skin will do as well; a row of roses will not)
    let kind = |u: i32, v: i32| match t.by[(v * t.w + u) as usize] {
        k if k != 1 && t.step(u, v).is_some() && !hidden(b, l.at + l.along * (u as f32 + 0.5) + l.down * (v as f32 + 0.5), l.n) => k,
        _ => u8::MAX,
    };
    let open: Vec<u8> = (0..t.w * t.h).map(|i| kind(i % t.w, i / t.w)).collect();
    let mut best: Option<(i32, (i32, i32))> = None;
    for v in 1..=t.h - h - 1 {
        for u in 1..=t.w - w - 1 {
            // (and a bare square all round it, or it is one more spot among others)
            let kind = open[(v * t.w + u) as usize];
            if kind != u8::MAX && (v - 1..v + h + 1).all(|y| (u - 1..u + w + 1).all(|x| open[(y * t.w + x) as usize] == kind)) {
                let off = (2 * u + w - t.w).abs() + 2 * (2 * v + h - t.h).abs();
                if best.is_none_or(|b| off < b.0) {
                    best = Some((off, (u, v)));
                }
            }
        }
    }
    best.map(|b| b.1)
}
/// Put a mark on it, on both flanks if there is room on both. Says whether there was any.
pub fn stamp(b: &mut Bench, s: &Stamp, d: &mut Dice) -> bool {
    let rows = s.rows(d);
    let (w, h) = (rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32, rows.len() as i32);
    let look: Look = b.look;
    let lies = lies(b);
    let mut any = false;
    for side in [1.0f32, -1.0] {
        let order = [Slot::Frame, Slot::Stock, Slot::Mag, Slot::Barrel, Slot::Under, Slot::Grip, Slot::Muzzle, Slot::Sight, Slot::Charm];
        let spot = order.iter().filter(|q| slot(**q) & s.on != 0).find_map(|q| {
            let mut v: Vec<(usize, &Lie)> = lies.iter().enumerate().filter_map(|(i, l)| Some((i, l.as_ref()?))).filter(|(i, l)| l.slot == *q && !l.thin && l.n.x * side > 0.9 && b.tiles[*i].way == Facing::Side && b.tiles[*i].mat.glow == 0.0).collect();
            v.sort_by_key(|(i, _)| -(b.tiles[*i].w * b.tiles[*i].h));
            v.into_iter().find_map(|(i, l)| room(b, i, l, w, h).map(|at| (i, at)))
        });
        let Some((i, (u, v))) = spot else { continue };
        any = true;
        let t = &mut b.tiles[i];
        for (y, r) in rows.iter().enumerate() {
            for (x, c) in r.chars().enumerate() {
                // (the squares of a painting run from the back to the front; an eye on the left flank runs the other way)
                let x = if side < 0.0 { w - 1 - x as i32 } else { x as i32 };
                match c {
                    '+' => t.lift(u + x, v + y as i32, 1),
                    '-' => t.lift(u + x, v + y as i32, -1),
                    _ => if let Some(q) = look.ink(c, &t.mat) {
                        t.put(u + x, v + y as i32, q);
                    }
                }
            }
        }
    }
    any
}

/// Is it a coat of paint, so that something else comes to light where it has gone? Nobody paints a thing in the colour of brass,
/// copper or iron, and nobody paints chrome.
fn painted(m: &Mat) -> bool {
    let q = lab(blend(m.ramp[2], m.ramp[3], 0.5));
    let (much, hue) = (q[1].hypot(q[2]), q[2].atan2(q[1]).to_degrees());
    m.sheen < 0.3 || m.sheen < 0.6 && (much > 0.04 && !(25.0..100.0).contains(&hue) || q[0] > 0.72)
}
/// Years of it: `much` 0 out of the grease .. 1 carried until nobody knew what colour it had been. The edges go first, in
/// short bright runs, and then a scratch here and there. Never the middle of a face, never a square by itself in it.
/// `through`: it is the same all the way through, as stone is, and shells.
pub fn chip(b: &mut Bench, much: f32, through: bool, d: &mut Dice) {
    let seed = d.next();
    if much < 0.12 {
        return;
    }
    let bare = b.look.bare;
    let lies = lies(b);
    for (n, (t, l)) in b.tiles.iter_mut().zip(&lies).enumerate() {
        if l.as_ref().is_none_or(|l| l.thin) || t.mat.glow > 0.0 || matches!(t.way, Facing::Under | Facing::Lower) || t.w * t.h < 6 {
            continue;
        }
        let seed = seed ^ (n as u64) << 32;
        // what comes to light: the metal under the paint, the pale of the wood, or the same thing polished
        let (soft, shows): (bool, [Rgba; 2]) = match t.mat.role {
            Role::Wrap => continue,
            Role::Wood => (true, [Mat { ramp: t.mat.ramp.map(|c| blend(c, 0xD2B48C, 0.30)), ..t.mat }.at(5), t.mat.at(5)]),
            // (what a part has brought along with it, a tennis ball or a brick, is that all the way through)
            _ if !through && t.mat.role != Role::Own && painted(&t.mat) => (false, [bare.at(4), bare.at(2)]),
            _ => (false, [t.mat.at(5), t.mat.at(4)]),
        };
        // (somebody's drawing is left alone, except on blades, which are nothing else)
        let blade = t.mat.role == Role::Blade;
        let open = |t: &crate::paint::Tile, u: i32, v: i32| t.step(u, v).is_some() && (blade || t.by[(v * t.w + u) as usize] != 1);
        let run = |a: i32, k: i32| at(a.div_euclid(2) + k * 77, k, seed);
        let share = much * if soft { 0.30 } else { 0.55 };
        let (w, h) = (t.w, t.h);
        for u in 0..w {
            let end = u < 2 || u >= w - 2;
            for (v, k) in [(0, 1), (h - 1, 2)] {
                let p = share * match (end, v == 0) { (true, true) => 1.7, (false, true) => 0.9, (true, false) => 0.8, _ => 0.25 };
                if run(u, k) < p && open(t, u, v) {
                    t.px[(v * w + u) as usize] = shows[(run(u, k) > p * 0.6) as usize];
                }
            }
        }
        if h > 2 {
            for v in 0..h {
                for (u, k) in [(0, 3), (w - 1, 4)] {
                    if run(v, k) < share * 0.7 && open(t, u, v) {
                        t.px[(v * w + u) as usize] = shows[1];
                    }
                }
            }
        }
        // a scratch: three squares on the slant, light, with the dark of it underneath
        if much > 0.55 && w > 7 && h > 4 && at(9, 9, seed) < much * 0.5 {
            let (u, v) = (2 + (at(9, 1, seed) * (w - 6) as f32) as i32, 1 + (at(9, 2, seed) * (h - 4) as f32) as i32);
            for i in 0..3 {
                if t.step(u + i, v + i / 2).is_some_and(|s| s as i8 != DRAWN) {
                    t.lift(u + i, v + i / 2, 2);
                    t.lift(u + i, v + i / 2 + 1, -1);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::BARE;
    use crate::{Class, Maker, Piece};

    /// `F` on both flanks: from the back to the front on the right, from the front to the back on the left.
    #[test]
    fn it_can_be_read_from_both_sides() {
        let mut b = Bench::new(BARE.sorted(), Dice::new(3));
        let m = b.look.metal;
        b.cube([0.0; 3], [4.0, 10.0, 20.0], m);
        assert!(stamp(&mut b, &Stamp::words("F", 'S'), &mut Dice::new(1)));
        let ink = b.look.blade.at(0);
        let row = |t: usize, v: i32| (0..20).filter(|u| b.tiles[t].get(*u, v) == ink).collect::<Vec<i32>>();
        let top = (0..10).find(|v| !row(0, *v).is_empty()).expect("written");
        // the back of the letter is one square, and stands at its back end
        assert_eq!((row(0, top).len(), row(0, top + 4).len()), (3, 1));
        assert_eq!(row(0, top + 4)[0], row(0, top)[0]);
        assert_eq!(row(1, top + 4)[0], row(1, top)[2]);
    }

    /// Years in a holster take the edges and leave the middle; and what has just come out of the grease has none.
    #[test]
    fn it_wears_from_the_edges() {
        let mut worn = 0;
        for (m, c) in [(Maker::Union, Class::Rifle), (Maker::Cinderlock, Class::Shotgun), (Maker::Hob, Class::Scatter), (Maker::Visitor, Class::Ray)] {
            for n in 0..6 {
                let p = Piece::forge(m, c, 2, &mut Dice::new(n));
                let of = |much: f32| { let mut b = p.build(); chip(&mut b, much, false, &mut Dice::new(9)); b };
                let (new, old) = (of(0.0), of(1.0));
                assert!(new.tiles.iter().zip(&p.build().tiles).all(|(a, b)| a.px == b.px));
                for (a, b) in new.tiles.iter().zip(&old.tiles) {
                    let mid = (0..a.w * a.h).filter(|i| { let (u, v) = (i % a.w, i / a.w); a.px[*i as usize] != b.px[*i as usize] && u > 0 && v > 0 && u < a.w - 1 && v < a.h - 1 }).count();
                    assert!(mid <= 6, "{mid} squares in the middle of a face of {} by {}", a.w, a.h);
                    worn += (a.px != b.px) as usize;
                }
            }
        }
        assert!(worn > 200, "only {worn} faces show it");
    }
}
