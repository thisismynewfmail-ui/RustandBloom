//! What a weapon is made of: eight materials, one for each purpose, and the letters by which
//! drawings ask for them.

use crate::paint::{Mat, Rgba, Weave, HOLE, VOID};

/// A set of materials. Every part is drawn in terms of these, so that any part can be made by
/// anybody.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// receivers, barrels
    pub metal: Mat,
    /// what is darker than that: magazines, caps, triggers
    pub dark: Mat,
    /// bands, muzzles, sights
    pub trim: Mat,
    /// stocks, hafts, fore-ends
    pub wood: Mat,
    /// what the hand closes on
    pub wrap: Mat,
    /// edges and bayonets
    pub blade: Mat,
    /// whatever else catches the eye
    pub accent: Mat,
    /// what shines by itself
    pub glow: Mat,
}

impl Look {
    /// What a letter of a drawing stands for. `0`-`5` is the material of the face itself from dark
    /// to light, `a`-`f` trim, `g`-`l` dark, `m`-`r` wood, `s`-`x` accent, `A`-`F` glow, `G`-`L`
    /// metal, `M`-`R` wrap, `S`-`X` blade. `#` is the dark inside, `_` cuts a hole, anything else
    /// leaves the square as it was.
    pub fn ink(&self, c: char, own: &Mat) -> Option<Rgba> {
        let of = |m: &Mat, from: char| Some(m.at(c as i32 - from as i32));
        match c {
            '#' => Some(VOID),
            '_' => Some(HOLE),
            '0'..='5' => of(own, '0'),
            'a'..='f' => of(&self.trim, 'a'),
            'g'..='l' => of(&self.dark, 'g'),
            'm'..='r' => of(&self.wood, 'm'),
            's'..='x' => of(&self.accent, 's'),
            'A'..='F' => of(&self.glow, 'A'),
            'G'..='L' => of(&self.metal, 'G'),
            'M'..='R' => of(&self.wrap, 'M'),
            'S'..='X' => of(&self.blade, 'S'),
            _ => None,
        }
    }
}

