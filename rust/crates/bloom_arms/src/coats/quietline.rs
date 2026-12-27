//! Quietline: for the handbag and the glove box. What it paints with.

use super::*;

mats! {
    DUCK_EGG "duck-egg enamel" [0x6F8D8B, 0x7E9F9B, 0x90B0AA, 0xA5C1BA, 0xBCD2C9, 0xD4E2DB], grain(0.8), fall(0.4), sheen(0.22);
    /// off a handbag, or meant to be taken for one
    TAUPE "handbag leather" [0x48342B, 0x5B4135, 0x6D503F, 0x7F5F4B, 0x8E705B, 0x9C826E], grain(0.8), clump(2.0), fall(0.4), sheen(0.15);
}

// ------------------------------------------------------------- finishes

pub fn khaki(_: &mut Dice) -> Look {
    Look { metal: KHAKI, dark: RUBBER, trim: SLATE, wood: SLATE, wrap: SLATE, blade: EDGE, accent: GOLD, glow: LAMP, ..BARE }
}
pub fn drab(_: &mut Dice) -> Look {
    Look { metal: DRAB, dark: SOOTY, trim: ALLOY, wood: ALLOY, wrap: ALLOY, blade: ASHLAR, accent: GOLD, glow: LAMP, ..BARE }
}
pub fn faded_drab(d: &mut Dice) -> Look {
    let m = DRAB.turned(d.range(-14.0, 10.0)).toned(d.range(0.84, 1.02), 0.75).fleck((0x7C4326, 0.07));
    let a = ALLOY.toned(d.range(0.8, 0.95), 0.7);
    Look { metal: m, dark: SOOTY, trim: a, wood: a, wrap: a.toned(0.9, 0.8), blade: ASHLAR.toned(0.85, 1.0), accent: BRASS, glow: LAMP, ..BARE }
}
pub fn office_grey(d: &mut Dice) -> Look {
    let m = ASHLAR.turned(d.range(-30.0, 30.0)).toned(1.05, 0.9);
    Look { metal: m, dark: SOOTY, trim: STEEL, wood: EVENING.toned(1.25, 0.6), wrap: EVENING.toned(1.1, 0.5).weave(Weave::Check), blade: ASHLAR, accent: STEEL.toned(1.25, 1.0), glow: LAMP, ..BARE }
}
pub fn duck_egg(d: &mut Dice) -> Look {
    let m = DUCK_EGG.turned(d.range(-28.0, 28.0));
    Look { metal: m, dark: SOOTY, trim: SILVER, wood: ALLOY.toned(1.12, 0.6), wrap: ALLOY.toned(1.05, 0.7), blade: ASHLAR, accent: GOLD, glow: LAMP, ..BARE }
}
pub fn handbag(d: &mut Dice) -> Look {
    let m = TAUPE.turned(d.range(-16.0, 16.0)).toned(d.range(0.9, 1.15), d.range(0.9, 1.4));
    Look { metal: m, dark: EVENING, trim: GOLD, wood: DRAB.toned(1.12, 0.7), wrap: m.toned(0.8, 1.1), blade: ASHLAR, accent: GOLD, glow: LAMP, ..BARE }
}
pub fn evening_black(d: &mut Dice) -> Look {
    let m = EVENING.turned(d.range(-40.0, 40.0)).toned(1.0, 1.3);
    Look { metal: m, dark: SOOTY.toned(0.8, 0.8), trim: GOLD, wood: ASHLAR.toned(0.72, 0.8), wrap: m.toned(1.1, 1.0).weave(Weave::Check), blade: SILVER, accent: GOLD, glow: LAMP, ..BARE }
}
pub fn rose_gold(d: &mut Dice) -> Look {
    let m = ROSE.turned(d.range(-8.0, 8.0));
    Look { metal: m, dark: EVENING, trim: PEARL, wood: PEARL.toned(0.92, 1.0), wrap: TAUPE, blade: PEARL, accent: GOLD, glow: LAMP, ..BARE }
}
pub fn mother_of_pearl(d: &mut Dice) -> Look {
    let g = GOLD.turned(d.range(-6.0, 6.0));
    Look { metal: PEARL, dark: EVENING, trim: g, wood: g.toned(0.95, 0.9), wrap: PEARL.toned(0.96, 1.2), blade: SILVER, accent: ROSE, glow: LAMP, ..BARE }
}

// ------------------------------------------------------------- patterns and marks

pub const COAT: Coat = Coat { ..PLAINLY };
