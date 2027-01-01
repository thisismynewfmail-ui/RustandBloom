//! What stands for a settlement on the map.
//!
//! Three things have to be told apart at a glance and at the size of a fingernail, and each has a part of the
//! sign to itself. **What sort of place** it is, is the picture in the middle. **How large** it is, is the ring:
//! a few stones round a fire, a wall, a double wall, a wall with towers, more towers. **Whose** it is, is the
//! colour. Then what the player has to do with it: a place they have been to is lit from inside, one they
//! have only seen is an outline, and of one they have only been told about even the ring is a guess.
//!
//! They are drawn for exactly the pixels they are to fill, by the same stencils as every other pictogram.

use super::glyph;
use crate::color::{Canvas, Rgb};
use crate::life::bearings::{Ken, Sort};

/// The colour of each realm on glass: the nine peoples, and the Husbandry.
pub const REALM: [Rgb; 10] = [
    Rgb(150, 226, 96),   // Hearthvale: leaf
    Rgb(250, 200, 84),   // Crownlands: gilding
    Rgb(104, 184, 255),  // Meridian: a sky behind glass
    Rgb(255, 88, 176),   // Kurogane: a sign in the rain
    Rgb(186, 198, 214),  // Grauholt: iron
    Rgb(255, 190, 200),  // Yukimori: blossom
    Rgb(255, 138, 62),   // Deepworks: the forge
    Rgb(64, 232, 226),   // Saltmarch: shallow water
    Rgb(236, 220, 168),  // Ossuun: bone and sand
    Rgb(240, 58, 58),    // the Husbandry
];

/// How large the sign of a place is drawn beside that of a town.
pub const SPAN: [f32; 6] = [0.74, 0.78, 0.88, 1.0, 1.18, 1.36];

pub fn picture(s: Sort) -> &'static str {
    match s {
        Sort::Metropolis => "at_metropolis",
        Sort::City => "at_city",
        Sort::Town => "at_town",
        Sort::Village => "at_village",
        Sort::Hamlet => "at_hamlet",
        Sort::Fortress => "at_fortress",
        Sort::Monastery => "at_monastery",
        Sort::Mining => "at_mining",
        Sort::Fishing => "at_fishing",
        Sort::Farm => "at_farm",
        Sort::Industrial => "at_industrial",
        Sort::Camp => "at_camp",
        Sort::Ruins => "at_ruins",
        Sort::Works => "at_works",
        Sort::Nest => "at_nest",
    }
}

fn lay(out: &mut Canvas, c: &Canvas, tint: Rgb, a: f32) {
    let (x0, y0) = ((out.w - c.w) / 2, (out.h - c.h) / 2);
    for y in 0..c.h {
        for x in 0..c.w {
            let p = c.get(x, y);
            if p[3] > 0 {
                out.over(x0 + x, y0 + y, tint, p[3] as f32 / 255.0 * a);
            }
        }
    }
}