macro_rules! mats {
    ($($(#[$doc:meta])* $id:ident $name:literal $ramp:expr $(, $f:ident($v:expr))*;)*) => {
        $($(#[$doc])* pub const $id: Mat = Mat::new($ramp)$(.$f($v))*;)*
        /// All of them by name, for sheets and tests.
        pub const MATS: &[(&str, Mat)] = &[$(($name, $id)),*];
    };
}

// (Colours are as in full light. They were taken from the reference pictures, where a flank stands
// in about four fifths of it.)
mats! {
    // ---- iron and steel
    /// warm black iron: receivers, magazines
    IRON "black iron" [0x1B1715, 0x27211E, 0x332B27, 0x41372F, 0x52463E, 0x685B51], fleck((0x3A3A38, 0.16));
    GUNMETAL "gunmetal" [0x1E1B19, 0x2C2825, 0x3A332F, 0x4B423C, 0x62564E, 0x8A7C71], fall(0.5), belly(1.3), fleck((0x3C3A36, 0.18));
    PITCH "blacked steel" [0x100F0E, 0x191715, 0x24211F, 0x302C29, 0x3E3935, 0x524C47], fall(0.5), fleck((0x2A2A26, 0.2));
    STEEL "grey steel" [0x26221F, 0x3F3936, 0x57504D, 0x6E6663, 0x867D78, 0xA49A92];
    SILVER "bright steel" [0x3A3D42, 0x5E636A, 0x828890, 0xA3A9B0, 0xC5CACF, 0xE8ECEF], fall(0.5);
    BRONZE "pale bronze" [0x4F382C, 0x6A5242, 0x846A5A, 0x9E8372, 0xB89686, 0xD6AC9A], grain(0.7), clump(2.0), belly(2.0), fall(0.5), fleck((0x8C8672, 0.22));
    EDGE "ground edge" [0x2C2827, 0x45403E, 0x5E5856, 0x7A7472, 0x98928F, 0xBDB6B0], fall(0.7), clump(2.4), belly(1.8);
    EDGE_DARK "dark edge" [0x2A1D1F, 0x3C3034, 0x4E474D, 0x625960, 0x7D7279, 0x9A8D95], fall(0.8), clump(2.4), belly(1.8);
    EDGE_RUST "pitted edge" [0x231F1D, 0x3A322E, 0x544A44, 0x6B615B, 0x827972, 0xA39B94], fall(0.3), weave(Weave::Rot);
    FOLDED "folded steel" [0x23262B, 0x434A52, 0x67707A, 0x8D97A1, 0xB4BDC6, 0xDCE3E8], fall(0.6), weave(Weave::Grain);
    // ---- the yellow metals
    /// gold where the light falls, copper lower down, and red at the foot
    BRASS "red brass" [0x6E3028, 0x8E4838, 0xA65E40, 0xB4764A, 0xC2905A, 0xEAAA6A], fall(0.95), grain(0.8), edge(0.2), belly(0.3), fleck((0xB08A50, 0.14));
    COPPER "copper" [0x5A2C1C, 0x7C4229, 0x9C5539, 0xB96B4B, 0xD3835F, 0xEE9C76], grain(1.1);
    COIL "copper wire" [0x6B3A20, 0x8C5230, 0xAB6A3F, 0xC98551, 0xE2A06C, 0xF5C08E], fall(0.6), weave(Weave::Ribs);
    GOLD "gold" [0x5A3A14, 0x86581C, 0xB27A2E, 0xD8983F, 0xE8AE70, 0xF3DC9A], fall(0.7), grain(1.0);
    // ---- wood, hide and cord
    WALNUT "walnut" [0x23110B, 0x341B10, 0x46281A, 0x583322, 0x6C422C, 0x885539], weave(Weave::Grain), fleck((0x4A3018, 0.2));
    REDWOOD "red wood" [0x1C0B08, 0x2A120D, 0x371A11, 0x452415, 0x55301C, 0x6E4128], grain(1.0), belly(1.5), fall(0.25), fleck((0x3A1614, 0.26));
    CHEQUER "chequered wood" [0x1C0B08, 0x2A120D, 0x371A11, 0x452415, 0x55301C, 0x6E4128], grain(0.6), weave(Weave::Check), fleck((0x3A1614, 0.2));
    ASH "pale wood" [0x5A4228, 0x7A5C38, 0x98774A, 0xB3915E, 0xCBAC78, 0xE4CB9C], weave(Weave::Grain);
    DRIFT "grey wood" [0x3A342C, 0x544C41, 0x6E6557, 0x887E6E, 0xA39988, 0xC2B9A8], weave(Weave::Grain);
    LEATHER "leather" [0x35190F, 0x48261A, 0x5C3222, 0x733F2D, 0x8E5038, 0xA9654A], clump(2.4), grain(1.0);
    CORD "cord" [0x4A3A28, 0x6A5538, 0x8A714C, 0xA98D62, 0xC4AA7E, 0xDFC9A2], weave(Weave::Wrap);
    TAPE "black tape" [0x141312, 0x1E1C1B, 0x2A2826, 0x383533, 0x494643, 0x5F5B57], weave(Weave::Wrap);
    LACQUER "red lacquer" [0x3A0B0E, 0x5C1216, 0x82191C, 0xA62624, 0xC83E32, 0xEE7458], fall(0.6), grain(0.5), weave(Weave::Glass);
    RAY "ray skin" [0x8A8474, 0xA8A290, 0xC4BEAC, 0xDAD5C5, 0xEAE6D9, 0xF8F5EC], grain(1.5);
    // ---- the workshops
    KHAKI "khaki paint" [0x4A3F28, 0x665634, 0x84703F, 0x9D8C58, 0xB9AB78, 0xD8CF9F], grain(1.5), fall(0.45);
    SLATE "blue-grey alloy" [0x46505A, 0x5E6C77, 0x788894, 0x93A2AE, 0xAFBCC6, 0xCCD6DC], grain(1.3);
    RUBBER "black rubber" [0x151416, 0x1F1E21, 0x2A292D, 0x37363B, 0x47464C, 0x5C5B62], fall(0.3), weave(Weave::Ribs);
    PLASTIC "black polymer" [0x151416, 0x1F1E21, 0x2A292D, 0x37363B, 0x47464C, 0x5C5B62], grain(0.8);
    WHITE "white enamel" [0x7C828A, 0x9CA2AA, 0xBCC2C8, 0xD6DADE, 0xE8EBED, 0xF8FAFA], grain(0.7), fall(0.5);
    VERDIGRIS "green bronze" [0x2C2F2F, 0x40504F, 0x56706F, 0x6D8F8E, 0x86AFAE, 0xA9D0CE], grain(1.3), clump(2.0), fall(0.5);
    // ---- what is dug out of heaps
    RUST "rust" [0x3A1A10, 0x5A2A18, 0x7C3F22, 0x9A5530, 0xB87040, 0xD69058], weave(Weave::Rot);
    PURPLE "tarnished copper" [0x2C1B2A, 0x43283B, 0x5C374C, 0x74485E, 0x8E5C72, 0xA97389], grain(1.5), fall(0.3);
    HOT "metal still hot" [0x7A1710, 0xA03316, 0xC4541C, 0xE8762A, 0xFF9A44, 0xFFC46E], grain(1.8), glow(0.35);
    LAVA "a crack with fire in it" [0x5A0E08, 0x8E1A0C, 0xC02A10, 0xE2501C, 0xF8822E, 0xFFC060], grain(1.6), glow(0.75);
    // ---- what fell with the star
    ALIEN_RED "red shell" [0x380F10, 0x551819, 0x742324, 0x963334, 0xB84849, 0xDE7070], fall(0.6), grain(1.1);
    ALIEN_GOLD "strange gold" [0x4E3510, 0x7A5418, 0xA67626, 0xCB9440, 0xE6B45E, 0xF8D48C], fall(0.8);
    ALIEN_CYAN "blue band" [0x1C4A58, 0x2B6A7C, 0x3B8CA0, 0x52AEC2, 0x76CCDC, 0xA8E8F0], fall(0.9), grain(0.5), glow(0.45);
    CAMO "shed skin" [0x04262A, 0x123E42, 0x33505A, 0x5C6B6C, 0x8A926E, 0xBCC79E], fall(0.3), weave(Weave::Camo);
    TANK "light in a jar" [0x00686A, 0x1D8C90, 0x2AB0B8, 0x4ED0D4, 0x7CE6E8, 0xB0F6F6], fall(0.5), grain(0.7), glow(0.8);
    MAROON "wine shell" [0x2E1420, 0x452032, 0x5F2C46, 0x7A385A, 0x96486F, 0xB8628C], fall(0.6), grain(1.0);
    STARGLASS "star glass" [0x123833, 0x1C524A, 0x2F7468, 0x479684, 0x66B6A0, 0x92D8C4], fall(0.9), clump(2.4), glow(0.10);
    AMBER_EYE "an amber eye" [0x7A4A12, 0xA8701C, 0xD09428, 0xE8B848, 0xF6D478, 0xFFEDB0], grain(0.8), weave(Weave::Check), glow(0.55);
    STEM "grey stalk" [0x3A3330, 0x4E4541, 0x635855, 0x786C68, 0x8F837E, 0xA89C96], grain(1.2);
    // ---- what the Husbandry grows
    BONE "bone" [0x6E6248, 0x8E8262, 0xAEA27E, 0xCABF9C, 0xE0D8BA, 0xF4EED8], grain(1.1), clump(2.0);
    FLESH "living flesh" [0x4A1418, 0x6E2226, 0x943438, 0xB44C4C, 0xCE6C66, 0xE89488], weave(Weave::Vein), glow(0.06);
    MARROW "marrow light" [0x5A0E10, 0x8A161A, 0xBA2428, 0xE04038, 0xF86C58, 0xFFA890], glow(0.7), grain(0.8);
    // ---- light
    WHITE_ARC "blue-white spark" [0x2A5AA8, 0x4A86D8, 0x78B4F4, 0xA8D6FF, 0xD2ECFF, 0xF6FCFF], fall(0.3), glow(0.9);
    NEON_PINK "pink tube" [0x7A1050, 0xB01C74, 0xE03098, 0xFF58B8, 0xFF8CD0, 0xFFC8EA], fall(0.2), grain(0.5), glow(0.95);
    NEON_GREEN "green tube" [0x0C6A2A, 0x149A3C, 0x28CC54, 0x5CF07C, 0x98FFAC, 0xD4FFDC], fall(0.2), grain(0.5), glow(0.95);
    VIOLET "violet cell" [0x3A2F5C, 0x564A80, 0x7263A0, 0x9384C0, 0xB4A8DC, 0xD8D0F4], grain(1.4), glow(0.35);
    GAS_FLAME "blue flame" [0x1A2A6A, 0x2848A8, 0x3C70DC, 0x64A0FF, 0x9CC8FF, 0xDCF0FF], glow(0.9);
    RED_EYE "red lamp" [0x4A0808, 0x7A0E0E, 0xA81818, 0xD02A24, 0xF05040, 0xFF9080], glow(0.7), grain(0.6);
    LAMP "warm lamp" [0x8A4A10, 0xBC701C, 0xE4982E, 0xFFC050, 0xFFDC88, 0xFFF4C8], glow(0.9), grain(0.5);
}
