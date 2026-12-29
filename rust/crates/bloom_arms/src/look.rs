//! What a weapon is made of: eight materials, one for each purpose, and the letters by which
//! drawings ask for them. Materials that more than one maker uses are here; what is only one's own is in `coats/`.

pub use crate::coats::{cinderlock::mats::*, eisenbart::mats::*, elder::mats::*, gutter::mats::*, hob::mats::*, husbandry::mats::*, nobody::mats::*, quietline::mats::*};
pub use crate::coats::{raijin::mats::*, sethar::mats::*, shirakawa::mats::*, tarnish::mats::*, union::mats::*, verrier::mats::*, visitor::mats::*, works::mats::*, wrackham::mats::*};
use crate::mark::Stamp;
use crate::paint::{Mat, Rgba, Role, Weave, HOLE, VOID};
use crate::skin::Skin;

/// A set of materials, and what is laid over them. Every part is drawn in terms of these, so that any part can be made by
/// anybody.
#[derive(Clone, Copy, Debug)]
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
    /// what comes to light where the paint has gone
    pub bare: Mat,
    /// laid over all of it, the second over the first; a finish that says nothing gets one out of its maker's book, or none
    pub skin: [Skin; 2],
    /// a mark this finish always has
    pub mark: Option<Stamp>,
}
/// For `..BARE`: nothing laid over it, and steel under the paint.
pub const BARE: Look = Look { metal: IRON, dark: PITCH, trim: STEEL, wood: WALNUT, wrap: LEATHER, blade: EDGE, accent: BRASS, glow: LAMP, bare: STEEL, skin: [Skin::none(), Skin::none()], mark: None };

