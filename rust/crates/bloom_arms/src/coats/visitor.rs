//! The Visitors: out of the crater. What it paints with.
//!
//! Off `concept_pistol_alien_00`, `concept_railgun_alien_00` and `concept_sniper_alien_00`: a hard shell in one strong colour, a gold
//! that is not quite gold, black joints, and something in it that shines. It looks like a toy, and there is something wrong
//! with it. Nobody down here has more colours than they have, and hardly anybody would dare to put them side by side.

use super::*;
use crate::paint::Facing;

mats! {
    // ---- off the three pictures
    ALIEN_GOLD "strange gold" [0x7A471B, 0x91602E, 0xA77A42, 0xBE9658, 0xD4B26F, 0xE9CF87], fall(0.6), belly(1.1), grain(0.6), sheen(0.75);
    CAMO "shed skin" [0x133A3F, 0x1C4A4F, 0x395761, 0x566465, 0x6E7555, 0x7D8665], fall(0.3), weave(Weave::Camo), sheen(0.35);
    STEM "grey stalk" [0x443D39, 0x554B47, 0x655A57, 0x766A66, 0x867A76, 0x968B86], grain(0.8);
    HUM_RED "humming shell" [0x210F0E, 0x321312, 0x461818, 0x5F2020, 0x7A2A2A, 0x953937], fall(0.7), grain(0.6), belly(1.0), edge(0.6), sheen(0.45);
    HUM_GOLD "gold that hums" [0x56370F, 0x724A14, 0x8F5E1A, 0xAC7321, 0xCA892F, 0xE8A041], fall(0.7), grain(0.6), sheen(0.75);
    HUM_GREEN "green window" [0x183211, 0x1D4314, 0x235517, 0x2A6719, 0x35791B, 0x4D8928], grain(0.6);
    HUM_BAND "band of light" [0x295059, 0x246271, 0x2D7384, 0x3C8498, 0x4696A9, 0x5FA7B5], fall(0.9), grain(0.4), belly(0.3), glow(0.45);
    /// deep teal where it is dark, and where it is not, the green of something that lives under a stone
    MOON_SKIN "moon skin" [0x081C22, 0x052B2B, 0x153838, 0x304253, 0x435447, 0x5D6149], fall(0.55), grain(0.6), belly(1.6), sheen(0.35);
    MOON_PALE "pale skin" [0x607065, 0x71767C, 0x808B6B, 0x939B84, 0xA2A48A, 0xB1B795], fall(0.6), grain(0.7), sheen(0.35);
    MOON_GLINT "skin with the light on it" [0x4F6781, 0x5B7992, 0x778C7D, 0x8E989F, 0x95B09D, 0xB7BE96], fall(0.6), grain(0.6);
    MOON_JAR "moonlight in a jar" [0x134D5B, 0x116A6D, 0x0A8084, 0x1C939B, 0x47A0A5, 0x24C5D0], fall(0.5), grain(0.5), glow(0.8), sheen(0.7);
    MOON_BUTT "deep teal" [0x0A171D, 0x0D262C, 0x0F3638, 0x17444D, 0x215460, 0x126774], fall(0.7), grain(0.6), sheen(0.35);
    GLASS_WINE "wine shell" [0x27141B, 0x341925, 0x452332, 0x5C2B40, 0x792E4C, 0x89405F], fall(0.7), grain(0.6), edge(0.5), sheen(0.45);
    GLASS_IRON "soot" [0x1A1A1B, 0x252427, 0x2E2C2C, 0x3B3737, 0x4B4443, 0x5A5450], fall(0.6), grain(0.7), belly(0.6);
    GLASS_CLAMP "brown iron" [0x231F1D, 0x312D2A, 0x3F3935, 0x4D4541, 0x5F534C, 0x716359], grain(0.7);
    GLASS_GREEN "patient glass" [0x0F2A25, 0x173C34, 0x25524A, 0x366B61, 0x4B887C, 0x6BA89C], fall(0.9), clump(2.4), grain(0.5), glow(0.04), sheen(0.7);
    GLASS_EYE "an eye of amber" [0x805214, 0x946A15, 0xA17235, 0x9D8632, 0xBA9B3C, 0xCEB451], grain(0.8), weave(Weave::Check), glow(0.35), sheen(0.7);
    // ---- and what else there is shell of
    /// what everything of theirs is hung in: black, and a little cold
    SHELL_JOINT "joint black" [0x151619, 0x1D1F22, 0x26282C, 0x303136, 0x393B40, 0x43454B], fall(0.5), grain(0.5), edge(0.6), sheen(0.45);
    SHELL_TEAL "moon shell" [0x00282C, 0x003538, 0x064345, 0x0F5251, 0x19615D, 0x247169], fall(0.6), grain(0.4), edge(0.6), belly(1.2), sheen(0.45);
    /// and what it wore before that
    SHELL_OLD "the last skin" [0x636D58, 0x747D65, 0x858E73, 0x989F80, 0xABB08E, 0xBEC19D], fall(0.5), grain(0.5), edge(0.4), sheen(0.2);
    SHELL_SCARLET "scarlet shell" [0x7C1119, 0x922423, 0xA7342C, 0xBD4536, 0xD45640, 0xEA6649], fall(0.65), grain(0.4), edge(0.6), sheen(0.5);
    SHELL_WASP "wasp yellow" [0x9F5C0C, 0xB17007, 0xC28403, 0xD19A06, 0xDEB114, 0xE9CA27], fall(0.55), grain(0.35), edge(0.5), sheen(0.45);
    /// they are this blue so that nobody touches them twice
    SHELL_FROG "frog blue" [0x111B84, 0x123197, 0x1445AA, 0x1859BC, 0x1E6CCF, 0x2580E2], fall(0.6), grain(0.35), belly(1.3), edge(0.8), sheen(0.5);
    SHELL_JELLY "jellyfish" [0xAC507C, 0xBD6689, 0xCE7B97, 0xDE91A6, 0xEEA7B6, 0xFDBDC8], fall(0.6), grain(0.4), edge(0.5), sheen(0.5);
    SHELL_JELLY_LIGHT "the rim of a jellyfish" [0xD852A6, 0xE46AAC, 0xF081B3, 0xFA98BC, 0xFEB1C7, 0xFECBD5], fall(0.3), grain(0.3), glow(0.5);
    SHELL_CORAL "coral" [0xAC3037, 0xBD4842, 0xCD5E4E, 0xDD745C, 0xEC8A6C, 0xFCA07C], fall(0.6), grain(0.5), sheen(0.35);
    SHELL_SEA "shallow water" [0x02585C, 0x006B6C, 0x127D7B, 0x28908A, 0x3AA398, 0x4CB6A6], fall(0.6), grain(0.4), edge(0.6), sheen(0.5);
    /// the white of an orange, that nobody eats
    SHELL_PITH "pith" [0xA69273, 0xB5A485, 0xC5B699, 0xD5C9AC, 0xE6DBC0, 0xF7EED5], fall(0.45), grain(0.4), sheen(0.3);
    SHELL_CHALK "chalk shell" [0x99958D, 0xAAA7A0, 0xBCB9B2, 0xCECCC6, 0xE0DFD9, 0xF3F2ED], fall(0.55), grain(0.35), edge(0.6), sheen(0.45);
    SHELL_SEAM "a red seam" [0x7C1021, 0x931E27, 0xAB2B2D, 0xC33832, 0xDB4636, 0xF4543A], fall(0.5), grain(0.3), sheen(0.45);
    SHELL_LICHEN "lichen" [0x505D49, 0x606D55, 0x707D62, 0x828E6F, 0x949F7C, 0xA7B089], fall(0.4), grain(0.9), clump(2.2), sheen(0.05);
    SHELL_CRUST "lichen, the orange kind" [0x884627, 0x9B572D, 0xAE6933, 0xC07B3A, 0xD28E41, 0xE4A249], fall(0.35), grain(0.8), clump(2.0), sheen(0.05);
    SHELL_ULTRA "ultraviolet" [0x28006E, 0x3A0F83, 0x4E1E98, 0x642CAC, 0x7B39C0, 0x9446D3], fall(0.6), grain(0.4), edge(0.7), sheen(0.5);
    SHELL_ACID "light that is too green" [0x7CA20B, 0x91B213, 0xA6C300, 0xBDD32C, 0xD4E346, 0xEBF35C], fall(0.4), grain(0.3), glow(0.45);
    SHELL_LIME "lime shell" [0x48781F, 0x5E8A24, 0x749B29, 0x8CAD2E, 0xA5BF32, 0xBFD137], fall(0.6), grain(0.4), edge(0.5), sheen(0.5);
    SHELL_PLUM "plum shell" [0x320F30, 0x421940, 0x522451, 0x633062, 0x743C75, 0x854887], fall(0.6), grain(0.4), edge(0.7), sheen(0.5);
    /// how black it is four miles down
    SHELL_ABYSS "abyss" [0x0D1721, 0x141F2B, 0x1A2835, 0x21313F, 0x283A4A, 0x2F4355], fall(0.5), grain(0.4), edge(0.6), sheen(0.45);
    SHELL_LIGHTS "small lights" [0x16BBBC, 0x4EC9C6, 0x6FD6D0, 0x8DE3DB, 0xA8EFE7, 0xC2FCF4], fall(0.2), grain(0.2), glow(0.8);
    /// they carry these themselves, down there
    SHELL_LANTERN "a lamp on a stalk" [0x9DB23A, 0xB2C650, 0xC6D867, 0xD8E780, 0xE8F39B, 0xF6FBB9], fall(0.2), grain(0.2), glow(0.8);
    SHELL_HONEY "honeycomb" [0x83400A, 0x9A550E, 0xAF6B13, 0xC4831A, 0xD79C24, 0xE8B631], fall(0.55), grain(0.3), weave(Weave::Hex), sheen(0.5);
    SHELL_TOADSTOOL "toadstool red" [0x720115, 0x89111B, 0xA02021, 0xB82E25, 0xD03C29, 0xE94A2B], fall(0.65), grain(0.35), edge(0.6), sheen(0.5);
    SHELL_ROBIN "robin's egg" [0x418291, 0x5293A0, 0x64A5AE, 0x76B7BD, 0x88C9CC, 0x9BDCDB], fall(0.5), grain(0.35), sheen(0.3);
    SHELL_SLAG "crust" [0x1A1414, 0x241D1C, 0x2E2624, 0x382F2D, 0x423836, 0x4D423F], fall(0.35), grain(0.6), sheen(0.15);
    SHELL_ASH "ash" [0x5C5652, 0x6D6661, 0x7E7671, 0x8F8781, 0xA19891, 0xB3AAA2], fall(0.45), grain(0.6), clump(2.0), sheen(0.05);
    SHELL_EMBER "ember" [0xC43202, 0xD15304, 0xDE6F0C, 0xEE8700, 0xF9A11B, 0xFEBE4D], fall(0.5), grain(0.4), glow(0.6);
    SHELL_CHROME "ship's silver" [0x4E565F, 0x697179, 0x858D94, 0xA2A9AF, 0xC1C7CC, 0xE0E5E9], fall(0.75), grain(0.3), belly(1.4), edge(0.6), sheen(0.95);
    SHELL_MINT "mint" [0x599B87, 0x6EAC96, 0x83BDA6, 0x99CEB6, 0xAEE0C6, 0xC3F2D7], fall(0.5), grain(0.3), edge(0.5), sheen(0.5);
    SHELL_CANDY "boiled pink" [0xC84F80, 0xD6678D, 0xE47D9C, 0xF194AB, 0xFEAABB, 0xFEC6CF], fall(0.55), grain(0.3), edge(0.5), sheen(0.5);
    SHELL_MELON "melon rind" [0x02411E, 0x145127, 0x246031, 0x33713A, 0x438143, 0x53924D], fall(0.6), grain(0.4), edge(0.6), sheen(0.5);
    SHELL_MELON_PALE "the pale of the rind" [0x619347, 0x74A254, 0x87B061, 0x9BBF6F, 0xAECE7D, 0xC2DE8C], fall(0.5), grain(0.4), sheen(0.45);
    SHELL_MELON_FLESH "melon" [0xB21F43, 0xC33B50, 0xD4525D, 0xE4676C, 0xF57C7B, 0xFF958F], fall(0.4), grain(0.4), sheen(0.35);
    SHELL_MOTH "moth" [0x614636, 0x725643, 0x846750, 0x96785D, 0xA78A6A, 0xB99C78], fall(0.4), grain(0.8), clump(2.0), sheen(0.05);
    SHELL_SPAWN "frogspawn" [0x1D5246, 0x2E6551, 0x41795B, 0x578C64, 0x6FA06C, 0x89B373], fall(0.8), grain(0.4), edge(0.8), sheen(0.6);
    SHELL_CLEAR "clear jelly" [0x859B83, 0x97AD92, 0xAABFA2, 0xBDD1B2, 0xD0E3C2, 0xE3F5D3], fall(0.55), grain(0.35), edge(0.6), sheen(0.6);
    SHELL_MORPHO "butterfly blue" [0x14228A, 0x053E9B, 0x0058A6, 0x0070B5, 0x0287C5, 0x179FD4], fall(0.7), grain(0.4), edge(0.7), sheen(0.6);
    SHELL_MAGENTA "magenta" [0x6C0059, 0x850768, 0x9C1D76, 0xB32E83, 0xCB3E8F, 0xE44D9C], fall(0.6), grain(0.4), edge(0.6), sheen(0.5);
    SHELL_DUSK "dusk" [0x342A65, 0x453776, 0x564487, 0x695198, 0x7C5FA9, 0x906DBA], fall(0.5), grain(0.4), edge(0.5), sheen(0.45);
    SHELL_ROSY "a rosy sky" [0xA0395D, 0xB24C67, 0xC45F72, 0xD6727D, 0xE78589, 0xF89996], fall(0.5), grain(0.4), edge(0.5), sheen(0.45);
    SHELL_DAWN "sunrise" [0xC6701E, 0xD28532, 0xDE9A46, 0xE9AF5B, 0xF4C470, 0xFFD986], fall(0.5), grain(0.4), edge(0.5), sheen(0.45);
    SHELL_SUNNED "shell that has lain in the sun" [0x817568, 0x938676, 0xA59885, 0xB7AA94, 0xCABDA4, 0xDCD0B4], fall(0.35), grain(0.8), clump(2.0), sheen(0.05);
    /// what colour it was, on the side it lay on
    SHELL_FADED "faded red" [0x703B3D, 0x814949, 0x925755, 0xA46661, 0xB5756D, 0xC78479], fall(0.35), grain(0.7), sheen(0.05);
    SHELL_BURNT "shell burnt in falling" [0x171210, 0x211A17, 0x2B2320, 0x362D29, 0x423833, 0x50453E], fall(0.5), grain(0.5), edge(0.7), sheen(0.45);
    SHELL_BEETLE "beetle green" [0x003729, 0x004933, 0x045C3A, 0x1A6F41, 0x328147, 0x4A944B], fall(0.7), grain(0.45), belly(1.3), edge(0.7), sheen(0.6);
    SHELL_BEETLE_BLUE "beetle blue" [0x261D6C, 0x2D3180, 0x344495, 0x3B57A9, 0x416BBE, 0x4780D2], fall(0.7), grain(0.45), belly(1.3), edge(0.7), sheen(0.6);
    SHELL_RIND "orange rind" [0xA33806, 0xB64C0C, 0xC86014, 0xDA741C, 0xEC8927, 0xFD9E32], fall(0.6), grain(0.5), sheen(0.35);
    SHELL_BLOOD "blood orange" [0x721214, 0x87221C, 0x9C3223, 0xB1412B, 0xC75132, 0xDD6139], fall(0.6), grain(0.5), sheen(0.35);
    SHELL_OIL "oil on black water" [0x13161D, 0x1B1F28, 0x232934, 0x2B3341, 0x343E4E, 0x3C485B], fall(0.6), grain(0.4), edge(0.8), belly(1.3), sheen(0.5);
    SHELL_CYAN "a line of cyan" [0x076C92, 0x0882A5, 0x0B98B6, 0x33ADC4, 0x50C2D1, 0x6BD8DE], fall(0.7), grain(0.3), glow(0.3);
    SHELL_NIGHT "a piece of the night" [0x13122C, 0x1B1B39, 0x222548, 0x2A2E56, 0x323966, 0x3A4375], fall(0.4), grain(0.4), edge(0.5), sheen(0.45);
    SHELL_LATE "the violet end of it" [0x3A1F67, 0x4A2E78, 0x5B3D8A, 0x6C4C9B, 0x7F5BAD, 0x916ABF], fall(0.5), grain(0.4), edge(0.6), sheen(0.5);
    SHELL_PEARL "pearl" [0x969098, 0xABA1A6, 0xC0B4B5, 0xD3C7C4, 0xE5DCD5, 0xF6F1E7], fall(0.45), grain(0.5), belly(0.8), fleck((0xB9D6D2, 0.12)), sheen(0.75);
    SHELL_BLUSH "the pink of the pearl" [0xA76D7A, 0xB77F87, 0xC79295, 0xD7A5A4, 0xE7B8B4, 0xF7CCC4], fall(0.5), grain(0.4), sheen(0.5);
    SHELL_ROSE "rose gold" [0x81443D, 0x955B4F, 0xA97363, 0xBD8C78, 0xD1A58F, 0xE5BEA7], fall(0.7), grain(0.5), sheen(0.75);
    SHELL_QUEEN "black that is violet" [0x1D1423, 0x271D2E, 0x322639, 0x3D2F45, 0x493851, 0x55425D], fall(0.6), grain(0.4), edge(0.8), belly(1.3), sheen(0.5);
}

