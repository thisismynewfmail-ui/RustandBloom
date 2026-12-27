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
    /// red brass as the deep people pour it: ochre on top, rust in the middle, ox-blood at the foot
    WORKS_BRASS "works brass" [0x763629, 0x8D473A, 0xA05C3D, 0xB0744E, 0xC08D56, 0xF0B06C], fall(0.95), grain(0.75), edge(0.3), belly(0.3), fleck((0xC39C5F, 0.10));
    /// black iron, warm, with a breath of grey where hands have been
    WORKS_IRON "works iron" [0x201C1A, 0x2C2622, 0x3A302B, 0x48403A, 0x5C514B, 0x80766F], fall(0.55), grain(0.95), belly(1.1), fleck((0x443E38, 0.14));
    /// pit props that have drunk oil for forty years: nearly black, and red where they are worn
    PIT_OAK "pit oak" [0x1D0D08, 0x261410, 0x331713, 0x3D2116, 0x4A2D1E, 0x583626], grain(1.05), clump(1.4), belly(1.2), fall(0.4), fleck((0x35160E, 0.22));
    /// the same, cut in squares for the hand
    PIT_CHEQUER "pit oak, chequered" [0x1D0D08, 0x261410, 0x331713, 0x3D2116, 0x4A2D1E, 0x583626], grain(0.9), clump(1.0), belly(1.0), fall(0.3), fleck((0x35160E, 0.25)), weave(Weave::Check);
    /// stove blacking on cast iron: a little blue, and grey where it has been rubbed
    BLACK_LEAD "black lead" [0x18191C, 0x24262A, 0x33363D, 0x454952, 0x5C616B, 0x8D939E], fall(0.65), grain(0.65), belly(1.5), edge(0.6), fleck((0x4C515E, 0.12));
    /// enamel, as on a winding engine
    ENGINE_GREEN "engine green" [0x101E18, 0x182D22, 0x223E2E, 0x2D503C, 0x3F674E, 0x769A7C], fall(0.6), grain(0.5), belly(1.4), edge(0.7), fleck((0x3E3A2C, 0.05));
    /// enamel again, as on the trucks that go behind it
    OX_BLOOD "ox-blood" [0x24090A, 0x380F10, 0x4F1616, 0x67201D, 0x823028, 0xB3604F], fall(0.6), grain(0.5), belly(1.4), edge(0.7), fleck((0x3A2A22, 0.06));
    /// brass that an apprentice has stood over with sand and vinegar
    SCOURED_BRASS "scoured brass" [0x84502A, 0xA46C38, 0xC08848, 0xD8A25C, 0xECC07C, 0xFFE2AC], fall(0.85), grain(0.65), edge(0.6), belly(0.8), fleck((0xE0B070, 0.08));
    /// iron dipped in hot zinc, in flowers of frost
    ZINC_BATH "zinc bath" [0x43474A, 0x5A6063, 0x72797C, 0x8A9294, 0xA2AAAB, 0xC6CDCD], fall(0.35), grain(1.3), clump(2.2), fleck((0x9AA6AA, 0.2));
    /// iron that has stood a year in a flooded gallery
    DROWNED_IRON "drowned iron" [0x1E1613, 0x33231B, 0x4C3022, 0x68402A, 0x855736, 0xA87B52], fall(0.4), grain(1.1), weave(Weave::Rot), fleck((0x4E6A5C, 0.10));
    /// black iron with leaves of gold let into it
    GOLD_LET_IN "gold let into black" [0x15110F, 0x211B18, 0x2F2723, 0x40352D, 0xA87A3A, 0xE4B862], fall(0.3), grain(0.5), weave(Weave::Vein);
    // ---- the service
    /// six greys and browns off the two pictures of police guns
    SERVICE_IRON "service iron" [0x211D1C, 0x2E2925, 0x3B312C, 0x413C39, 0x574D47, 0x6A5E55], fall(0.4), clump(1.8), belly(1.0), fleck((0x3C3A38, 0.2));
    SERVICE_PALE "worn bright" [0x2E2925, 0x3B312C, 0x473A32, 0x574D47, 0x6A5E55, 0x7D7065], fall(0.5), clump(2.0), belly(1.4), fleck((0x4A4846, 0.2));
    SERVICE_BLACK "stove black" [0x0D0D0B, 0x161313, 0x1D1A19, 0x282423, 0x332E2C, 0x433D3A], fall(0.45), clump(1.8), fleck((0x232326, 0.2));
    SERVICE_WOOD "service walnut" [0x231611, 0x2F1714, 0x321C14, 0x382016, 0x3E241C, 0x462C1F], fall(0.45), grain(1.5), clump(1.8), belly(1.2);
    SERVICE_EDGE "bayonet steel" [0x312D2A, 0x453F3B, 0x534F4D, 0x726D6B, 0x7C7977, 0x93908E], fall(0.6), clump(2.6), belly(1.6), fleck((0x4A3F3A, 0.12));
    SERVICE_BRASS "cartridge brass" [0x46341E, 0x68502E, 0x8A6C3E, 0xAA8850, 0xC8A66C, 0xE6CC98], fall(0.7), grain(0.8);
    /// zinc phosphate: grey with a breath of green in it, and as dull as Tuesday
    SERVICE_GREY "grey phosphate" [0x1C1E1B, 0x292B27, 0x373A35, 0x474B45, 0x5C6059, 0x777B73], fall(0.45), clump(2.0), belly(0.9), fleck((0x3E3A34, 0.16));
    SERVICE_OLIVE "olive paint" [0x21231A, 0x2D3124, 0x3B402F, 0x4B513C, 0x60674D, 0x7E8568], fall(0.45), clump(2.0), grain(1.1), fleck((0x453E34, 0.12));
    SERVICE_BLUE "riot blue" [0x12171E, 0x1B232C, 0x27313D, 0x354150, 0x485869, 0x677B8E], fall(0.55), clump(2.0), grain(0.9), fleck((0x3C4044, 0.12));
    SERVICE_WHITE "chipped whitewash" [0x4E4B47, 0x73716C, 0x94928C, 0xAFADA7, 0xC5C4BE, 0xDCDBD6], fall(0.5), clump(1.6), grain(1.2), fleck((0x4A423C, 0.17));
    SERVICE_SAND "sand paint" [0x453A2C, 0x5C4E3B, 0x74634B, 0x8D7A5E, 0xA79474, 0xC4B292], fall(0.45), clump(2.0), grain(1.1), fleck((0x5A4C40, 0.12));
    LOCKER_RUST "rust from a locker" [0x1E1713, 0x2C211B, 0x3C2D25, 0x4D3B30, 0x5F4A3D, 0x776051], grain(1.4), weave(Weave::Rot), fleck((0x613826, 0.2));
    PARADE_NICKEL "parade nickel" [0x33333A, 0x57585F, 0x7F8188, 0xA8AAB0, 0xCED0D4, 0xF4F5F6], fall(0.8), grain(0.8), clump(2.6), belly(1.4);
    // ---- for funerals
    /// steel blacked in oil: blue where the light falls, and never quite black
    MOURNING "mourning steel" [0x121214, 0x1B1B1F, 0x26262B, 0x34343A, 0x47474F, 0x606069], fall(0.5), clump(2.0), edge(0.9), belly(1.2), fleck((0x2A2630, 0.2));
    PALL "pall black" [0x0C0C0E, 0x131316, 0x1B1B1F, 0x26262A, 0x34343A, 0x48484F], fall(0.4), edge(0.7), fleck((0x201C24, 0.2));
    TARNISHED "church silver" [0x4A4C50, 0x6C6F74, 0x8C8F94, 0xAAADB1, 0xC8CBCE, 0xE6E8EA], fall(0.5), clump(1.6), grain(1.1), fleck((0x8E8878, 0.18));
    BOG_OAK "bog oak" [0x120D0B, 0x1C1411, 0x281D18, 0x352620, 0x443229, 0x594236], grain(1.2), weave(Weave::Grain), fleck((0x2C2030, 0.12));
    GARNET "garnet glass" [0x2A060A, 0x4A0A10, 0x701018, 0x9A1A22, 0xC4343A, 0xF07A78], fall(0.7), grain(0.6), glow(0.12);
    COFFIN_LEAD "coffin lead" [0x26282B, 0x36393D, 0x484B50, 0x5B5F64, 0x707479, 0x8B8F94], fall(0.4), clump(2.2), grain(1.2), fleck((0x565048, 0.16));
    COFFIN_OAK "coffin oak" [0x26170D, 0x382315, 0x4B301D, 0x603F27, 0x785234, 0x966A47], grain(1.2), weave(Weave::Grain), fleck((0x3A2A1C, 0.16));
    COFFIN_BRASS "coffin brass" [0x33291A, 0x4D3F26, 0x695736, 0x877148, 0xA68E60, 0xC9B384], fall(0.6), grain(1.0), fleck((0x4C5A48, 0.2));
    /// blue, violet and green, one after the other, as it turns
    RAVEN_BLACK "raven black" [0x0B0C11, 0x11141C, 0x191E29, 0x242B39, 0x353F52, 0x55647C], fall(0.6), clump(2.0), edge(0.9), belly(1.2), fleck((0x2A2239, 0.26));
    JET_BLACK "jet" [0x08080A, 0x0E0E11, 0x15151A, 0x202026, 0x32323A, 0x6C6C78], fall(0.35), grain(0.5), edge(0.8), weave(Weave::Glass);
    OXBLOOD "oxblood lacquer" [0x120709, 0x1E0A0E, 0x2D0F15, 0x40161D, 0x572229, 0x7E3A40], fall(0.6), grain(0.5), edge(0.7), weave(Weave::Glass);
    ALTAR_VELVET "altar velvet" [0x1A0E20, 0x291631, 0x3A2145, 0x4D2F59, 0x644272, 0x836093], grain(1.2), clump(1.4);
    WINDOW_GLASS "blue window glass" [0x10294A, 0x1A3F72, 0x295A9C, 0x437EC4, 0x74A8E2, 0xB4D4F8], fall(0.7), grain(0.8), glow(0.14);
    // ---- gilt: Verrier, Hob, Wrackham
    /// what Verrier does to steel: black, and here and there a little brown
    BLACKING "court black" [0x151413, 0x1D1B19, 0x252220, 0x383430, 0x453F3C, 0x554E4A], fall(0.5), belly(1.2), fleck((0x3A2A26, 0.18));
    OILED "oiled walnut" [0x23120B, 0x2F1A10, 0x3C251A, 0x472C1D, 0x563524, 0x6E4732], weave(Weave::Grain), fleck((0x4A2A14, 0.15));
    GILDING "court gilding" [0x5D3F1A, 0x734F22, 0x8C6129, 0xB97E36, 0xE3A268, 0xE0C682], fall(0.8), grain(1.0);
    /// heated in charcoal until it goes the colour of the sky an hour after sunset
    BLUED "blued steel" [0x10131B, 0x1A212E, 0x263146, 0x344560, 0x486080, 0x6C88AC], fall(0.6), belly(1.4), fleck((0x3A2F4A, 0.16));
    PLUM "plum brown" [0x1B1114, 0x2A1B20, 0x3C292E, 0x503A3D, 0x68504F, 0x8A6F68], fall(0.5), belly(1.2), fleck((0x4A3220, 0.2));
    OLD_SILVER "old silver" [0x45443F, 0x64635D, 0x84837B, 0xA3A197, 0xC2C0B4, 0xE3E0D2], fall(0.6), grain(0.9), fleck((0x7A745E, 0.12));
    EBONY "ebony" [0x0E0B0A, 0x17120F, 0x211A16, 0x2C231E, 0x3A2F28, 0x4F4138], weave(Weave::Grain);
    CHERRY "cherry wood" [0x34140C, 0x4C2014, 0x662E1D, 0x7E3D28, 0x985038, 0xB66C4E], weave(Weave::Grain), fleck((0x6A3A18, 0.15));
    /// what comes out of a village forge: grey, warm, never quite even
    SMITHY "forge steel" [0x2E2623, 0x3C3632, 0x4A423F, 0x5A514E, 0x706865, 0x897E78], fall(0.5), grain(1.0), belly(1.0), fleck((0x5E514B, 0.14));
    SLEEVE "sleeve iron" [0x2D2623, 0x342E2B, 0x3E3834, 0x4A423F, 0x564E4B, 0x6A615E], fall(0.5), belly(0.4);
    /// left out in the rain, and rubbed down again with a brick
    BROWNED "browned iron" [0x24170F, 0x382519, 0x4D3526, 0x624635, 0x7C5B46, 0x9A765E], fall(0.4), grain(1.3), clump(2.0), fleck((0x7A4A26, 0.22));
    PAINTED "cart paint" [0x16302C, 0x21443D, 0x2F5B50, 0x417364, 0x5A8D7C, 0x82AE9C], grain(1.1), clump(2.2), fleck((0x6A5A3C, 0.14));
    /// brass that has been to sea: some of it is still brass
    SEA_BRASS "sea brass" [0x2E2B24, 0x464434, 0x605D45, 0x7C7653, 0x9C9264, 0xC2B27E], fall(0.5), grain(1.3), clump(2.2), fleck((0x4F8A80, 0.36));
    TARRED "tarred iron" [0x12100E, 0x1D1916, 0x29241F, 0x373029, 0x484036, 0x5F5548], fall(0.4), grain(1.1), fleck((0x4A3216, 0.2));
    GANNET "white lead, flaking" [0x66645A, 0x85827A, 0xA5A298, 0xC0BDB2, 0xD6D3C8, 0xEBE9E0], grain(1.2), clump(2.2), fleck((0x8A6A44, 0.16));
    DEEP "bronze from deep water" [0x13211E, 0x1D322E, 0x2A4841, 0x3A5F55, 0x4F7A6C, 0x719C8C], fall(0.5), grain(1.2), clump(2.0), fleck((0x7C6A38, 0.18));
    TEAK "scrubbed teak" [0x46351F, 0x62492D, 0x7E613E, 0x997B52, 0xB49668, 0xD1B688], weave(Weave::Grain);
    MAHOGANY "ship's mahogany" [0x260E09, 0x3B170E, 0x522416, 0x6A3320, 0x85452C, 0xA66043], weave(Weave::Grain), fall(0.5);
    /// (There is another soot; this one is browner.)
    HOB_SOOT "soot and iron" [0x171513, 0x221F1C, 0x2F2B28, 0x3E3935, 0x504A45, 0x6A635D], fall(0.4), grain(1.2), fleck((0x4A3A2E, 0.2));
    // ---- out of the gutter: what each of them was before
    /// lumps, straps and rails: black, going brown
    SCRAP "scrap iron" [0x211D1C, 0x292420, 0x2E2925, 0x3B3633, 0x443E3A, 0x574D47], fall(0.55), grain(0.7), belly(0.8), fleck((0x3B3029, 0.16));
    /// pipe that has been in a wall
    PIPE "gas pipe" [0x272321, 0x362F2B, 0x45403C, 0x4F4843, 0x665952, 0x7C6C63], fall(0.5), grain(0.6), belly(1.5), fleck((0x453A30, 0.14));
    /// what a lamp or a bed was made of
    LAMP_BRONZE "lamp bronze" [0x5C4437, 0x6A5142, 0x846352, 0xA08070, 0xB69184, 0xC49F8A], fall(0.55), grain(0.6), clump(1.6), belly(2.0), edge(0.3), fleck((0x8D8070, 0.26));
    CHAIR_LEG "a chair leg" [0x231611, 0x2F1715, 0x382016, 0x462B1F, 0x5A332A, 0x65402D], fall(0.35), grain(1.0), belly(1.0);
    /// the iron round a fire
    GRATE "grate iron" [0x1C1A1A, 0x292524, 0x312D2A, 0x403733, 0x4A403B, 0x564D47], fall(0.5), grain(0.7), belly(0.7), fleck((0x3A2C28, 0.12));
    STOVE_PIPE "stove pipe" [0x3A3432, 0x423C38, 0x4B403B, 0x564C45, 0x645A52, 0x706458], fall(0.5), grain(0.5), belly(1.6);
    /// rust that has not cooled down: it is lit from inside, but only just
    HOT_RUST "hot rust" [0x79261A, 0x923200, 0xB43F00, 0xA45326, 0xC8683A, 0xD98151], fall(0.45), grain(1.3), belly(1.0), fleck((0x9C392C, 0.2)), glow(0.25);
    BOX_WOOD "box wood" [0x1F1611, 0x251B15, 0x2E2018, 0x3C2A21, 0x4C3528, 0x5A4134], fall(0.35), grain(0.9), belly(1.0);
    /// iron that has been through it more than once
    KILN_IRON "fired iron" [0x1A1615, 0x2A2523, 0x352F2C, 0x473F3A, 0x514A47, 0x6A5E53], fall(0.5), grain(0.9), belly(0.6), fleck((0x3C3030, 0.14));
    KILN_PIPE "fired pipe" [0x151211, 0x231F1C, 0x332D2A, 0x423D3A, 0x5E554F, 0x7A6E66], fall(0.5), grain(0.9), belly(1.2), fleck((0x4D4040, 0.14));
    /// where the fire has been under it
    SCORCHED "scorched copper" [0x4D2F24, 0x5F4332, 0x83614E, 0x8D3B33, 0x974540, 0x8D5742], grain(1.0), fall(0.3);
    /// hot rust an hour later, going brown from its edges inward
    COOLING_RUST "cooling rust" [0x692C07, 0x923200, 0xB43F00, 0xA45326, 0xC8683A, 0xD98151], fall(0.45), grain(1.3), belly(1.0), fleck((0x9C392C, 0.2)), glow(0.25);
    KILN_WOOD "singed wood" [0x24150E, 0x2C1A11, 0x3A1D16, 0x452721, 0x4D241C, 0x5F2A1F], fall(0.55), grain(0.9), clump(2.2), belly(1.4), fleck((0x3A2A1C, 0.16));
    /// cut out of whatever sheet there was
    TIN_BLADE "a blade out of sheet" [0x352F2C, 0x514A47, 0x615B53, 0x756A67, 0x978A84, 0xB5A79F], fall(0.7), clump(2.2), belly(1.0);
    /// brown and heavy: hammers, anvils, bedsteads
    ANVIL "anvil iron" [0x211D1C, 0x2D2725, 0x362F2B, 0x433731, 0x4D3F39, 0x5E4F46], fall(0.6), grain(0.7), belly(0.7), fleck((0x33302C, 0.18));
    ANVIL_FACE "anvil face" [0x292420, 0x312C28, 0x3A332D, 0x45392F, 0x574941, 0x6F5D53], fall(0.5), grain(0.7), belly(1.0);
    BED_BRONZE "bedstead bronze" [0x45392F, 0x4D3F39, 0x574A40, 0x655550, 0x7B685E, 0x8C786C], fall(0.6), grain(1.0), clump(1.7), belly(1.0), fleck((0x67625C, 0.28));
    RED_LEAD "red lead" [0x281A14, 0x371C17, 0x3A2119, 0x43261A, 0x482922, 0x533023], fall(0.6), grain(0.7), belly(0.4);
    GREY_SHEET "grey sheet" [0x443E3A, 0x4F4843, 0x5C5550, 0x6B6662, 0x807B77, 0x948E8A], fall(0.3), grain(0.9), clump(2.0), belly(0.6), fleck((0x6A584C, 0.16));
    /// zinc, in spangles, and brown wherever it was folded
    TIN_BATH "a tin bath" [0x43474A, 0x5C6264, 0x757C7D, 0x8D9493, 0xA6ACA9, 0xC4C8C3], fall(0.35), grain(1.25), clump(1.3), belly(0.7), fleck((0x8A6E54, 0.12));
    /// the green that is on every railing, and the rust that is under it, from the foot upward
    COUNCIL_GREEN "council green" [0x33201A, 0x4A3527, 0x454F3C, 0x55634A, 0x69785A, 0x8A9676], fall(0.62), grain(1.45), clump(1.5), belly(0.8), fleck((0x5E4632, 0.12));
    SIGN_YELLOW "sign yellow" [0x3C2A1C, 0x6B4A20, 0x9C7224, 0xBC8E2E, 0xD0A640, 0xE4C468], fall(0.62), grain(1.4), clump(1.6), belly(0.8), fleck((0x8E5E2E, 0.12));
    SIGN_RED "sign red" [0x33130F, 0x561D17, 0x7A271E, 0x963428, 0xAE4A3A, 0xCB7460], fall(0.6), grain(1.35), clump(1.6), belly(0.8), fleck((0x6A4030, 0.12));
    /// off a bath or a stove: white, and black where it has been hit
    BATH_ENAMEL "bath enamel" [0x26211F, 0x8C897E, 0xAFADA1, 0xC6C4B9, 0xD8D6CC, 0xEAE8E0], fall(0.5), grain(1.45), clump(1.5), belly(0.6), fleck((0xA89478, 0.10));
    /// the sky, the road, and a dark line where they meet
    BUMPER "bumper chrome" [0x24282D, 0x474E56, 0x79838B, 0xA7B0B6, 0xCDD4D7, 0xF2F5F4], fall(0.75), grain(0.9), clump(2.6), belly(0.6), fleck((0x7A6450, 0.08));
    /// gold leaf, put on with a thumb, and the black under it
    THUMBED_GILT "thumbed gilt" [0x221A14, 0x54391C, 0x8E6426, 0xBC8A36, 0xDBB052, 0xF4DA8C], fall(0.62), grain(1.45), clump(1.6), belly(0.9), fleck((0x7A4A2A, 0.10));
    /// the black of sewing machines and hearses: five coats, and rubbed down between them
    BLACK_JAPAN "black japan" [0x121013, 0x1B191D, 0x27252A, 0x35333A, 0x4A4852, 0x8C8A96], fall(0.7), grain(0.45), clump(3.0), edge(0.9), belly(0.5), fleck((0x5A4A2A, 0.08));
    // ---- copper that has lain in the ground (taken from the flanks of concept_weapons_scrap_00)
    /// dug up and wiped: brown-orange, and rosy where the hand has been
    DUG_COPPER "dug copper" [0x6E3825, 0x783F2D, 0x844733, 0x90503A, 0x9E5C45, 0xB06452], fleck((0xA85048, 0.05));
    /// what the ground makes of it: violet at the edges, wine-red in the middle
    CORRODED "corroded copper" [0x2F1829, 0x3F2033, 0x4D2739, 0x5C303F, 0x6C3845, 0x7E434D], fleck((0x5A3058, 0.06));
    /// what the rain makes of it, on roofs and saints
    ROOF_GREEN "roof copper" [0x26392F, 0x32493C, 0x3F5B4B, 0x4F6E5C, 0x64836E, 0x7F9C84], fleck((0x8A5A3C, 0.20));
    /// what heat makes of it, if one stops in time: indigo, teal, and old gold where it was hottest
    PEACOCK "peacock copper" [0x231E3A, 0x28304E, 0x2C465A, 0x3A5E60, 0x5A755A, 0x8A8852], fleck((0x7C3C7A, 0.16));
    /// blue-green glass melted on to copper, from when people had time
    KILN "kiln enamel" [0x12303A, 0x1A424C, 0x24575E, 0x336C6E, 0x4E8882, 0x84AE9E], grain(0.6), fleck((0x2C3E68, 0.12));
    /// grips and fore-ends that were wood once, and drank the wine of it
    STAINED "stained wood" [0x2C1616, 0x341C1C, 0x3A2121, 0x422A2A, 0x4A2F2F, 0x563636];
    /// magazines and tubes: slate-grey sheet, nearly black
    SLATE_SHEET "slate sheet" [0x1C1415, 0x251D1E, 0x2E2726, 0x38302C, 0x423934, 0x4E453E], fleck((0x4A4048, 0.10));
    /// the pale grey of pump handles
    PEWTER "pewter" [0x2D2624, 0x3C3431, 0x4A423D, 0x59514A, 0x6A6158, 0x827769], fleck((0x605850, 0.10));
    /// khaki that has been in a glove box for ten years
    DRAB "drab paint" [0x554531, 0x63553B, 0x736545, 0x857950, 0x9F9366, 0xBAB392], grain(0.95), fall(0.42), belly(0.7), clump(1.4);
    /// the grey of a car door
    ALLOY "plain alloy" [0x4D5861, 0x5E6D76, 0x728389, 0x889396, 0x9EA3A7, 0xBBC2C2], grain(1.2), fall(0.2), clump(1.2);
    /// what is painted in stripes with the black
    ASHLAR "stripe grey" [0x3E3F3B, 0x51544E, 0x666966, 0x857E7C, 0x949698, 0xB4B8B4], grain(0.9), fall(0.1), clump(1.2);
    /// wound copper: pale on the shoulder, red at the foot
    WINDING "wound copper" [0x8A452E, 0xA1563B, 0xB5714B, 0xC98C58, 0xDDA768, 0xF0C27C], fall(0.5), grain(0.7), clump(1.2);
    /// what one sees the charge through
    LILAC "lilac glass" [0x342453, 0x49316D, 0x60478A, 0x7A60A5, 0xA9879D, 0xADAC94], grain(1.6), fall(0.5), clump(1.6), glow(0.35);
    DUCK_EGG "duck-egg enamel" [0x55706E, 0x6F8E8A, 0x8CACA6, 0xA9C6BE, 0xC4DBD2, 0xE0EFE8], grain(0.8), fall(0.4);
    /// off a handbag, or meant to be taken for one
    TAUPE "handbag leather" [0x3A2820, 0x51392D, 0x6A4D3D, 0x82624E, 0x9C7C66, 0xB89C86], grain(0.8), clump(2.0), fall(0.4);
    EVENING "evening black" [0x101014, 0x1A1A20, 0x26262E, 0x35353F, 0x4A4A57, 0x70707F], grain(0.7), fall(0.5), clump(1.8);
    ROSE "rose gold" [0x5E3329, 0x86503F, 0xAC6E59, 0xCB8E78, 0xE2B09A, 0xF5D6C6], grain(0.9), fall(0.6);
    PEARL "mother-of-pearl" [0x8C8E9C, 0xA9ABB6, 0xC4C1C9, 0xD8D2D2, 0xE8E2DB, 0xF7F3ED], grain(1.3), fall(0.25), fleck((0x9EC6CC, 0.16));
    INDIGO "night blue" [0x15162E, 0x1F2142, 0x2B2F59, 0x3B4173, 0x525A92, 0x747EB8], grain(1.0), fall(0.45);
    TEAL "arcade teal" [0x123A40, 0x1C5058, 0x2A6A72, 0x3C868C, 0x58A6A8, 0x84CAC8], grain(1.0), fall(0.45);
    /// the paint of warnings
    SIGNAL "signal yellow" [0x6E5414, 0x92701C, 0xB68E26, 0xD6AA34, 0xEAC44C, 0xF8DE84], grain(0.7), fall(0.3);
    /// a light that says it is on
    PILOT "pilot light" [0x1C4A10, 0x266716, 0x3DA220, 0x2EB34F, 0x51BE6C, 0x9AE6B0], fall(0.2), grain(0.5), glow(0.95);
    SOOTY "sooty black" [0x1B1614, 0x231D1B, 0x2C2724, 0x362F2B, 0x413934, 0x4E453F], fall(0.15), grain(0.8), clump(1.0), edge(0.1), fleck((0x5A3A26, 0.05));
    // ---- the shells of those that hum, as dark as they are in the pictures
    HUM_RED "humming shell" [0x1F0B0B, 0x2D0F0F, 0x3E1313, 0x561B1B, 0x762A2A, 0xA44141], fall(0.7), grain(0.95), belly(0.7);
    HUM_GOLD "gold that hums" [0x4F320A, 0x6B450F, 0x8C5B18, 0xB07624, 0xD08E33, 0xF6AC4A], fall(0.7);
    HUM_GREEN "green window" [0x0A2005, 0x12350A, 0x1E4E12, 0x2F6E1E, 0x48922E, 0x78C050], grain(1.0);
    HUM_BAND "band of light" [0x0E2E35, 0x1B5765, 0x2B7182, 0x3E869A, 0x5AB0C4, 0x8ADCEC], fall(0.9), grain(0.4), belly(0.3), glow(0.45);
    MOON_SKIN "moon skin" [0x071B21, 0x042A2A, 0x143737, 0x314354, 0x647869, 0x909677], fall(0.55), grain(1.5), belly(2.2), clump(1.4), fleck((0x5A5A62, 0.16));
    MOON_PALE "pale skin" [0x49574D, 0x565A5F, 0x7C8767, 0x979F88, 0xA4A68C, 0xCDD3AE], fall(0.6), grain(1.0);
    MOON_GLINT "skin with the light on it" [0x33475C, 0x4B677E, 0x74897A, 0x919BA2, 0xA6C2AE, 0xEEF6C8], fall(0.6);
    MOON_JAR "moonlight in a jar" [0x134F5C, 0x00686A, 0x1C7A80, 0x1C9CA4, 0x4CA6AC, 0x25C8D2], fall(0.5), grain(0.7), glow(0.8);
    MOON_BUTT "deep teal" [0x040D12, 0x061C22, 0x0A3032, 0x123E46, 0x1C4E5A, 0x1C7280], fall(0.7), grain(1.0);
    GLASS_WINE "wine shell, nearly black" [0x28151C, 0x341925, 0x452332, 0x5C2B40, 0x7A2F4D, 0x96496A], fall(0.7), grain(1.0);
    GLASS_IRON "soot" [0x1A1A1B, 0x252427, 0x2E2C2C, 0x3B3737, 0x4B4443, 0x5F5955], fall(0.6), grain(1.1), belly(0.6), fleck((0x3A2C36, 0.14));
    GLASS_CLAMP "brown iron" [0x231F1D, 0x312D2A, 0x3F3935, 0x4D4541, 0x61554E, 0x7D6E64];
    GLASS_GREEN "patient glass" [0x0C2823, 0x143B33, 0x325750, 0x48867A, 0x69A69B, 0x8CC4B6], fall(0.9), clump(2.4), glow(0.04);
    GLASS_EYE "an eye of amber" [0x7A4E10, 0x996E19, 0xA17235, 0x9D8632, 0xC0A040, 0xE8CC64], grain(0.8), weave(Weave::Check), glow(0.35);
    HEAD_GREEN "farm bronze" [0x262B2B, 0x334040, 0x435353, 0x526767, 0x648181, 0x80A6A6], fall(0.85), grain(1.0), clump(1.8), belly(1.1), fleck((0x646464, 0.05));
    HEAD_BLACK "farm black" [0x131413, 0x1B1D1D, 0x272727, 0x333333, 0x404040, 0x545454], fall(0.5), grain(0.8);
    HEAD_GREY "farm grey" [0x232323, 0x383838, 0x4A4A4A, 0x5E5E5E, 0x707070, 0x808080], fall(0.5), grain(0.9), fleck((0x5D4F46, 0.12));
    HEAD_LEATHER "old red leather" [0x26100A, 0x33180F, 0x402016, 0x4E281B, 0x5E3021, 0x75422F], fall(0.7), clump(2.0), grain(1.0);
    HEAD_BRASS "farm brass" [0x4A2C10, 0x684320, 0x804E1C, 0xA3712C, 0xAC7B43, 0xC89858], grain(1.0);
    HEAD_EDGE "washed steel" [0x2A2C2C, 0x444848, 0x626867, 0x848B89, 0xA5ACA8, 0xCDD3CE], fall(0.6), clump(2.2), belly(1.4), fleck((0x7A4A40, 0.05));
    HEAD_HIDE "tanned hide" [0x4A3C34, 0x5F4E44, 0x786356, 0x8E7566, 0xA08676, 0xB49C8A], grain(1.2), clump(2.0);
    HEAD_STUD "a stud that sees" [0x2A0707, 0x3B0A0A, 0x4B0B0B, 0x5C1515, 0x6E1A1A, 0x8A2A24], glow(0.7);
    // ---- black stone, from before anybody
    ELDER_STONE "black stone" [0x0C0C0F, 0x141418, 0x1C1C21, 0x27272E, 0x353540, 0x50505E], fall(0.35), grain(0.55), clump(3.2), edge(1.3), belly(0.7), fleck((0x2A2438, 0.10));
    ELDER_GOLD "thin gold" [0x5A3E14, 0x86601E, 0xB0842E, 0xD0A346, 0xE8C368, 0xFBE29A], fall(0.4), grain(0.6);
    ELDER_CHIP "where the stone was struck" [0x1A1A20, 0x2A2A33, 0x3C3C48, 0x54545F, 0x74747F, 0x9C9CA8], fall(0.5), clump(1.6), grain(1.0);
    ELDER_BONE "bone gone brown" [0x3A2E20, 0x54432F, 0x705B41, 0x8C7556, 0xA8906F, 0xC6B08E], grain(1.0), clump(2.0);
    // ---- other shells
    SHELL_PEARL "pearl" [0x7C7A86, 0x9E9BA6, 0xBDB9BE, 0xD5D0CE, 0xEAE5DE, 0xFFFBF2], fall(0.45), grain(0.8), belly(0.7), fleck((0x9CD0CC, 0.24));
    SHELL_ROSE "rose gold" [0x5A2C28, 0x84483E, 0xAE6C5A, 0xCC8C74, 0xE4AC94, 0xF8D4C0], fall(0.7), grain(0.7);
    SHELL_OIL "oil on black water" [0x07080C, 0x0D1016, 0x151A23, 0x1F2734, 0x303C4E, 0x56657C], fall(0.5), grain(0.9), fleck((0x643C96, 0.24));
    SHELL_RIND "rind" [0x4E1E08, 0x74300C, 0x9E4812, 0xC4641C, 0xE2862E, 0xFFB45A], fall(0.6), grain(1.1), clump(1.8);
    SHELL_BEETLE "beetle green" [0x07180F, 0x0C281A, 0x123C28, 0x1C583A, 0x2E8052, 0x62C088], fall(0.7), grain(0.9), fleck((0x2C4CA8, 0.22));
    SHELL_SUNNED "shell that has lain in the sun" [0x4A443C, 0x645D52, 0x7E766A, 0x989082, 0xB2AA9A, 0xD0C8B8], fall(0.35), weave(Weave::Rot), fleck((0x7A8A7A, 0.12));
    SHELL_BURNT "shell burnt in falling" [0x120D0B, 0x1D1512, 0x2A1E19, 0x3A2921, 0x50392C, 0x94501E], fall(0.35), grain(1.2), weave(Weave::Rot);
    SHELL_NIGHT "a piece of the night" [0x06070F, 0x0A0C18, 0x0F1224, 0x161B34, 0x222C50, 0xDCE6FF], fall(0.3), grain(1.5), clump(1.0), edge(0.0), belly(0.4);
    // ---- what else stands about in the yard
    YARD_ENAMEL "chipped enamel" [0x4A3C34, 0x7E7A74, 0xA6A49C, 0xBEBCB4, 0xD2D0C8, 0xE6E4DE], fall(0.45), clump(2.2), fleck((0x8E4A26, 0.09));
    YARD_YELLOW "yard yellow" [0x4A3410, 0x6A4C14, 0x8C6A1E, 0xAC862A, 0xC8A240, 0xE4C46C], fall(0.6), clump(2.0), fleck((0x5A5048, 0.12));
    YARD_SKIN "skin" [0x5E342C, 0x7E4A3E, 0x9E6656, 0xB88270, 0xCE9E8C, 0xE6C0AE], fall(0.6), grain(0.8), clump(2.4), fleck((0xB05048, 0.16));
    YARD_BLUE "show blue" [0x0C1832, 0x142446, 0x1E3460, 0x2C4A82, 0x4264A0, 0x7494CC], fall(0.6), grain(0.6);
    // ---- other stone
    ELDER_BASALT "basalt" [0x1E1E20, 0x2C2C2E, 0x3A3A3D, 0x4A4A4E, 0x5E5E62, 0x7C7C80], fall(0.4), grain(1.3), clump(1.4);
    ELDER_DULL "where the gold was" [0x241C14, 0x34291C, 0x463826, 0x5A4832, 0x705C42, 0x8C7656], fall(0.4), grain(1.1);
    ELDER_SERPENT "serpentine" [0x0C1A14, 0x14281E, 0x1E3A2C, 0x2C503C, 0x44705A, 0x74A488], fall(0.4), grain(1.2), clump(2.6), fleck((0x88904A, 0.18));
    ELDER_ALABASTER "alabaster" [0x887658, 0xA89676, 0xC4B498, 0xDACCB2, 0xEAE0CA, 0xFBF6E6], fall(0.35), grain(0.7), clump(3.4), fleck((0xD0A070, 0.14));
    ELDER_VEINED "veined obsidian" [0x0A0810, 0x100D18, 0x171322, 0x241B3C, 0x3E2D74, 0x745AC0], fall(0.2), weave(Weave::Vein), glow(0.12);
    ELDER_GRANITE "red granite" [0x2C1614, 0x4A2622, 0x6A3C34, 0x88544A, 0xA47064, 0xC89A8C], fall(0.3), grain(1.7), clump(1.0), fleck((0x46464C, 0.24));
    ELDER_IRON "star iron" [0x24272C, 0x383C44, 0x50565E, 0x6C737C, 0x8E969E, 0xC0C8CE], fall(0.5), grain(1.0), weave(Weave::Grain);
    ELDER_LAPIS "lapis" [0x0A1028, 0x101A40, 0x18265C, 0x24367C, 0x3A5098, 0xE0B850], fall(0.3), grain(1.3), clump(1.2), edge(0.2), belly(0.5);
    // ---- what is swung and thrust
    PORCELAIN "porcelain" [0x7E766A, 0xA39B8C, 0xC5BDAC, 0xDED7C7, 0xEEE9DC, 0xFCFAF2], fall(0.7), grain(0.5), belly(0.4), edge(0.8);
    /// the dark red of the bands on `concept_spear_scrap_00`
    OXIDE "red lead" [0x2C1610, 0x3A1E16, 0x4A281D, 0x5B3224, 0x6E3E2D, 0x875039], grain(0.6);
    /// what is stamped and hung in the ear of a cow
    TAG "yellow tag" [0x5E4A12, 0x8A6E1C, 0xB4922A, 0xD6B23C, 0xECCE5C, 0xF9E794], grain(0.5), fall(0.2);
    /// what bottles are made of
    GREEN_GLASS "green glass" [0x0F2C1A, 0x1B4629, 0x2B663C, 0x428854, 0x68AE76, 0xB4E4B8], fall(0.8), grain(0.7), weave(Weave::Glass);
    BROWN_GLASS "brown glass" [0x2A1206, 0x46200C, 0x693413, 0x8E4E1E, 0xB67630, 0xE8B870], fall(0.8), grain(0.7), weave(Weave::Glass);
    CLEAR_GLASS "clear glass" [0x4A5A58, 0x667876, 0x869896, 0xA6B8B4, 0xC8D8D2, 0xEEF8F4], fall(0.8), grain(0.7), weave(Weave::Glass);
    /// whitewash that has had enough
    FLAKING "flaking paint" [0x6A6255, 0x938B7C, 0xBAB4A7, 0xD3CEC3, 0xE5E1D8, 0xF4F2EC], grain(1.1), clump(2.0), fall(0.35), fleck((0x7C6A50, 0.24));
    DUCT_TAPE "silver tape" [0x4A4E52, 0x64696E, 0x80868B, 0x9BA1A6, 0xB6BBBF, 0xD6D9DB], grain(0.6), weave(Weave::Wrap);
    CHARRED "charred wood" [0x0F0D0C, 0x1A1715, 0x272220, 0x38302C, 0x4E4540, 0x6E645C], weave(Weave::Grain), fleck((0x5A2A18, 0.12));
    /// what does not come out in cold water: the two darkest steps are not the wood's own
    BLOODY_WOOD "bloodied wood" [0x300A0A, 0x541210, 0x6A6053, 0x7E7464, 0x958B7B, 0xB2A99A], fall(0.5), grain(1.0), weave(Weave::Camo);
    BLOODY_RAG "bloodied rag" [0x3C0E0C, 0x661814, 0x9A8E7C, 0xB4A996, 0xCCC3B2, 0xE2DBCD], fall(0.5), grain(1.0), weave(Weave::Camo);
    BLOODY_EDGE "bloodied edge" [0x2C0808, 0x5A1210, 0x5A3E38, 0x6B615B, 0x827972, 0xA39B94], fall(0.3);
    // ---- strung, matched and sunlit: Shirakawa and Sethar, and whoever else keeps a bow
    /// black lacquer, thirty coats of it: what light there is runs along the edge
    URUSHI "black urushi" [0x0E0B0D, 0x181316, 0x241D21, 0x33292E, 0x483B41, 0x74646B], fall(0.6), grain(0.5), edge(1.1), belly(1.2), weave(Weave::Glass);
    /// red lacquer the colour of the inside of a plum
    CINNABAR "cinnabar lacquer" [0x2A0B0C, 0x431213, 0x611A1A, 0x802723, 0x9C3A30, 0xC0604E], fall(0.65), grain(0.6), edge(0.9), belly(1.2), weave(Weave::Glass);
    /// gold dust shaken into wet lacquer, and polished down to
    PEARSKIN "gold in lacquer" [0x26110A, 0x3E1E10, 0x5E341C, 0x865628, 0xB4823C, 0xDCB468], fall(0.5), grain(1.5), belly(1.0), fleck((0xF2C860, 0.22));
    SNOW_LACQUER "white lacquer" [0x7E746C, 0x9E948A, 0xBEB4A8, 0xD8CFC2, 0xECE5D9, 0xFCF8F0], fall(0.55), grain(0.5), edge(0.7), weave(Weave::Glass);
    PINE_LACQUER "green lacquer" [0x09140F, 0x0F2118, 0x183225, 0x244735, 0x365E48, 0x5F8A70], fall(0.6), grain(0.6), edge(0.9), belly(1.2), weave(Weave::Glass);
    /// split cane, wound tight
    CANE "cane" [0x5E4C28, 0x7C6638, 0x9A824C, 0xB69E66, 0xD0BA86, 0xEAD8AE], fall(0.5), grain(0.7), weave(Weave::Ribs);
    /// bamboo that has hung a hundred years over somebody's hearth
    SMOKED_CANE "smoked bamboo" [0x24150B, 0x382314, 0x52361F, 0x6E4C2D, 0x8E6841, 0xB48E62], fall(0.5), grain(0.9), belly(1.4), weave(Weave::Grain);
    GREEN_CANE "bamboo" [0x3F3B1C, 0x5A552A, 0x77713A, 0x958D4E, 0xB4AB6A, 0xD8D096], fall(0.5), grain(0.9), belly(1.4), weave(Weave::Grain);
    OX_HORN "ox horn" [0x15110E, 0x241C17, 0x392D23, 0x574534, 0x80694D, 0xB09A74], fall(0.6), grain(1.1), edge(0.8), weave(Weave::Grain);
    /// flax, waxed
    BOWSTRING "bowstring" [0x6A5C44, 0x89795C, 0xA79777, 0xC2B392, 0xDACDAF, 0xF0E7D0], grain(0.6), fall(0.2);
    GOOSE "goose feather" [0x5C5A58, 0x7F7C78, 0xA19D97, 0xC0BBB3, 0xDAD6CD, 0xF2EFE7], fall(0.3), grain(0.9);
    DYED "indigo cloth" [0x111729, 0x19223A, 0x243150, 0x334467, 0x4A5E82, 0x7082A2], grain(1.0), fall(0.4);
    /// two sorts of iron hammered into one, and etched to show it
    WATERED "watered steel" [0x1E2124, 0x32383D, 0x4B545A, 0x69747A, 0x8E999E, 0xC0CACC], fall(0.6), belly(1.2), grain(0.9), weave(Weave::Wrap);
    /// blue glaze, as on hippopotamuses
    FAIENCE "blue glaze" [0x10363E, 0x184F59, 0x226B75, 0x34888F, 0x5EABA9, 0xA2D4CA], fall(0.65), grain(0.9), clump(1.8), fleck((0x2C5F8A, 0.10));
    /// the night sky, dug up
    NIGHT_STONE "blue stone" [0x0E1430, 0x16204C, 0x20306C, 0x30478C, 0x4E68AC, 0x8CA0D0], fall(0.55), grain(1.0), fleck((0xD8A848, 0.09));
    /// what is not gold, and says so
    DESERT_BRONZE "desert bronze" [0x3A2212, 0x54341C, 0x704A28, 0x8C6238, 0xA87C4C, 0xC8A070], fall(0.7), grain(1.0), clump(2.0), belly(0.9);
    TEMPLE_GOLD "temple gold" [0x563810, 0x78501A, 0x986627, 0xB87E34, 0xD69B4A, 0xEAC080], fall(0.75), grain(0.9), belly(0.8), edge(0.5);
    ALABASTER "alabaster" [0x8A7857, 0xA89573, 0xC4B290, 0xDACAAA, 0xEBDFC4, 0xFBF5E3], fall(0.4), grain(0.9), clump(2.2);
    FIRED_CLAY "fired clay" [0x42201A, 0x5E3020, 0x7E452E, 0x9C5D40, 0xB87A58, 0xDAA280], fall(0.6), grain(0.9), clump(2.0);
    /// noon, kept in a jar
    NOON "bottled noon" [0xB45E12, 0xDE8A1C, 0xF8B232, 0xFFD25A, 0xFFE892, 0xFFFADC], fall(0.3), grain(0.7), glow(0.95);
    /// the end of a slow match
    COAL "a match's coal" [0x641406, 0xA42A0A, 0xDE5014, 0xFF8428, 0xFFB652, 0xFFE8A0], fall(0.2), grain(0.8), glow(0.9);
}