impl Look {
    /// Every material knows what it is there for (`paint::Role`).
    pub fn sorted(self) -> Look {
        let r = |m: Mat, r: Role| m.role(r);
        Look {
            metal: r(self.metal, Role::Metal), dark: r(self.dark, Role::Dark), trim: r(self.trim, Role::Trim), wood: r(self.wood, Role::Wood), wrap: r(self.wrap, Role::Wrap),
            blade: r(self.blade, Role::Blade), accent: r(self.accent, Role::Accent), glow: r(self.glow, Role::Glow), ..self
        }
    }
    /// Those of its materials that lie side by side on every weapon and look so much alike that nobody could tell where one
    /// ends: which two, and how far apart they are (`Mat::apart`; 0.075 is little, 0.15 is plain).
    pub fn alike(&self) -> Vec<(&'static str, f32)> {
        [("metal and dark", self.metal, self.dark), ("metal and trim", self.metal, self.trim), ("metal and wood", self.metal, self.wood), ("dark and trim", self.dark, self.trim), ("metal and accent", self.metal, self.accent), ("trim and accent", self.trim, self.accent)]
            .iter().map(|(n, a, b)| (*n, a.apart(b))).filter(|q| q.1 < 0.075).collect()
    }
    /// What a letter of a drawing stands for. `0`-`5` is the material of the face itself from dark
    /// to light, `a`-`f` trim, `g`-`l` dark, `m`-`r` wood, `s`-`x` accent, `A`-`F` glow, `G`-`L`
    /// metal, `M`-`R` wrap, `S`-`X` blade. `#` is the dark inside, `_` cuts a hole, `+` and `-` make what is
    /// there a step lighter or darker (`Tile::print`), anything else leaves the square as it was.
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

/// Materials: a name, six colours from dark to light, and whatever is not as usual about it (`Mat`). (Colours are as in full
/// light. They were taken from the reference pictures, where a flank stands in about four fifths of it.)
macro_rules! mats {
    ($($(#[$doc:meta])* $id:ident $name:literal $ramp:expr $(, $f:ident($v:expr))*;)*) => {
        $($(#[$doc])* pub const $id: Mat = Mat::new($ramp)$(.$f($v))*;)*
        /// All of them by name, for sheets and tests.
        pub const MATS: &[(&str, Mat)] = &[$(($name, $id)),*];
    };
}

mats! {
    /// warm black iron: receivers, magazines
    IRON "black iron" [0x1F1B18, 0x2A2521, 0x37302C, 0x453D39, 0x544D49, 0x656059], grain(0.95), fleck((0x45352E, 0.18));
    PITCH "blacked steel" [0x171514, 0x201D1C, 0x2A2725, 0x34312F, 0x403C3A, 0x4D4947], fall(0.5), fleck((0x33302A, 0.16));
    STEEL "grey steel" [0x3A3532, 0x4B4542, 0x5E5754, 0x716A67, 0x857E7A, 0x9B948E], grain(0.95), fleck((0x6E5F58, 0.16)), sheen(0.6);
    SILVER "bright steel" [0x4E5157, 0x686D74, 0x848A92, 0xA1A7AE, 0xC1C6CB, 0xE2E6E9], fall(0.5), sheen(0.95);
    BRONZE "pale bronze" [0x694E40, 0x785E4D, 0x896E5E, 0x997F6E, 0xAF8E7E, 0xC59D8C], grain(0.7), clump(2.0), belly(2.0), fall(0.5), fleck((0x8C8672, 0.22));
    EDGE "ground edge" [0x3E3A38, 0x504B49, 0x635D5B, 0x756F6D, 0x888280, 0x9D9691], fall(0.7), clump(2.4), belly(1.8), sheen(0.6);
    EDGE_DARK "dark edge" [0x39292C, 0x45383D, 0x50494F, 0x60575E, 0x71676D, 0x82777E], fall(0.8), clump(2.4), belly(1.8);
    EDGE_RUST "pitted edge" [0x36312F, 0x483F3A, 0x584E47, 0x675D57, 0x766E67, 0x857E78], fall(0.3), weave(Weave::Rot), sheen(0.05);
    FOLDED "folded steel" [0x3A3E44, 0x515962, 0x6C757F, 0x88929C, 0xA7B0B8, 0xC8CFD3], fall(0.6), weave(Weave::Grain), sheen(0.95);
    /// gold where the light falls, copper lower down, and red at the foot
    BRASS "red brass" [0x6E3028, 0x86402F, 0x9E563A, 0xB26E44, 0xBE8850, 0xCB9C5E], fall(0.85), edge(0.3), belly(0.8), fleck((0xB88E52, 0.18)), sheen(0.6);
    COPPER "copper" [0x6C3927, 0x85482E, 0x9F573B, 0xB66949, 0xCB7D5A, 0xE1926D], grain(1.1), sheen(0.6);
    GOLD "gold" [0x74481E, 0x935F24, 0xB1792E, 0xCF9340, 0xE2AE62, 0xEFCB8C], fall(0.6), belly(1.1), sheen(0.75);
    WALNUT "walnut" [0x28140C, 0x371E12, 0x48291A, 0x593524, 0x6B4430, 0x7E543D], weave(Weave::Grain), fleck((0x5A3A1E, 0.2)), sheen(0.15);
    REDWOOD "red wood" [0x240F0A, 0x33160F, 0x431F16, 0x522A1D, 0x633627, 0x754433], grain(1.0), belly(1.3), fall(0.3), fleck((0x4C1C1A, 0.24)), sheen(0.15);
    CHEQUER "chequered wood" [0x240F0A, 0x33160F, 0x431F16, 0x522A1D, 0x633627, 0x754433], weave(Weave::Check), fleck((0x4C1C1A, 0.2)), sheen(0.15);
    ASH "pale wood" [0x775B3D, 0x8B6B44, 0x9D7B4E, 0xAE8D5A, 0xBD9F6D, 0xCAB286], weave(Weave::Grain), sheen(0.15);
    DRIFT "grey wood" [0x514A41, 0x62594D, 0x73695B, 0x837A6A, 0x948A7A, 0xA49C8C], weave(Weave::Grain), sheen(0.05);
    LEATHER "leather" [0x34190F, 0x46251A, 0x593223, 0x6D3F2D, 0x824F3A, 0x976048], clump(2.2), sheen(0.15);
    CORD "cord" [0x6B5741, 0x7E6747, 0x907751, 0xA3875D, 0xB2996F, 0xC0AC88], weave(Weave::Wrap), sheen(0.05);
    TAPE "black tape" [0x161514, 0x201E1D, 0x2C2A28, 0x3A3735, 0x494643, 0x595551], weave(Weave::Wrap), sheen(0.05);
    LACQUER "red lacquer" [0x3F0E11, 0x601518, 0x831A1D, 0xA52523, 0xC23B2F, 0xD16047], fall(0.6), grain(0.5), weave(Weave::Glass), sheen(0.7);
    RAY "ray skin" [0xA49D8C, 0xB5AF9C, 0xC6C0AE, 0xD8D3C3, 0xE7E3D7, 0xF5F2EA], grain(1.5), sheen(0.15);
    KHAKI "khaki paint" [0x63563B, 0x766540, 0x897543, 0x988754, 0xA69969, 0xB3AB80], grain(1.5), fall(0.45), sheen(0.22);
    SLATE "blue-grey alloy" [0x5F6B76, 0x6D7C88, 0x7C8D99, 0x8F9DA9, 0xA2AEB8, 0xB6C0C5], grain(1.3), sheen(0.22);
    RUBBER "black rubber" [0x151416, 0x1F1E21, 0x2A292D, 0x37363B, 0x46454B, 0x55545B], fall(0.3), weave(Weave::Ribs), sheen(0.22);
    PLASTIC "black polymer" [0x151416, 0x1F1E21, 0x2A292D, 0x37363B, 0x46454B, 0x55545B], grain(0.8), sheen(0.22);
    WHITE "white enamel" [0x9BA2AB, 0xADB3BC, 0xBFC5CB, 0xD3D7DB, 0xE5E8EA, 0xF5F7F7], grain(0.7), fall(0.5), sheen(0.22);
    VERDIGRIS "green bronze" [0x4E5252, 0x536564, 0x5C7775, 0x678887, 0x749A99, 0x88ABA9], grain(1.3), clump(2.0), fall(0.5);
    RUST "rust" [0x532C20, 0x6B3622, 0x814325, 0x95512D, 0xA66335, 0xB57642], weave(Weave::Rot), sheen(0.05);
    HOT "metal still hot" [0xA73328, 0xBC4526, 0xCE5A22, 0xDE6F24, 0xE88935, 0xE1AA59], grain(1.8), glow(0.35);
    LAVA "a crack with fire in it" [0x8B2D22, 0xAB2C1C, 0xC93016, 0xD94B16, 0xDD6F1B, 0xCF9840], grain(1.6), glow(0.75);
    TANK "light in a jar" [0x1E8284, 0x2A9A9F, 0x2DB4BC, 0x4BCCD0, 0x79E2E4, 0xADF2F2], fall(0.5), grain(0.7), glow(0.8), sheen(0.7);
    STARGLASS "star glass" [0x204A45, 0x286159, 0x33796D, 0x43917F, 0x5BA893, 0x7CBEAB], fall(0.9), clump(2.4), glow(0.10), sheen(0.7);
    AMBER_EYE "an amber eye" [0xA2692D, 0xBB802A, 0xD4982B, 0xE4B445, 0xF2D075, 0xFBE9AD], grain(0.8), fall(0.5), weave(Weave::Glass), glow(0.55), sheen(0.7);
    BONE "bone" [0x928466, 0xA39673, 0xB4A883, 0xC4B997, 0xD3CCAF, 0xE4DEC9], grain(1.1), clump(2.0), sheen(0.15);
    VIOLET "violet cell" [0x594C84, 0x685B97, 0x7A6AAA, 0x8B7CB6, 0x9B90BF, 0xABA4C3], grain(1.4), glow(0.35);
    RED_EYE "red lamp" [0x71211D, 0x911E1A, 0xAF1D1C, 0xC92520, 0xDA4234, 0xD27062], glow(0.7), grain(0.6);
    LAMP "warm lamp" [0xCA793A, 0xDF8A34, 0xEDA035, 0xF6B84A, 0xF4D280, 0xF4E9BE], glow(0.9), grain(0.5);
    /// what Verrier does to steel: black, and here and there a little brown
    BLACKING "court black" [0x161514, 0x1E1C1A, 0x272422, 0x36322E, 0x433D3A, 0x524B48], fall(0.5), belly(1.2), fleck((0x3A2A26, 0.18));
    OILED "oiled walnut" [0x23120B, 0x2F1A10, 0x3C251A, 0x472C1D, 0x563524, 0x69432E], weave(Weave::Grain), fleck((0x4A2A14, 0.15)), sheen(0.15);
    /// heated in charcoal until it goes the colour of the sky an hour after sunset
    BLUED "blued steel" [0x12151D, 0x1C2330, 0x283348, 0x33445F, 0x405775, 0x516989], fall(0.6), belly(1.4), fleck((0x3A2F4A, 0.16)), sheen(0.6);
    OLD_SILVER "old silver" [0x595853, 0x706F68, 0x87867E, 0xA09E94, 0xB9B7AB, 0xD3D0C2], fall(0.6), grain(0.9), fleck((0x7A745E, 0.12)), sheen(0.75);
    EBONY "ebony" [0x181413, 0x211B18, 0x2C241F, 0x372D28, 0x463A32, 0x56483E], weave(Weave::Grain), sheen(0.15);
    CHERRY "cherry wood" [0x3D1A11, 0x522418, 0x682F1E, 0x7C3C27, 0x904A33, 0xA05C40], weave(Weave::Grain), fleck((0x6A3A18, 0.15)), sheen(0.15);
    /// khaki that has been in a glove box for ten years
    DRAB "drab paint" [0x564632, 0x64563C, 0x746646, 0x84784F, 0x94895D, 0xA19A7C], grain(0.95), fall(0.42), belly(0.7), clump(1.4), sheen(0.22);
    /// the grey of a car door
    ALLOY "plain alloy" [0x56616B, 0x63727B, 0x728389, 0x889396, 0x9DA2A6, 0xAEB5B5], grain(1.2), fall(0.2), clump(1.2), sheen(0.22);
    /// what is painted in stripes with the black
    ASHLAR "stripe grey" [0x4C4D49, 0x5A5D57, 0x6A6D6A, 0x817A78, 0x8B8D8F, 0x9B9F9B], grain(0.9), fall(0.1), clump(1.2), sheen(0.22);
    EVENING "evening black" [0x141419, 0x1F1F25, 0x2B2B33, 0x393943, 0x474754, 0x575764], grain(0.7), fall(0.5), clump(1.8), sheen(0.22);
    ROSE "rose gold" [0x79473B, 0x955B49, 0xB0715C, 0xC78B75, 0xD8A792, 0xE4C6B7], grain(0.9), fall(0.6), sheen(0.75);
    PEARL "mother-of-pearl" [0x9092A1, 0xA9ABB6, 0xC4C1C9, 0xD8D2D2, 0xE8E2DB, 0xF7F3ED], grain(1.3), fall(0.25), fleck((0x9EC6CC, 0.16)), sheen(0.75);
    SOOTY "sooty black" [0x1A1513, 0x231D1B, 0x2C2724, 0x362F2B, 0x413934, 0x4E453F], fall(0.15), grain(0.8), clump(1.0), edge(0.1), fleck((0x5A3A26, 0.05)), sheen(0.22);
    PORCELAIN "porcelain" [0x988F82, 0xAFA697, 0xC6BEAD, 0xDDD6C6, 0xEDE8DB, 0xFBF9F1], fall(0.7), grain(0.5), belly(0.4), edge(0.8), sheen(0.7);
    /// what bottles are made of
    GREEN_GLASS "green glass" [0x1C3D28, 0x255334, 0x2F6B40, 0x3E8350, 0x579965, 0x82AA85], fall(0.8), grain(0.7), weave(Weave::Glass), sheen(0.7);
    BROWN_GLASS "brown glass" [0x361A0C, 0x512813, 0x6E3816, 0x894A1B, 0x9D6320, 0xA88043], fall(0.8), grain(0.7), weave(Weave::Glass), sheen(0.7);
    CLEAR_GLASS "clear glass" [0x5E706E, 0x738684, 0x8A9C9A, 0xA2B3B0, 0xBBCBC5, 0xD8E1DD], fall(0.8), grain(0.7), weave(Weave::Glass), sheen(0.7);
    /// flax, waxed
    BOWSTRING "bowstring" [0x8A7A5E, 0x9C8B6B, 0xAC9C7B, 0xBDAE8D, 0xCDC0A3, 0xDBD3BD], grain(0.6), fall(0.2), sheen(0.05);
    GOOSE "goose feather" [0x84817F, 0x95928E, 0xA7A39D, 0xBAB5AD, 0xCBC7BE, 0xDCD9D2], fall(0.3), grain(0.9), sheen(0.05);
    /// what is not gold, and says so
    DESERT_BRONZE "desert bronze" [0x4F3220, 0x623F26, 0x754E2B, 0x875E35, 0x986E41, 0xA58156], fall(0.7), grain(1.0), clump(2.0), belly(0.9);
    TEMPLE_GOLD "temple gold" [0x5F4016, 0x7C531D, 0x996728, 0xB77D33, 0xD09646, 0xDDB476], fall(0.75), grain(0.9), belly(0.8), edge(0.5), sheen(0.75);
}