// ------------------------------------------------------------- drawings of their own

/// (Most of what they make is in small pieces: a drawing has to know what to do on a face that is two squares high.)
///
/// Rings within rings, square as everything of theirs is: as many side by side as a face has room for, each of them whole; round
/// what is too low for that, plain bands. `size` is how far apart they stand.
fn rings(k: &Skin, q: &Spot) -> Ink {
    if q.w < 5 || matches!(q.way, Facing::Under) {
        return skin::LEAVE;
    }
    if q.h < 4 {
        return skin::one(q.u == 1 || q.u == q.w - 2 || q.u == 3 && q.w > 9 || q.u == q.w - 4 && q.w > 9);
    }
    let side = (q.h.min(q.w).min(7) - 1) | 1;
    let step = side + k.size as i32;
    let n = ((q.w + k.size as i32) / step).max(1);
    let (x, y) = (q.u - (q.w - n * step + k.size as i32) / 2, q.v - (q.h - side) / 2);
    if x < 0 || y < 0 || y >= side || x >= n * step || x % step >= side {
        return skin::LEAVE;
    }
    // how far from the middle, whichever way is further
    let d = (x % step - side / 2).abs().max((y - side / 2).abs());
    if d == 0 { skin::TWO } else { skin::one((side / 2 - d) % 2 == 0) }
}
/// A row of eyes along the middle; small ones where there is no room for large ones.
fn eyes(k: &Skin, q: &Spot) -> Ink {
    if q.h > 3 { skin::frieze(k, q) } else { skin::frieze(&k.rows(&["121"]), q) }
}
/// Their writing; and on what is too low for it, the same in long and short.
fn says(k: &Skin, q: &Spot) -> Ink {
    if q.h > 4 {
        return skin::script(k, q);
    }
    let mid = q.h > 2 && q.v == (q.h - 1) / 2 && q.u > 0 && q.u < q.w - 1 && !matches!(q.way, Facing::End | Facing::Under);
    skin::one(mid && q.w > 3 && ["11.1.111.1..", "1.111.1.11..", "111.11.1.1.."][(q.luck(q.t, 3) * 3.0) as usize % 3].as_bytes()[q.s.rem_euclid(12) as usize] == b'1')
}
/// Every piece of it has something else at its ends: corners on what is large, a whole ring on what is not.
fn capped(k: &Skin, q: &Spot) -> Ink {
    if q.h > 3 && q.w > 5 { skin::corners(k, q) } else { skin::one(q.w > 5 && (q.u == 0 || q.u == q.w - 1)) }
}
/// The lower part of every piece, as most things have it that go on their bellies; `at` is how much of it.
fn belly(k: &Skin, q: &Spot) -> Ink {
    match q.way {
        Facing::Under | Facing::Lower => skin::ONE,
        Facing::Side | Facing::End if q.h > 1 => {
            let from = (q.h as f32 * (1.0 - k.at)).round() as i32;
            if q.v > from || q.v == from && q.h < 4 { skin::ONE } else if q.v == from { skin::TWO } else { skin::LEAVE }
        }
        _ => skin::LEAVE,
    }
}
/// One line along the middle that goes a square up here and a square down there, as if it knew why.
fn seam(k: &Skin, q: &Spot) -> Ink {
    if q.h < 3 || q.w < 4 || matches!(q.way, Facing::End | Facing::Under) {
        return skin::LEAVE;
    }
    let n = k.size.max(3.0) as i32;
    let step = |s: i32| if q.h < 4 { 0 } else { (q.luck(s.div_euclid(n), 5) * 3.0) as i32 - 1 };
    let (a, b, y) = (step(q.s), step(q.s - 1), q.v - (q.h - 1) / 2);
    skin::one(y == a || (a.min(b)..=a.max(b)).contains(&y))
}
/// What hangs down over the back: a line along the upper edge, and a tooth from it at every third square.
fn fringe(k: &Skin, q: &Spot) -> Ink {
    if q.h < 3 || !matches!(q.way, Facing::Side | Facing::Upper) {
        return skin::one(q.way == Facing::Top);
    }
    let n = k.size.max(2.0) as i32;
    skin::one(q.v == 0 || q.v == 1 && q.s.rem_euclid(n) != 0 || q.v == 2 && q.h > 4 && q.s.rem_euclid(n) == n / 2)
}
/// From one colour through the second to the first of the skin's own, a third of the way each: a sky.
fn sky(k: &Skin, q: &Spot) -> Ink {
    let x = q.along + if q.t & 1 == 0 { 0.03 } else { 0.0 };
    if x > k.at + k.size { skin::ONE } else if x > k.at { skin::TWO } else { skin::LEAVE }
}
/// The rim of whatever has one, and of the rest its ends.
fn rimmed(k: &Skin, q: &Spot) -> Ink {
    if q.h > 3 && q.w > 4 { skin::piping(k, q) } else { capped(k, q) }
}
/// Spots, each of them whole: two squares by two in rows on every face that has room, single ones on what is thin.
fn spots(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::Under) || q.w < 3 {
        return skin::LEAVE;
    }
    let n = if q.h < 4 { 1 } else { 2 };
    let step = n + k.gap as i32;
    let (cols, rows) = (((q.w - 2 + k.gap as i32) / step).max(1), ((q.h - 2 * (n - 1) + 1) / (n + 2)).max(1));
    let (x, y) = (q.u - (q.w - cols * step + k.gap as i32) / 2, q.v - (q.h - rows * (n + 2) + 2) / 2);
    // (every other row half a place on, as far as that goes)
    let row = y.div_euclid(n + 2);
    let x = x - (row & 1) * (step / 2);
    skin::one(x >= 0 && y >= 0 && row < rows && x.rem_euclid(step) < n && y.rem_euclid(n + 2) < n && x / step * step + n + (row & 1) * (step / 2) <= cols * step && q.luck(x.div_euclid(step) + q.w * 3, row + q.h * 5) < k.at)
}
/// One thin crack along every face, up and down in corners, and where it turns it is brightest. (`skin::cracks` is for things
/// that have larger faces.)
fn fissure(k: &Skin, q: &Spot) -> Ink {
    if matches!(q.way, Facing::Under) || q.w < 4 {
        return skin::LEAVE;
    }
    // (what is thin has no crack in it, or it would have come apart; and on what is square there is a window as a rule)
    if q.h < 3 || q.w < q.h + 2 || q.way == Facing::End {
        return skin::LEAVE;
    }
    let n = k.size.max(3.0) as i32;
    let turn = |i: i32| (q.luck(i, q.w * 5 + q.h) * (q.h - 1) as f32).round();
    let y = |u: i32| { let (i, t) = (u.div_euclid(n), u.rem_euclid(n) as f32 / n as f32); (turn(i) + (turn(i + 1) - turn(i)) * t).round() as i32 };
    let (a, b) = (y(q.u), y(q.u + 1));
    if q.v == a && q.u.rem_euclid(n) == 0 { skin::TWO } else { skin::one(q.v == a || (a.min(b) + 1..a.max(b)).contains(&q.v)) }
}
/// Sewn: a line along the middle with stitches across it; on what is low, only the stitches.
fn sewn(k: &Skin, q: &Spot) -> Ink {
    if q.h < 3 || q.w < 4 || matches!(q.way, Facing::End | Facing::Under) {
        return skin::LEAVE;
    }
    let (n, y) = (k.size.max(2.0) as i32, q.v - (q.h - 1) / 2);
    let stitch = (q.u - (q.w - 1) % n / 2).rem_euclid(n) == 0;
    skin::one(if q.h < 5 { stitch && (0..2).contains(&(y + (q.h & 1))) } else { y == 0 || stitch && y.abs() == 1 })
}
/// Bands across the whole of it, and half way down each of them takes one step to the side, as if it had thought better of it.
fn bars(k: &Skin, q: &Spot) -> Ink {
    let (n, at) = ((k.size + k.gap) as i32, q.s + (k.at * 16.0) as i32);
    let low = !matches!(q.way, Facing::Top | Facing::Upper) && (q.h < 4 || q.v >= q.h / 2);
    skin::one((at + low as i32).rem_euclid(n) < k.size as i32)
}
/// What grows on a north slope: a ring with something pale in it, and every one of them whole. One or two to a face; where there is
/// no room for that, nothing has taken hold.
fn grown(_: &Skin, q: &Spot) -> Ink {
    if q.h < 4 || q.w < 5 || matches!(q.way, Facing::Under | Facing::End) {
        return skin::LEAVE;
    }
    let one = (q.w / (q.w / 8).max(1)).max(5);
    let i = q.u / one;
    if (i + 1) * one > q.w || q.luck(i + q.w, q.h) > 0.75 {
        return skin::LEAVE;
    }
    let x = q.u % one - (q.luck(i, q.h * 3 + 1) * (one - 4) as f32) as i32 - 1;
    let y = q.v - (q.luck(i, q.h * 5 + 2) * (q.h - 3) as f32).round() as i32 - 1;
    match (x.abs(), y.abs()) { (0, 0) => skin::TWO, (a, b) if a.max(b) == 1 => skin::ONE, _ => skin::LEAVE }
}
/// Long stripes with ragged sides, from the back to the front: melons, and one or two animals.
fn rind(k: &Skin, q: &Spot) -> Ink {
    let n = k.size.max(3.0) as i32;
    let wide = n / 2 + (q.luck(q.s.div_euclid(2), q.t.div_euclid(n)) < 0.4) as i32;
    skin::one(q.t.rem_euclid(n) < wide)
}

