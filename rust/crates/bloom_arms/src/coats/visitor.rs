//! The Visitors: out of the crater. What it paints with.

use super::*;

mats! {
    ALIEN_RED "red shell" [0x471919, 0x601F1F, 0x792627, 0x913031, 0xA73D3F, 0xB45354], fall(0.6), grain(1.1), sheen(0.35);
    ALIEN_GOLD "strange gold" [0x6E5026, 0x8D6425, 0xAA7A29, 0xC7903D, 0xDCAB57, 0xECC983], fall(0.8), sheen(0.75);
    ALIEN_CYAN "blue band" [0x396F80, 0x3D8195, 0x4194A8, 0x4CA6BA, 0x66B7C7, 0x8CC7CE], fall(0.9), grain(0.5), glow(0.45);
    CAMO "shed skin" [0x133A3F, 0x1C4A4F, 0x395761, 0x566465, 0x6E7555, 0x7D8665], fall(0.3), weave(Weave::Camo), sheen(0.35);
    MAROON "wine shell" [0x371B28, 0x4B2437, 0x612D48, 0x783758, 0x8E4268, 0xA15179], fall(0.6), grain(1.0), sheen(0.35);
    STEM "grey stalk" [0x443D39, 0x554B47, 0x655A57, 0x766A66, 0x867A76, 0x968B86], grain(1.2);
    HUM_RED "humming shell" [0x230E0E, 0x311212, 0x431616, 0x5A1D1D, 0x712727, 0x893031], fall(0.7), grain(0.95), belly(0.7), sheen(0.35);
    HUM_GOLD "gold that hums" [0x56370F, 0x724A14, 0x8F5E1A, 0xAC7321, 0xCA892F, 0xE8A041], fall(0.7), sheen(0.75);
    HUM_GREEN "green window" [0x183211, 0x1D4314, 0x235517, 0x2A6719, 0x35791B, 0x4D8928], grain(1.0);
    HUM_BAND "band of light" [0x295059, 0x246271, 0x2D7384, 0x3C8498, 0x4696A9, 0x5FA7B5], fall(0.9), grain(0.4), belly(0.3), glow(0.45);
    MOON_SKIN "moon skin" [0x081C22, 0x052B2B, 0x153838, 0x304253, 0x435447, 0x5D6149], fall(0.55), grain(1.5), belly(2.2), clump(1.4), fleck((0x5A5A62, 0.16)), sheen(0.35);
    MOON_PALE "pale skin" [0x607065, 0x71767C, 0x808B6B, 0x939B84, 0xA2A48A, 0xB1B795], fall(0.6), grain(1.0), sheen(0.35);
    MOON_GLINT "skin with the light on it" [0x4F6781, 0x5B7992, 0x778C7D, 0x8E989F, 0x95B09D, 0xB7BE96], fall(0.6);
    MOON_JAR "moonlight in a jar" [0x165360, 0x056C6E, 0x207E84, 0x17989F, 0x49A2A7, 0x1ABFC9], fall(0.5), grain(0.7), glow(0.8), sheen(0.7);
    MOON_BUTT "deep teal" [0x0A171D, 0x0D262C, 0x0F3638, 0x17444D, 0x215460, 0x126774], fall(0.7), grain(1.0), sheen(0.35);
    GLASS_WINE "wine shell, nearly black" [0x27141B, 0x341925, 0x452332, 0x5C2B40, 0x792E4C, 0x89405F], fall(0.7), grain(1.0), sheen(0.35);
    GLASS_IRON "soot" [0x1A1A1B, 0x252427, 0x2E2C2C, 0x3B3737, 0x4B4443, 0x5A5450], fall(0.6), grain(1.1), belly(0.6), fleck((0x3A2C36, 0.14));
    GLASS_CLAMP "brown iron" [0x231F1D, 0x312D2A, 0x3F3935, 0x4D4541, 0x5F534C, 0x716359];
    GLASS_GREEN "patient glass" [0x1A3A34, 0x234E44, 0x3B625A, 0x3F7B6F, 0x579086, 0x73A69A], fall(0.9), clump(2.4), glow(0.04), sheen(0.7);
    GLASS_EYE "an eye of amber" [0x805214, 0x946A15, 0xA17235, 0x9D8632, 0xBA9B3C, 0xCEB451], grain(0.8), weave(Weave::Check), glow(0.35), sheen(0.7);
    SHELL_PEARL "pearl" [0x898793, 0xA29FAA, 0xBCB8BD, 0xD4CFCD, 0xE9E4DD, 0xFEFAF1], fall(0.45), grain(0.8), belly(0.7), fleck((0x9CD0CC, 0.24)), sheen(0.75);
    SHELL_ROSE "rose gold" [0x7B443E, 0x98574C, 0xB26F5D, 0xC88971, 0xDCA58D, 0xE7C4B1], fall(0.7), grain(0.7), sheen(0.75);
    SHELL_OIL "oil on black water" [0x13151A, 0x1A1E25, 0x222833, 0x2D3645, 0x384558, 0x465469], fall(0.5), grain(0.9), fleck((0x643C96, 0.24)), sheen(0.35);
    SHELL_RIND "rind" [0x75381F, 0x8E421C, 0xA74E18, 0xBB5E16, 0xC9741C, 0xCF8D3A], fall(0.6), grain(1.1), clump(1.8), sheen(0.35);
    SHELL_BEETLE "beetle green" [0x0E2117, 0x123021, 0x16412C, 0x185336, 0x19653D, 0x29764C], fall(0.7), grain(0.9), fleck((0x2C4CA8, 0.22)), sheen(0.35);
    SHELL_SUNNED "shell that has lain in the sun" [0x615A51, 0x726A5F, 0x837A6E, 0x938B7E, 0xA49D8D, 0xB5AE9F], fall(0.35), weave(Weave::Rot), fleck((0x7A8A7A, 0.12)), sheen(0.05);
    SHELL_BURNT "shell burnt in falling" [0x191311, 0x251C18, 0x322520, 0x433028, 0x553E30, 0x7D400F], fall(0.35), grain(1.2), weave(Weave::Rot), sheen(0.05);
    SHELL_NIGHT "a piece of the night" [0x12141F, 0x191B2B, 0x1F233A, 0x262D4B, 0x2F3B63, 0x464C5A], fall(0.3), grain(1.5), clump(1.0), edge(0.0), belly(0.4), sheen(0.35);
}