/// The sign of a place, `px` across. `gone`: nobody lives there any more.
pub fn seal(sort: Sort, size: u8, realm: u8, ken: Ken, gone: bool, px: i32) -> Canvas {
    let px = px.clamp(8, 256);
    let c = REALM[(realm as usize).min(9)];
    let mut out = Canvas::new(px, px);
    let ink = Rgb(2, 14, 14);
    if sort == Sort::Works {
        // no wall, and no colour but one
        lay(&mut out, &glyph::draw("ringback", px), ink, 0.92);
        lay(&mut out, &glyph::draw("at_works", px * 9 / 10), c, if ken == Ken::Been { 1.0 } else { 0.85 });
        return out;
    }
    if sort == Sort::Nest {
        // nor has this one a wall: it is a light, and a head in it. (It is on every map, and it is never faint.)
        let light = Rgb(190, 96, 250);
        lay(&mut out, &glyph::draw("ringback", px), Rgb(14, 4, 22), 0.95);
        lay(&mut out, &glyph::draw("ringback", px * 88 / 100), light, if ken == Ken::Been { 0.40 } else { 0.16 });
        lay(&mut out, &glyph::draw("ringgone", px), light, 1.0);
        lay(&mut out, &glyph::draw("at_nest", px * 74 / 100), if ken == Ken::Been { Rgb(255, 236, 255) } else { Rgb(236, 180, 255) }, 1.0);
        return out;
    }
    let ring = if gone { "ringgone" } else { ["ring0", "ring1", "ring2", "ring3", "ring4", "ring5"][(size as usize).min(5)] };
    lay(&mut out, &glyph::draw("ringback", px), ink, 0.92);
    let faint = match ken { Ken::Been => 1.0, Ken::Seen => 0.92, _ => 0.66 };
    if ken == Ken::Been {
        // a light in the window
        lay(&mut out, &glyph::draw("ringback", px * 86 / 100), c, if gone { 0.12 } else { 0.30 });
    }
    lay(&mut out, &glyph::draw(ring, px), if gone { c.mix(Rgb(120, 130, 128), 0.55) } else { c }, faint);
    // the picture has whatever room the ring leaves it
    let room = if gone { 60 } else { [58, 62, 58, 50, 48, 46][(size as usize).min(5)] };
    let white = c.mix(Rgb(255, 255, 255), if ken == Ken::Been { 0.72 } else { 0.18 });
    lay(&mut out, &glyph::draw(picture(sort), (px * room / 100).max(6)), if gone { white.mix(Rgb(120, 130, 128), 0.35) } else { white }, if ken == Ken::Told { 0.72 } else { 1.0 });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two signs can be told apart if a fair part of their pixels differ, at the size of a fingernail.
    fn apart(a: &Canvas, b: &Canvas) -> f32 {
        let lit = |p: [u8; 4]| p[3] as f32 / 255.0 * (p[0] as f32 * 0.3 + p[1] as f32 * 0.6 + p[2] as f32 * 0.1) / 255.0;
        let n = a.px.iter().filter(|p| p[3] > 0).count().max(1);
        a.px.iter().zip(&b.px).map(|(p, q)| (lit(*p) - lit(*q)).abs()).sum::<f32>() / n as f32
    }

    #[test]
    fn no_two_alike() {
        for (i, a) in Sort::ALL.iter().enumerate() {
            assert!(glyph::known(picture(*a)), "nobody has drawn {a:?}");
            for b in &Sort::ALL[..i] {
                let d = apart(&seal(*a, 2, 0, Ken::Been, false, 28), &seal(*b, 2, 0, Ken::Been, false, 28));
                assert!(d > 0.04, "{a:?} and {b:?} look alike ({d})");
            }
        }
        for a in 0..6u8 {
            for b in 0..a {
                let d = apart(&seal(Sort::Village, a, 0, Ken::Seen, false, 30), &seal(Sort::Village, b, 0, Ken::Seen, false, 30));
                assert!(d > 0.03, "sizes {a} and {b} look alike ({d})");
            }
        }
        // and nobody's colour is anybody else's
        for (i, a) in REALM.iter().enumerate() {
            for b in &REALM[..i] {
                let d = (a.0 as f32 - b.0 as f32).abs() + (a.1 as f32 - b.1 as f32).abs() + (a.2 as f32 - b.2 as f32).abs();
                assert!(d > 60.0, "{a:?} and {b:?}");
            }
        }
        let (been, told) = (seal(Sort::Town, 3, 2, Ken::Been, false, 32), seal(Sort::Town, 3, 2, Ken::Told, false, 32));
        assert!(apart(&been, &told) > 0.06, "one cannot see where one has been");
        assert!(apart(&seal(Sort::Town, 3, 2, Ken::Seen, true, 32), &seal(Sort::Town, 3, 2, Ken::Seen, false, 32)) > 0.05, "one cannot see what is gone");
    }
}