const EYE: &[&str] = &[".111.", "11211", ".111."];
const STAR: &[&str] = &["1", "2"];
const FLECK: &[&str] = &["1", "1"];
const LIGHT: &[&str] = &["1"];
const PIP: &[&str] = &["1."];
/// Eight signs. Whoever lays them side by side for long enough begins to hum.
const SIGNS: &[&str] = &[
    ".1.", "1.1", "1..", ".11",
    "111", "..1", ".1.", ".1.",
    "1.1", "1.1", ".1.", "1..",
    ".11", "1..", "11.", "..1",
    "1..", "111", "..1", "1.1",
    ".1.", "111", ".1.", "1.1",
    "11.", ".1.", ".11", "..1",
    "1.1", ".1.", "1.1", "111",
];

const MOONS: &[&str] = &[
    "...DD....",
    "..DEED...",
    "..DEED...",
    ".D.DD.DD.",
    "DED..DEED",
    ".D...DEED",
    "......DD.",
];
const SPIRAL: &[&str] = &[
    ".eeeee.",
    "e.....e",
    "e.eee.e",
    "e.e.e.e",
    "e.e...e",
    "e..eee.",
    ".e.....",
];
const WATCHER: &[&str] = &[
    "...eee...",
    ".ee###ee.",
    "e##DED##e",
    ".ee###ee.",
    "...eee...",
];
const SEED: &[&str] = &[
    "...f.",
    "..fe.",
    ".fDde",
    ".eEDd",
    ".eDdd",
    "..dd.",
    ".c...",
];
/// Something that goes round something, and a way off it. The bright one is where one is to go.
const CHART: &[&str] = &[
    ".ddddd...",
    "d.....d..",
    "d..f..d.E",
    "d.....d.d",
    ".ddddd.d.",
    "......d..",
];
const PLANET: &[&str] = &[
    "...eee..f",
    "..eeeeff.",
    "..eeffd..",
    "..ffdd...",
    ".ffdddd..",
    "f..ddd...",
];
const SIGN_A: &[&str] = &["D.D", ".E.", "DDD", ".D.", "D.D"];
const SIGN_B: &[&str] = &["DDDDD", "D...D", "D.E.D", "D...D", "..D.."];
const SIGN_C: &[&str] = &["..D..", ".D.D.", "D.E.D", ".D.D.", "..D.."];
const TALLY: &[&str] = &["e.e.e.f", "e.e.eff", "e.e.f.e", "e.ff..e", "ff.e..e"];