// ------------------------------------------------------------- finishes

pub fn red_shell(_: &mut Dice) -> Look {
    Look { metal: HUM_RED, dark: PITCH, trim: HUM_GOLD, wood: HUM_RED, wrap: PITCH, blade: STARGLASS, accent: HUM_BAND, glow: TANK, ..BARE }
}
pub fn shed_skin(_: &mut Dice) -> Look {
    Look { metal: MOON_SKIN, dark: PITCH.stained(0x06141A, 0.6), trim: STEM, wood: MOON_PALE, wrap: MOON_BUTT, blade: STARGLASS, accent: MOON_GLINT, glow: TANK, ..BARE }
}
pub fn wine_shell(_: &mut Dice) -> Look {
    Look { metal: GLASS_WINE, dark: GLASS_IRON, trim: GLASS_CLAMP, wood: GLASS_WINE, wrap: GLASS_WINE, blade: GLASS_GREEN, accent: GLASS_EYE, glow: TANK, ..BARE }
}
pub fn sunned_shell(d: &mut Dice) -> Look {
    let a = d.range(-10.0, 10.0);
    Look { metal: SHELL_SUNNED.turned(a), dark: STEM.toned(0.6, 0.8), trim: STEM, wood: SHELL_SUNNED.turned(a).toned(0.86, 1.1), wrap: STEM.toned(0.7, 0.9), blade: STARGLASS.toned(0.85, 0.45).glow(0.0), accent: HUM_BAND.toned(0.9, 0.4).glow(0.0), glow: TANK, ..BARE }
}
pub fn burnt_shell(d: &mut Dice) -> Look {
    let a = d.range(-6.0, 12.0);
    Look { metal: SHELL_BURNT.turned(a), dark: PITCH, trim: HUM_GOLD.toned(0.62, 0.6), wood: SHELL_BURNT.toned(1.2, 0.8), wrap: PITCH, blade: STARGLASS.toned(0.8, 0.8), accent: HUM_RED.toned(1.2, 1.0), glow: TANK, ..BARE }
}
pub fn orange_rind(d: &mut Dice) -> Look {
    let a = d.range(-9.0, 10.0);
    Look { metal: SHELL_RIND.turned(a), dark: PITCH.stained(0x0A2A30, 0.45), trim: MOON_PALE, wood: SHELL_RIND.turned(a - 5.0).toned(0.76, 1.0), wrap: MOON_BUTT, blade: STARGLASS, accent: HUM_BAND, glow: TANK, ..BARE }
}
pub fn black_and_cyan(d: &mut Dice) -> Look {
    let a = d.range(-14.0, 18.0);
    Look { metal: SHELL_OIL, dark: PITCH.toned(0.8, 1.0), trim: ALIEN_CYAN.turned(a).glow(0.2), wood: SHELL_OIL.toned(1.35, 1.2), wrap: SHELL_OIL.toned(0.8, 0.8), blade: STARGLASS.turned(a), accent: ALIEN_CYAN.turned(a), glow: TANK, ..BARE }
}
pub fn beetle(d: &mut Dice) -> Look {
    let a = d.range(-26.0, 22.0);
    Look { metal: SHELL_BEETLE.turned(a), dark: PITCH, trim: HUM_GOLD, wood: SHELL_BEETLE.turned(a + 14.0).toned(0.8, 1.0), wrap: PITCH.stained(0x123C28, 0.4), blade: STARGLASS.turned(a), accent: ALIEN_GOLD, glow: TANK, ..BARE }
}
pub fn pearl(d: &mut Dice) -> Look {
    let a = d.range(-18.0, 18.0);
    Look { metal: SHELL_PEARL.turned(a), dark: GLASS_WINE.toned(0.9, 0.7), trim: SHELL_ROSE.turned(a * 0.4), wood: SHELL_PEARL.turned(a + 26.0).toned(0.88, 1.7), wrap: GLASS_WINE, blade: STARGLASS.toned(1.25, 0.8), accent: SHELL_ROSE, glow: TANK, ..BARE }
}
pub fn strange_gold(d: &mut Dice) -> Look {
    let a = d.range(-6.0, 6.0);
    Look { metal: ALIEN_GOLD.turned(a), dark: HUM_RED.toned(0.8, 1.0), trim: SHELL_PEARL, wood: ALIEN_GOLD.turned(a).toned(0.62, 1.1), wrap: HUM_RED, blade: STARGLASS, accent: ALIEN_CYAN, glow: TANK, ..BARE }
}
pub fn a_piece_of_the_night(d: &mut Dice) -> Look {
    let a = d.range(-14.0, 14.0);
    Look { metal: SHELL_NIGHT.turned(a), dark: SHELL_NIGHT.toned(0.7, 1.0).grain(0.5), trim: SILVER, wood: SHELL_NIGHT.turned(a + 16.0).toned(1.1, 1.3), wrap: SHELL_NIGHT.grain(0.5), blade: MOON_GLINT.glow(0.15), accent: ALIEN_CYAN, glow: TANK, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