pub const COAT: Coat = Coat {
    book: &[
        Page { name: "a row of eyes", weight: 1.1, least: 1, skin: |l, _| Skin::new(eyes, l.trim, l.dark).rows(EYE).gap(2.0).over(METAL | DARK | WOOD) },
        Page { name: "rings within rings", weight: 1.3, least: 1, skin: |l, d| Skin::new(rings, l.trim, l.accent).size(d.range(2.0, 4.0)).over(METAL | WOOD) },
        Page { name: "it says something", weight: 1.3, least: 2, skin: |l, _| Skin::new(says, l.glow, l.glow).rows(SIGNS).size(4.0).gap(1.0).over(METAL | DARK) },
        Page { name: "a seam that shines", weight: 1.4, least: 1, skin: |l, d| Skin::new(seam, l.glow, l.glow).size(d.range(4.0, 8.0)).over(METAL) },
        Page { name: "small lights", weight: 1.3, least: 0, skin: |l, d| Skin::new(skin::frieze, l.glow, l.glow).rows(LIGHT).gap(*d.pick(&[1.0, 2.0])).over(METAL | DARK | WOOD) },
        Page { name: "a fringe along the back", weight: 1.1, least: 0, skin: |l, d| Skin::new(fringe, l.dark, l.dark).size(*d.pick(&[3.0, 4.0])).over(METAL | WOOD) },
        Page { name: "a gold fringe", weight: 0.7, least: 2, skin: |l, _| Skin::new(fringe, l.trim, l.trim).size(4.0).over(METAL | WOOD) },
        Page { name: "capped", weight: 1.0, least: 1, skin: |l, d| Skin::new(capped, l.trim, l.accent).size(d.range(2.0, 4.0)).over(METAL | WOOD) },
        Page { name: "spotted", weight: 0.8, least: 0, skin: |l, _| Skin::new(spots, l.dark, l.dark).gap(2.0).at(0.85) },
        Page { name: "banded", weight: 1.0, least: 0, skin: |l, d| Skin::new(skin::regimental, l.dark, l.trim).size(4.0).gap(d.range(7.0, 11.0)).at(d.f()).over(METAL | WOOD) },
        Page { name: "a darker belly", weight: 1.0, least: 0, skin: |l, d| Skin::new(belly, l.dark, l.trim).at(d.range(0.34, 0.5)).over(METAL | WOOD) },
        Page { name: "dipped", weight: 0.9, least: 2, skin: |l, d| Skin::new(skin::fade, l.trim, l.trim).size(3.0).at(d.range(0.70, 0.84)).over(METAL | DARK) },
        Page { name: "it winds", weight: 0.7, least: 2, skin: |l, d| Skin::new(skin::serpent, l.trim, l.accent).size(1.0).gap(d.range(7.0, 11.0)).lean(d.chance(0.5) as i32 as f32).over(METAL | WOOD) },
    ],
    marks: &[
        Stamp::drawn(MOONS).least(2), Stamp::drawn(SPIRAL), Stamp::drawn(WATCHER).least(1), Stamp::drawn(SEED), Stamp::drawn(CHART).least(2), Stamp::drawn(PLANET).weight(0.8),
        Stamp::drawn(SIGN_A).weight(1.5), Stamp::drawn(SIGN_B).weight(1.5), Stamp::drawn(SIGN_C).weight(1.5), Stamp::drawn(TALLY).weight(0.8),
        // and what those wrote on it who found it
        Stamp::words("FOUND", 'e').weight(0.4), Stamp::words("NO", 'e').weight(0.4), Stamp::number(3, 'e').weight(0.5),
    ],
    laid: [10, 24, 48, 72, 92, 0],
    marked: [16, 40, 50, 60, 70, 0],
};

// ------------------------------------------------------------- finishes

/// What their blades are of: any of it, if one lets it get cold slowly enough to see through.
fn poured(m: Mat) -> Mat {
    m.weave(Weave::Glass).sheen(0.7)
}

/// Two reds, black joints, gold: the one in the picture, and most of the others that were in the crater with it.
pub fn red_shell(_: &mut Dice) -> Look {
    Look { metal: HUM_RED, dark: PITCH, trim: HUM_GOLD, wood: SHELL_SCARLET.toned(0.92, 1.0), wrap: PITCH, blade: poured(SHELL_SCARLET.toned(0.95, 0.9)), accent: HUM_BAND, glow: TANK, ..BARE }
}
/// Deep teal, new, and over the back of it what is left of the last one, hanging down in rags.
pub fn shed_skin(d: &mut Dice) -> Look {
    let old = Skin::new(skin::drips, SHELL_OLD, SHELL_OLD).size(d.range(3.0, 5.0)).over(METAL);
    Look { metal: SHELL_TEAL, dark: PITCH.stained(0x06141A, 0.4), trim: STEM.toned(1.1, 1.1), wood: SHELL_OLD, wrap: MOON_BUTT, blade: STARGLASS, accent: SHELL_CORAL.toned(0.9, 0.8), glow: TANK, skin: [old, Skin::none()], ..BARE }
}
pub fn wine_shell(_: &mut Dice) -> Look {
    Look { metal: GLASS_WINE.toned(1.05, 1.1), dark: GLASS_IRON, trim: SHELL_ROSE.toned(0.92, 1.05), wood: GLASS_WINE.toned(1.45, 1.15), wrap: SHELL_JOINT, blade: GLASS_GREEN, accent: GLASS_EYE, glow: TANK, ..BARE }
}
/// Bleached above; below, where it lay on its side, one sees what colour it had been.
pub fn sunned_shell(d: &mut Dice) -> Look {
    let was = SHELL_FADED.turned(*d.pick(&[0.0, 34.0, 150.0, 215.0]) + d.range(-8.0, 8.0));
    let side = Skin::new(belly, was, was.toned(1.25, 0.6)).at(d.range(0.34, 0.5)).over(METAL);
    Look { metal: SHELL_SUNNED, dark: STEM.toned(0.55, 0.8), trim: STEM.toned(0.9, 1.1), wood: was.toned(0.92, 1.0), wrap: STEM.toned(0.62, 0.9), blade: GLASS_GREEN.toned(1.1, 0.5).glow(0.0), accent: SHELL_PITH, glow: TANK, skin: [side, Skin::none()], ..BARE }
}
/// Black all over, and along every rim it is still orange.
pub fn burnt_shell(d: &mut Dice) -> Look {
    let a = d.range(-8.0, 10.0);
    let hot = SHELL_EMBER.turned(a);
    let rim = if d.chance(0.5) { Skin::new(rimmed, SHELL_RIND.turned(a).toned(0.9, 1.0), hot) } else { Skin::new(capped, hot, hot).size(3.0) };
    Look { metal: SHELL_BURNT, dark: STEM.toned(0.66, 0.5), trim: SHELL_RIND.turned(a).toned(0.86, 1.0), wood: SHELL_BLOOD.turned(a).toned(0.62, 0.85), wrap: SHELL_JOINT.weave(Weave::Ribs), blade: poured(SHELL_RIND.turned(a)).glow(0.12), accent: hot, glow: TANK, skin: [rim.over(METAL | WOOD), Skin::none()], ..BARE }
}
/// Orange without, white within, and the joints of deep teal.
pub fn orange_rind(d: &mut Dice) -> Look {
    let a = d.range(-9.0, 8.0);
    Look { metal: SHELL_RIND.turned(a), dark: MOON_BUTT, trim: SHELL_PITH, wood: SHELL_BLOOD.turned(a), wrap: MOON_BUTT.toned(1.1, 1.0), blade: poured(SHELL_SEA.toned(1.1, 1.0)), accent: SHELL_SEA.toned(1.1, 1.1), glow: TANK, ..BARE }
}
/// One thin line of light round a black thing. One sees it coming, and nothing else of it.
pub fn black_and_cyan(d: &mut Dice) -> Look {
    let a = SHELL_CYAN.turned(d.range(-14.0, 16.0));
    let thin = if d.chance(0.6) { Skin::new(skin::line, a, a).size(1.0).gap(0.0).at(d.range(0.25, 0.5)) } else { Skin::new(seam, a, a).size(6.0) };
    Look { metal: SHELL_OIL, dark: SHELL_OIL.toned(1.85, 0.8), trim: a.glow(0.15), wood: SHELL_CYAN.toned(0.62, 0.8).glow(0.0), wrap: SHELL_JOINT.weave(Weave::Ribs), blade: poured(SHELL_CYAN).glow(0.15), accent: SHELL_LIGHTS, glow: TANK, skin: [thin.over(METAL | WOOD), Skin::none()], ..BARE }
}
/// Green, and from the middle on it is blue; it depends on where one stands, and one had better stand elsewhere.
pub fn beetle(d: &mut Dice) -> Look {
    let a = d.range(-16.0, 14.0);
    let turns = Skin::new(skin::fade, SHELL_BEETLE_BLUE.turned(a), SHELL_BEETLE_BLUE).size(4.0).at(d.range(0.42, 0.62)).over(METAL);
    Look { metal: SHELL_BEETLE.turned(a), dark: SHELL_JOINT, trim: HUM_GOLD, wood: SHELL_BEETLE_BLUE.turned(a), wrap: SHELL_JOINT, blade: poured(SHELL_BEETLE_BLUE.turned(a).toned(1.1, 1.0)), accent: SHELL_MAGENTA, glow: TANK, skin: [turns, Skin::none()], ..BARE }
}
pub fn pearl(d: &mut Dice) -> Look {
    let a = d.range(-14.0, 14.0);
    Look { metal: SHELL_PEARL.turned(a), dark: GLASS_WINE.toned(0.95, 0.9), trim: SHELL_ROSE.turned(a * 0.4), wood: SHELL_BLUSH.turned(a), wrap: GLASS_WINE, blade: poured(SHELL_BLUSH.turned(a)), accent: SHELL_SEA, glow: TANK, ..BARE }
}
pub fn strange_gold(d: &mut Dice) -> Look {
    let a = d.range(-5.0, 5.0);
    Look { metal: ALIEN_GOLD.turned(a), dark: GLASS_WINE.toned(0.8, 1.2), trim: SHELL_PEARL, wood: SHELL_SEAM.toned(0.72, 0.9), wrap: GLASS_WINE, blade: poured(SHELL_PEARL), accent: SHELL_CYAN, glow: TANK, ..BARE }
}
/// There are stars in it. They are not ours.
pub fn a_piece_of_the_night(d: &mut Dice) -> Look {
    let a = d.range(-10.0, 12.0);
    let stars = Skin::new(skin::strewn, SHELL_CHALK, SHELL_LIGHTS).rows(STAR).size(1.0).gap(4.0).at(0.8).over(METAL | WOOD);
    Look { metal: SHELL_NIGHT.turned(a).toned(1.12, 1.1), dark: SHELL_JOINT.toned(0.85, 0.6), trim: SILVER, wood: SHELL_LATE.turned(a), wrap: SHELL_NIGHT.toned(0.9, 0.9), blade: MOON_GLINT.glow(0.15), accent: SHELL_CYAN, glow: TANK, skin: [stars, Skin::none()], ..BARE }
}
/// Yellow and black, as it is on everything that means it.
pub fn wasp(d: &mut Dice) -> Look {
    let bands = Skin::new(skin::stripes, SHELL_JOINT, SHELL_JOINT).size(2.0).gap(*d.pick(&[2.0, 3.0])).at(d.f()).over(METAL | WOOD);
    Look { metal: SHELL_WASP.turned(d.range(-8.0, 4.0)), dark: SHELL_JOINT, trim: SHELL_BURNT.toned(1.5, 1.4), wood: SHELL_WASP, wrap: SHELL_JOINT, blade: SHELL_HONEY.weave(Weave::Glass).sheen(0.7), accent: GLASS_EYE, glow: TANK, skin: [bands, Skin::none()], ..BARE }
}
/// Blue with black spots, and yellow toes.
pub fn do_not_lick_it(d: &mut Dice) -> Look {
    let spots = Skin::new(spots, SHELL_JOINT, SHELL_JOINT).gap(2.0).at(0.85).over(METAL | WOOD);
    let blue = SHELL_FROG.turned(*d.pick(&[0.0, 0.0, -22.0]) + d.range(-6.0, 6.0));
    Look { metal: blue, dark: SHELL_JOINT, trim: SHELL_WASP, wood: SHELL_FROG.toned(0.6, 0.8), wrap: SHELL_JOINT, blade: poured(SHELL_WASP), accent: SHELL_RIND, glow: TANK, skin: [spots, Skin::none()], ..BARE }
}
/// Rose that one can nearly see through, and the rim of it is lit.
pub fn jellyfish(d: &mut Dice) -> Look {
    let a = d.range(-20.0, 10.0);
    let rim = SHELL_JELLY_LIGHT.turned(a);
    let edge = Skin::new(skin::line, rim, rim).size(1.0).gap(0.0).at(1.0).over(METAL | WOOD);
    Look { metal: SHELL_JELLY.turned(a), dark: SHELL_PLUM.toned(0.9, 0.9), trim: SHELL_PEARL, wood: SHELL_JELLY.turned(a - 22.0).toned(0.84, 1.1), wrap: SHELL_PLUM, blade: SHELL_JELLY.toned(1.05, 0.9).weave(Weave::Glass).glow(0.1), accent: rim, glow: TANK, skin: [edge, Skin::none()], ..BARE }
}
pub fn coral(d: &mut Dice) -> Look {
    Look { metal: SHELL_CORAL.turned(d.range(-10.0, 8.0)), dark: SHELL_SEA.toned(0.55, 0.9), trim: SHELL_PITH, wood: SHELL_SEA, wrap: SHELL_SEA.toned(0.6, 0.9), blade: poured(SHELL_CORAL.toned(1.08, 0.9)), accent: SHELL_WASP, glow: TANK, ..BARE }
}
/// White, and closed with red.
pub fn sewn_shut(d: &mut Dice) -> Look {
    let red = SHELL_SEAM.turned(d.range(-8.0, 6.0));
    let shut = if d.chance(0.6) { Skin::new(sewn, red, red).size(3.0) } else { Skin::new(skin::frieze, red, red).rows(&["1.1", ".1.", "1.1"]).gap(1.0) };
    Look { metal: SHELL_CHALK, dark: SHELL_JOINT.toned(1.15, 1.0), trim: red, wood: red.toned(0.74, 0.9), wrap: SHELL_SEAM.toned(0.62, 0.8), blade: SHELL_CHROME, accent: SHELL_CHROME.toned(0.9, 1.0), glow: TANK, skin: [shut.over(METAL), Skin::none()], ..BARE }
}
/// Grey-green, orange here and there: it has lain on a north slope for a while.
pub fn lichen(d: &mut Dice) -> Look {
    let crust = Skin::new(grown, SHELL_CRUST.turned(d.range(-10.0, 14.0)), SHELL_PITH).over(METAL | WOOD);
    Look { metal: SHELL_LICHEN, dark: SHELL_SLAG.toned(1.2, 1.3), trim: SHELL_CRUST.toned(0.94, 0.95), wood: SHELL_LICHEN.toned(0.74, 1.0), wrap: SHELL_SLAG, blade: GLASS_GREEN, accent: SHELL_PITH, glow: TANK, skin: [crust, Skin::none()], ..BARE }
}
/// One is not supposed to be able to see it.
pub fn ultraviolet(d: &mut Dice) -> Look {
    let a = d.range(-10.0, 12.0);
    Look { metal: SHELL_ULTRA.turned(a), dark: SHELL_JOINT.toned(0.85, 1.0), trim: SHELL_ACID.glow(0.2), wood: SHELL_MAGENTA.turned(a), wrap: SHELL_JOINT, blade: SHELL_ULTRA.turned(a).toned(1.5, 0.7).weave(Weave::Glass).glow(0.15), accent: SHELL_JELLY_LIGHT, glow: TANK, ..BARE }
}
pub fn lime_and_plum(d: &mut Dice) -> Look {
    let a = d.range(-10.0, 10.0);
    let two = Skin::new(skin::halves, SHELL_PLUM.turned(a), SHELL_PITH).at(d.range(0.44, 0.62)).lean(1.0).over(METAL);
    let both = [two, Skin::none()];
    Look { metal: SHELL_LIME.turned(a), dark: SHELL_JOINT, trim: SHELL_PITH, wood: SHELL_PLUM.turned(a), wrap: SHELL_PLUM.toned(0.85, 0.9), blade: poured(SHELL_MAGENTA.turned(a)), accent: SHELL_MAGENTA, glow: TANK, skin: if d.chance(0.5) { both } else { [Skin::none(); 2] }, ..BARE }
}
/// Black, and small lights in rows, as one sees them four miles down before one stops seeing anything.
pub fn a_long_way_down(d: &mut Dice) -> Look {
    let lit = SHELL_LANTERN.turned(*d.pick(&[0.0, 0.0, -34.0]) + d.range(-8.0, 8.0));
    let rows = Skin::new(skin::frieze, lit, lit).rows(PIP).gap(1.0).over(METAL | WOOD | DARK);
    Look { metal: SHELL_ABYSS, dark: SHELL_JOINT.toned(1.7, 0.8), trim: SHELL_ROBIN.toned(0.86, 0.8), wood: SHELL_SEA.toned(0.66, 0.8), wrap: SHELL_ABYSS.toned(0.9, 1.0), blade: poured(SHELL_LANTERN.toned(0.85, 0.8)).glow(0.2), accent: lit, glow: TANK, skin: [rows, Skin::none()], ..BARE }
}
/// Nobody has been able to say whether it is black on white.
pub fn zebra_possibly(d: &mut Dice) -> Look {
    let (a, b) = if d.chance(0.5) { (SHELL_CHALK, SHELL_JOINT) } else { (SHELL_JOINT, SHELL_CHALK) };
    let on = Skin::new(bars, b, b).size(2.0).gap(*d.pick(&[2.0, 3.0])).at(d.f()).over(METAL);
    let grey = SHELL_CHROME.toned(0.56, 0.5);
    Look { metal: a, dark: if a.ramp == SHELL_JOINT.ramp { grey } else { SHELL_JOINT }, trim: SHELL_CHROME.toned(0.8, 1.0), wood: b, wrap: SHELL_JOINT, blade: SHELL_CHROME, accent: SHELL_SCARLET, glow: TANK, skin: [on, Skin::none()], ..BARE }
}
pub fn honeycomb(d: &mut Dice) -> Look {
    let a = d.range(-8.0, 5.0);
    Look { metal: SHELL_HONEY.turned(a), dark: SHELL_SLAG.toned(1.15, 1.8), trim: SHELL_PITH, wood: SHELL_HONEY.turned(a).toned(0.66, 1.0).weave(Weave::Plain), wrap: SHELL_SLAG.toned(1.05, 1.6), blade: SHELL_HONEY.toned(1.1, 1.0).weave(Weave::Glass).glow(0.12), accent: SHELL_EMBER, glow: TANK, ..BARE }
}
/// Red, with white spots. It is always the pretty ones.
pub fn not_for_eating(d: &mut Dice) -> Look {
    let spots = Skin::new(spots, SHELL_CHALK, SHELL_CHALK).gap(2.0).at(0.8).over(METAL);
    Look { metal: SHELL_TOADSTOOL.turned(d.range(-6.0, 12.0)), dark: SHELL_BURNT.toned(1.15, 1.2), trim: SHELL_PITH, wood: SHELL_PITH.toned(0.94, 0.9), wrap: SHELL_MOTH.toned(0.7, 1.0), blade: SHELL_CHALK, accent: SHELL_MOTH, glow: TANK, skin: [spots, Skin::none()], ..BARE }
}
/// The blue that an egg has if nobody has touched it, and brown specks on it.
pub fn robins_egg(d: &mut Dice) -> Look {
    let specks = Skin::new(skin::strewn, SHELL_MOTH.toned(0.72, 1.1), SHELL_MOTH).rows(FLECK).size(1.0).gap(4.0).at(0.7).over(METAL | WOOD);
    Look { metal: SHELL_ROBIN.turned(d.range(-10.0, 8.0)), dark: SHELL_MOTH.toned(0.5, 1.1), trim: SHELL_ROSE, wood: SHELL_ROBIN.toned(0.84, 1.1), wrap: SHELL_MOTH.toned(0.62, 1.1), blade: poured(SHELL_ROBIN.toned(1.12, 0.9)), accent: SHELL_WASP, glow: TANK, skin: [specks, Skin::none()], ..BARE }
}
/// Ash, and in the crack one sees that it has not gone out.
pub fn it_has_not_gone_out(d: &mut Dice) -> Look {
    let fire = SHELL_EMBER.turned(d.range(-8.0, 6.0));
    let cracks = Skin::new(fissure, fire, SHELL_DAWN.glow(0.6)).size(d.range(3.0, 5.0)).over(METAL);
    Look { metal: SHELL_ASH, dark: SHELL_SLAG, trim: SHELL_SCARLET.toned(0.66, 0.85), wood: SHELL_SLAG.toned(1.35, 1.0), wrap: SHELL_SLAG.toned(0.95, 1.0), blade: fire.glow(0.35), accent: fire, glow: TANK, skin: [cracks, Skin::none()], ..BARE }
}
/// Silver, without a joint that one could get a knife into; only a line, and the line is lit.
pub fn mother_ship(d: &mut Dice) -> Look {
    let light = *d.pick(&[SHELL_LIGHTS, SHELL_LIGHTS, SHELL_JELLY_LIGHT]);
    let line = Skin::new(seam, light, light).size(d.range(7.0, 11.0)).over(METAL);
    Look { metal: SHELL_CHROME, dark: SHELL_JOINT, trim: SHELL_OIL.toned(1.75, 1.0), wood: SHELL_CHROME.toned(0.72, 1.0), wrap: SHELL_JOINT.weave(Weave::Ribs), blade: SHELL_CHROME.weave(Weave::Glass), accent: light, glow: TANK, skin: [line, Skin::none()], ..BARE }
}
/// Pink and mint, on the slant. Do not take one from a stranger.
pub fn boiled_sweet(d: &mut Dice) -> Look {
    let (a, b) = if d.chance(0.5) { (SHELL_CANDY, SHELL_MINT) } else { (SHELL_MINT, SHELL_CANDY) };
    let twist = Skin::new(skin::stripes, b, b).size(3.0).gap(3.0).lean(1.0).at(d.f()).over(METAL | WOOD).only(skin::slot(Slot::Barrel) | skin::slot(Slot::Stock) | skin::slot(Slot::Muzzle));
    Look { metal: a, dark: SHELL_PLUM.toned(1.05, 0.9), trim: b, wood: if a.ramp == SHELL_CANDY.ramp { SHELL_CHALK } else { SHELL_PLUM.toned(1.35, 1.0) }, wrap: SHELL_PLUM, blade: b.toned(1.05, 1.0).weave(Weave::Glass), accent: SHELL_SCARLET.toned(1.1, 1.1), glow: TANK, skin: [twist, Skin::none()], ..BARE }
}
/// Striped green, and red wherever it has been cut.
pub fn watermelon(d: &mut Dice) -> Look {
    let stripes = Skin::new(rind, SHELL_MELON, SHELL_MELON).size(4.0).over(METAL);
    let seeds = Skin::new(skin::strewn, SHELL_JOINT, SHELL_JOINT).rows(FLECK).size(1.0).gap(3.0).at(0.7).over(WOOD);
    Look { metal: SHELL_MELON_PALE.turned(d.range(-8.0, 6.0)), dark: SHELL_JOINT, trim: SHELL_PITH, wood: SHELL_MELON_FLESH.turned(d.range(-8.0, 6.0)), wrap: SHELL_MELON.toned(0.8, 0.9), blade: SHELL_MELON_FLESH.weave(Weave::Glass).sheen(0.7), accent: SHELL_MELON_FLESH, glow: TANK, skin: [stripes, seeds], ..BARE }
}
/// Brown dust, and eyes on it that are nobody's.
pub fn moth(d: &mut Dice) -> Look {
    let eyes = Skin::new(eyes, SHELL_PITH, SHELL_JOINT).rows(EYE).gap(d.range(2.0, 5.0)).over(METAL | WOOD);
    Look { metal: SHELL_MOTH.turned(d.range(-10.0, 10.0)), dark: SHELL_SLAG.toned(1.1, 1.4), trim: SHELL_PITH.toned(0.92, 1.0), wood: SHELL_MOTH.toned(0.74, 1.1), wrap: SHELL_MOTH.toned(0.55, 1.0), blade: SHELL_CHALK, accent: SHELL_CRUST, glow: TANK, skin: [eyes, Skin::none()], ..BARE }
}
/// Clear jelly, and a black dot in every bit of it. The dots have been counted. There are fewer than there were.
pub fn frogspawn(d: &mut Dice) -> Look {
    let dots = Skin::new(spots, SHELL_JOINT, SHELL_JOINT).gap(2.0).at(1.0).over(METAL);
    let a = d.range(-14.0, 10.0);
    Look { metal: SHELL_CLEAR.turned(a), dark: SHELL_JOINT, trim: SHELL_LIME.toned(0.9, 0.9), wood: SHELL_SPAWN.turned(a), wrap: SHELL_SPAWN.toned(0.5, 0.8), blade: SHELL_CLEAR.turned(a).weave(Weave::Glass), accent: SHELL_WASP, glow: TANK, skin: [dots, Skin::none()], ..BARE }
}
/// Blue as only something can be that has no blue in it; black at every edge.
pub fn pinned_under_glass(d: &mut Dice) -> Look {
    let edge = Skin::new(rimmed, SHELL_JOINT, SHELL_CHALK).over(METAL | WOOD);
    Look { metal: SHELL_MORPHO.turned(d.range(-10.0, 14.0)), dark: SHELL_JOINT, trim: SHELL_CHROME.toned(0.9, 0.8), wood: SHELL_LATE, wrap: SHELL_JOINT, blade: SHELL_MORPHO.toned(1.3, 0.8).weave(Weave::Glass), accent: SHELL_RIND, glow: TANK, skin: [edge, Skin::none()], ..BARE }
}
/// Violet, rose, gold. It is not our sun, but it does what it can.
pub fn sunrise_somewhere_else(d: &mut Dice) -> Look {
    let a = d.range(-12.0, 8.0);
    let light = Skin::new(sky, SHELL_DAWN.turned(a), SHELL_ROSY.turned(a)).at(d.range(0.34, 0.42)).size(d.range(0.24, 0.30)).over(METAL);
    Look { metal: SHELL_DUSK.turned(a), dark: SHELL_NIGHT, trim: SHELL_PITH, wood: SHELL_ROSY.turned(a).toned(0.84, 1.0), wrap: SHELL_NIGHT.toned(1.1, 1.0), blade: SHELL_DAWN.weave(Weave::Glass).glow(0.12), accent: SHELL_DAWN, glow: TANK, skin: [light, Skin::none()], ..BARE }
}
/// One can describe what is on either side of it.
pub fn no_name_for_it(d: &mut Dice) -> Look {
    let (a, b) = *d.pick(&[(SHELL_MAGENTA, SHELL_SEA), (SHELL_ULTRA, SHELL_LIME), (SHELL_MORPHO, SHELL_CORAL)]);
    let into = Skin::new(skin::fade, b, b).size(5.0).at(d.range(0.44, 0.56)).over(METAL);
    Look { metal: a, dark: SHELL_JOINT, trim: ALIEN_GOLD, wood: b, wrap: SHELL_JOINT, blade: poured(b.toned(1.1, 0.95)), accent: SHELL_PEARL, glow: TANK, skin: [into, Skin::none()], ..BARE }
}
/// Black that is violet when it moves, gold scales along the back of it, and a pearl. There is only ever one of her.
pub fn for_the_queen(d: &mut Dice) -> Look {
    let gold = ALIEN_GOLD.turned(d.range(-6.0, 4.0));
    let crest = if d.chance(0.5) { Skin::new(fringe, gold, gold).size(4.0) } else { Skin::new(rings, gold, SHELL_PEARL).size(3.0) };
    Look { metal: SHELL_QUEEN, dark: SHELL_PLUM.toned(1.3, 0.9), trim: gold, wood: SHELL_LATE, wrap: SHELL_QUEEN.toned(0.85, 0.9), blade: poured(gold), accent: SHELL_PEARL, glow: TANK, skin: [crest.over(METAL | WOOD), Skin::none()], ..BARE }
}
