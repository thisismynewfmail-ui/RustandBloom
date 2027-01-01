//! Clothing: what exists, who wears it, and how each piece is cut.
//!
//! A garment is a `Def` (the pattern a tailor keeps) plus a `Garment` (one actual
//! piece with its colours, wear, stains and history).

use crate::color::Rgb;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Slot {
    Face, InnerTop, OuterTop, InnerBottom, OuterBottom, FeetInner, FeetOuter,
    Hat, Jacket, Waist, Hands, Neck, Back,
}
impl Slot {
    /// Underwear and bras: once they are on, they stay on.
    pub fn locked(self) -> bool {
        matches!(self, Slot::InnerTop | Slot::InnerBottom)
    }
}
/// The seven slots every person is generated with.
pub const BASE_SLOTS: [Slot; 7] = [
    Slot::Face, Slot::InnerTop, Slot::OuterTop, Slot::InnerBottom, Slot::OuterBottom, Slot::FeetInner, Slot::FeetOuter,
];
pub const ALL_SLOTS: [Slot; 13] = [
    Slot::Face, Slot::InnerTop, Slot::OuterTop, Slot::InnerBottom, Slot::OuterBottom, Slot::FeetInner, Slot::FeetOuter,
    Slot::Hat, Slot::Jacket, Slot::Waist, Slot::Hands, Slot::Neck, Slot::Back,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fabric {
    Cotton, Linen, Wool, Knit, Denim, Leather, Silk, Synthetic, Stretch, Fur, Canvas, Mail, Plate, Rubber, Straw, Carapace,
}
impl Fabric {
    /// How much a cloth holds its own shape: 0 silk .. 1 felt.
    pub fn body(self) -> f32 {
        match self {
            Fabric::Silk => 0.05,
            Fabric::Linen | Fabric::Synthetic => 0.25,
            Fabric::Cotton | Fabric::Knit | Fabric::Stretch => 0.35,
            Fabric::Wool | Fabric::Denim | Fabric::Mail => 0.55,
            Fabric::Leather | Fabric::Fur | Fabric::Canvas | Fabric::Rubber | Fabric::Straw => 0.75,
            Fabric::Plate | Fabric::Carapace => 1.0,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pattern {
    Solid, StripeH, StripeV, Plaid, Check, Dots, Floral, Camo, Chevron, Circuit, Brocade, Panel, Yoke, Ribs, Quilt, Hazard,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Neckline { Crew, Vee, Scoop, Square, Collar, Turtle, Strap, Wrap, High, Cowl }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front { Plain, Buttons, Zip, Laces, Wrap, Double, Bib, Open, Tabard, Pinny, Reading, Ward }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extra {
    None, Sash, Belt, Tail, Hood, Pads, Bow, Tie, Scarf, Cape, Apron, Pack, Quiver, Suspenders, Obi, Pendant, Cables, Tag, Pinafore, Reading, Ward,
}
impl Extra {
    /// One of the gowns that go with a post (`gown`)?
    pub fn uniform(self) -> bool {
        matches!(self, Extra::Pinafore | Extra::Reading | Extra::Ward)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Cloth,
    // shoes
    Flat, Sneaker, Boot, TallBoot, Heel, Sandal, Clog, Sabaton, Court,
    // hats
    Cap, Beanie, WideBrim, Straw, TopHat, Helmet, Hard, Kabuto, Beret, Bonnet, HoodUp, Crown, Headset, Tricorn, Coif, Fedora, Lobes, Folded,
    // faces
    Glasses, Round, Shades, Goggles, Monocle, Patch, Mask, Visor, Bandana, Respirator, Makeup,
    // hands
    Glove, Gauntlet, Wraps,
}

/// Coverage in design rows; see `shape` for landmarks. Negative means absent.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub top: f32,
    pub hem: f32,
    pub sleeve: f32,
    pub legs: f32,
    pub skirt: f32,
    pub flare: f32,
    /// 0 skin tight .. 1 hangs loose
    pub ease: f32,
    pub neck: Neckline,
    pub front: Front,
    pub extra: Extra,
}
const NO: f32 = -1.0;
const CUT: Cut = Cut { top: NO, hem: NO, sleeve: NO, legs: NO, skirt: NO, flare: 0.0, ease: 0.2, neck: Neckline::Crew, front: Front::Plain, extra: Extra::None };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sex { Any, F, M }

pub struct Def {
    pub id: &'static str,
    pub name: &'static str,
    pub slot: Slot,
    pub form: Form,
    pub cut: Cut,
    pub fabric: Fabric,
    /// primary and secondary colour choices
    pub a: &'static [u32],
    pub b: &'static [u32],
    pub pats: &'static [Pattern],
    pub sex: Sex,
    /// Culture, occupation and persona tags that make someone reach for this.
    pub tags: &'static [&'static str],
    pub formal: f32,
    pub warm: f32,
    pub armor: f32,
    pub price: f32,
}

// Shared palettes
const EARTH: &[u32] = &[0x6B5138, 0x7E6A4A, 0x54432F, 0x8A7B5C, 0x4C4A38, 0x75553A];
const RUSTIC: &[u32] = &[0x9C4A32, 0x4D6240, 0xB98A3E, 0x4A5F78, 0x7B3B3A, 0xC7B58E];
const OLIVE: &[u32] = &[0x788E5C, 0x6F875C, 0x879A66, 0x647C55];
const WHITES: &[u32] = &[0xEDE8DC, 0xE4E6EA, 0xD9D2C2, 0xF3EFE8];
const INK: &[u32] = &[0x24262C, 0x2E3038, 0x1D1C22, 0x383A44];
const DENIMS: &[u32] = &[0x4A6A92, 0x35507A, 0x6D8CB0, 0x2B3A55];
const PASTEL: &[u32] = &[0xE7A9B7, 0xA9C6E4, 0xCDB4E0, 0xB6DCC0, 0xF1D7A0, 0xF3C6A6];
const BRIGHT: &[u32] = &[0xD8475A, 0x3E8FC9, 0xE8B23A, 0x4FAE7B, 0x8E5BB8, 0xE97B3C];
const NEON: &[u32] = &[0xFF3D81, 0x21E6D1, 0xB7F22A, 0x8A4DFF, 0xFF7A1A, 0x2AA8FF];
const ROYAL: &[u32] = &[0x7A1F33, 0x243C6E, 0x4B2A63, 0x1F5A4A, 0x9A7B34, 0x2B2532];
const SNOW: &[u32] = &[0xC23B3B, 0x2F4E77, 0xE9E4DA, 0x3D6A5E, 0x6B4E7E, 0xB07A9A];
const HIDES: &[u32] = &[0x5B4030, 0x3E2E26, 0x7A5638, 0x2A2220, 0x8B6A48];
const METAL: &[u32] = &[0x8D949C, 0x70767F, 0xA7A48F, 0x5C5F66];
const SANDS: &[u32] = &[0xD8C39A, 0xB9925A, 0xE6DCC4, 0x9C5B3C, 0x3F7C80];
const HARVEST: &[u32] = &[0xB9B6A6, 0x9FA39A, 0xC4B8A4];
// what the watch of each people wears is one colour, or it would not be a uniform
const WARDEN: &[u32] = &[0x3F5A38];
const CONSTABLE: &[u32] = &[0x2B3A5E];
const SHELL: &[u32] = &[0x1A1E27];
const SHELL_LIT: &[u32] = &[0x21E6D1];
const TOWN_RED: &[u32] = &[0x7E1F2C];
const TOWN_GOLD: &[u32] = &[0xC9A348];
const INDIGO: &[u32] = &[0x2C3F74];
const LACQUER: &[u32] = &[0x221C20];
const PIT: &[u32] = &[0x7A4A22];
const BRASSY: &[u32] = &[0xC79A3C];
const HARBOUR: &[u32] = &[0x1F3A46];
const SIGNAL: &[u32] = &[0xB2402E];
const TEAL: &[u32] = &[0x2F7F86];
const LINEN: &[u32] = &[0xE3D7B8];
// what is grown in a nest, and has never seen the sun
const GROWN: &[u32] = &[0x3E4C48, 0x44463E, 0x3A4650, 0x4C4048];
const FIRE: &[u32] = &[0x9E3420];
const DUTY: &[u32] = &[0x2B2D38];
const HOUSE: &[u32] = &[0x6A7EDC, 0x6A7EDC, 0x6A7EDC, 0x2B3046, 0x26262E];
const STARCH: &[u32] = &[0xEFECE6];
// a library, an archive, a counter; and the wards
const READING: &[u32] = &[0x2F4A40, 0x5A2E36, 0x3A4058, 0x54402E];
const BLOUSE: &[u32] = &[0xE6DECC, 0xDFE2E4];
const WARDS: &[u32] = &[0x8CA6C2, 0x93B3A6, 0xA39EBA];
const COURT: &[u32] = &[0x4A57AE, 0x4A57AE, 0x2A2C38];
const LEGGING: &[u32] = &[0x1F2026, 0x3B3E4C, 0x50364A, 0x2C4744, 0x5A5D66, 0x6B4A5C];

macro_rules! defs {
    ($($id:ident $name:literal $slot:ident $form:ident [$($k:ident $v:expr),*] $fab:ident $a:ident $b:ident [$($p:ident)*] $sex:ident [$($tag:literal)*] $formal:literal $warm:literal $armor:literal $price:literal;)*) => {
        pub static DEFS: &[Def] = &[$(Def {
            id: stringify!($id), name: $name, slot: Slot::$slot, form: Form::$form,
            #[allow(clippy::needless_update)]
            cut: Cut { $($k: $v,)* ..CUT },
            fabric: Fabric::$fab, a: $a, b: $b, pats: &[$(Pattern::$p),*], sex: Sex::$sex,
            tags: &[$($tag),*], formal: $formal, warm: $warm, armor: $armor, price: $price,
        }),*];
    };
}
use Extra as X;
use Front as Fr;
use Neckline as N;

// tags: hearth crown metro kuro grau yuki deep salt ossu  = the nine cultures
defs! {
    // ---- inner tops -------------------------------------------------------
    undershirt "undershirt" InnerTop Cloth [top 0.6, hem 13.5, sleeve 2.0, neck N::Scoop] Cotton WHITES WHITES [Solid] Any ["hearth" "deep" "salt" "metro" "crown" "poor"] 0.2 0.15 0.0 6.0;
    tank "ribbed tank" InnerTop Cloth [top 0.6, hem 13.0, neck N::Strap] Stretch INK WHITES [Ribs Solid] Any ["metro" "kuro" "deep" "sport"] 0.1 0.05 0.0 7.0;
    bralette "bralette" InnerTop Cloth [top 1.2, hem 7.4, neck N::Strap] Cotton PASTEL WHITES [Solid Floral] F ["metro" "crown" "hearth" "soft"] 0.2 0.05 0.0 12.0;
    sportsbra "sports bra" InnerTop Cloth [top 0.8, hem 7.8, neck N::Strap] Stretch BRIGHT INK [Solid Panel] F ["metro" "kuro" "sport"] 0.1 0.05 0.0 14.0;
    camisole "camisole" InnerTop Cloth [top 1.0, hem 13.5, neck N::Strap] Silk PASTEL WHITES [Solid] F ["crown" "metro" "rich" "soft"] 0.4 0.1 0.0 22.0;
    chemise "linen chemise" InnerTop Cloth [top 0.5, hem 13.5, sleeve 5.0, neck N::Square] Linen WHITES SANDS [Solid] F ["hearth" "grau" "crown" "ossu"] 0.3 0.15 0.0 10.0;
    juban "juban" InnerTop Cloth [top 0.3, hem 13.0, sleeve 7.0, neck N::Wrap, front Fr::Wrap] Cotton WHITES SNOW [Solid] Any ["yuki"] 0.5 0.2 0.0 14.0;
    chestwrap "chest wrap" InnerTop Cloth [top 2.0, hem 8.5, neck N::Strap] Linen SANDS WHITES [Ribs] Any ["ossu" "salt" "kuro" "poor"] 0.0 0.1 0.0 4.0;
    mockneck "sleeveless mock-neck" InnerTop Cloth [top 0.0, hem 13.5, neck N::Turtle] Stretch INK EARTH [Solid] Any ["hearth" "salt" "explorer" "maker" "metro"] 0.3 0.2 0.0 14.0;
    turtleneck "thin turtleneck" InnerTop Cloth [top 0.0, hem 13.5, sleeve 17.5, neck N::Turtle] Stretch INK WHITES [Solid] Any ["kuro" "metro" "yuki" "scholar"] 0.5 0.3 0.0 18.0;
    // ---- inner bottoms ----------------------------------------------------
    briefs "briefs" InnerBottom Cloth [top 14.5, hem 20.0, legs 1.2] Cotton PASTEL WHITES [Solid StripeH Dots] F ["metro" "crown" "hearth" "kuro"] 0.2 0.05 0.0 5.0;
    boyshorts "boy shorts" InnerBottom Cloth [top 14.0, hem 20.0, legs 2.4] Stretch BRIGHT INK [Solid StripeH] F ["metro" "kuro" "sport"] 0.1 0.05 0.0 7.0;
    boxers "boxers" InnerBottom Cloth [top 13.5, hem 20.0, legs 5.0] Cotton DENIMS WHITES [Solid Check StripeV] M ["metro" "crown" "deep" "hearth"] 0.1 0.1 0.0 6.0;
    braies "linen braies" InnerBottom Cloth [top 13.0, hem 20.0, legs 6.0] Linen WHITES SANDS [Solid] Any ["grau" "hearth" "ossu" "salt" "yuki" "poor"] 0.1 0.15 0.0 4.0;
    // ---- outer tops -------------------------------------------------------
    alexshirt "tied tunic shirt" OuterTop Cloth [top 0.0, hem 13.0, sleeve 13.0, ease 0.04, neck N::Cowl, extra X::Sash] Cotton OLIVE INK [Yoke] F ["hearth" "salt" "explorer" "maker"] 0.3 0.3 0.0 26.0;
    tshirt "t-shirt" OuterTop Cloth [top 0.2, hem 13.8, sleeve 6.0, ease 0.55, neck N::Crew] Cotton BRIGHT WHITES [Solid StripeH Panel Dots] Any ["metro" "kuro" "salt" "deep" "young"] 0.1 0.2 0.0 12.0;
    croptop "cropped tee" OuterTop Cloth [top 0.3, hem 10.0, sleeve 4.5, ease 0.35, neck N::Scoop] Cotton PASTEL WHITES [Solid StripeH] F ["metro" "kuro" "young" "extra"] 0.1 0.1 0.0 15.0;
    blouse "blouse" OuterTop Cloth [top 0.0, hem 13.0, sleeve 16.0, ease 0.45, neck N::Collar, front Fr::Buttons, extra X::Bow] Silk PASTEL WHITES [Solid Dots Floral] F ["crown" "metro" "office" "soft" "rich"] 0.65 0.25 0.0 38.0;
    shirt "button shirt" OuterTop Cloth [top 0.0, hem 13.8, sleeve 17.5, ease 0.5, neck N::Collar, front Fr::Buttons] Cotton WHITES DENIMS [Solid StripeV Check] Any ["crown" "metro" "office" "shop"] 0.6 0.25 0.0 28.0;
    plaid "flannel shirt" OuterTop Cloth [top 0.0, hem 14.0, sleeve 15.0, ease 0.5, neck N::Collar, front Fr::Buttons] Wool RUSTIC INK [Plaid] Any ["hearth" "deep" "farmer" "maker"] 0.25 0.45 0.0 22.0;
    henley "henley" OuterTop Cloth [top 0.1, hem 13.8, sleeve 14.0, ease 0.4, neck N::Crew, front Fr::Laces] Cotton EARTH WHITES [Solid Yoke] Any ["hearth" "deep" "salt" "miner"] 0.2 0.35 0.0 18.0;
    sweater "cable sweater" OuterTop Cloth [top 0.0, hem 14.0, sleeve 18.0, ease 0.7, neck N::High] Knit SNOW WHITES [Ribs StripeH Chevron] Any ["yuki" "metro" "hearth" "salt" "soft"] 0.35 0.75 0.0 42.0;
    hoodie "hoodie" OuterTop Cloth [top 0.0, hem 14.4, sleeve 18.0, ease 0.8, neck N::Crew, front Fr::Zip, extra X::Hood] Cotton INK BRIGHT [Solid Panel] Any ["metro" "kuro" "young" "thug" "salt"] 0.05 0.55 0.0 34.0;
    techtop "seam-welded top" OuterTop Cloth [top 0.0, hem 13.0, sleeve 17.5, ease 0.1, neck N::High, front Fr::Zip] Synthetic INK NEON [Circuit Panel] Any ["kuro" "tech"] 0.4 0.35 0.05 64.0;
    meshcrop "mesh crop" OuterTop Cloth [top 0.0, hem 9.0, sleeve 17.0, ease 0.2, neck N::High] Synthetic INK NEON [StripeH Circuit] F ["kuro" "extra" "night"] 0.1 0.1 0.0 40.0;
    tunic "belted tunic" OuterTop Cloth [top 0.1, hem 14.0, sleeve 13.0, skirt 5.0, flare 0.35, ease 0.55, neck N::Vee, front Fr::Laces, extra X::Belt] Wool EARTH RUSTIC [Solid Yoke Panel] Any ["grau" "hearth" "ossu" "guard"] 0.3 0.5 0.0 24.0;
    gambeson "gambeson" OuterTop Cloth [top 0.0, hem 14.0, sleeve 16.0, skirt 4.0, flare 0.2, ease 0.6, neck N::High, front Fr::Laces, extra X::Belt] Canvas ROYAL EARTH [Quilt] Any ["grau" "guard" "soldier"] 0.3 0.7 0.35 70.0;
    hauberk "mail hauberk" OuterTop Cloth [top 0.0, hem 14.0, sleeve 10.0, skirt 5.0, flare 0.15, ease 0.5, neck N::High, extra X::Belt] Mail METAL METAL [Ribs] Any ["grau" "soldier" "guard"] 0.3 0.3 0.6 240.0;
    breastplate "plate cuirass" OuterTop Cloth [top 0.0, hem 13.0, sleeve 16.0, ease 0.3, neck N::High, extra X::Pads] Plate METAL ROYAL [Panel] Any ["grau" "crown" "soldier" "noble"] 0.6 0.3 0.85 620.0;
    corsettop "laced bodice" OuterTop Cloth [top 1.0, hem 13.5, sleeve 5.0, ease 0.0, neck N::Square, front Fr::Laces] Silk ROYAL WHITES [Brocade Panel] F ["crown" "grau" "tavern" "rich"] 0.7 0.3 0.0 60.0;
    kimono "kimono" OuterTop Cloth [top 0.0, hem 13.0, sleeve 17.0, skirt 22.0, flare 0.12, ease 0.6, neck N::Wrap, front Fr::Wrap, extra X::Obi] Silk SNOW WHITES [Floral Solid Chevron] Any ["yuki" "shrine" "rich"] 0.8 0.5 0.0 160.0;
    haori "haori top" OuterTop Cloth [top 0.0, hem 13.5, sleeve 14.0, skirt 6.0, flare 0.25, ease 0.7, neck N::Wrap, front Fr::Wrap, extra X::Obi] Cotton SNOW INK [Solid StripeV Check] Any ["yuki" "shop" "maker"] 0.45 0.45 0.0 48.0;
    robe "votive robe" OuterTop Cloth [top 0.0, hem 13.0, sleeve 17.5, skirt 23.0, flare 0.45, ease 0.8, neck N::Vee, front Fr::Tabard, extra X::Belt] Linen SANDS ROYAL [Panel Brocade] Any ["ossu" "priest" "grau" "scholar"] 0.75 0.4 0.0 54.0;
    wrapdress "wrapped sheath" OuterTop Cloth [top 1.0, hem 13.0, skirt 17.0, flare 0.15, ease 0.15, neck N::Strap, extra X::Pendant] Linen SANDS SANDS [Solid Chevron] F ["ossu" "rich"] 0.6 0.1 0.0 40.0;
    sundress "sundress" OuterTop Cloth [top 0.8, hem 12.5, sleeve 2.5, skirt 12.0, flare 0.75, ease 0.2, neck N::Square] Cotton PASTEL WHITES [Floral Dots Solid Check] F ["hearth" "metro" "crown" "soft"] 0.45 0.1 0.0 36.0;
    gown "evening gown" OuterTop Cloth [top 1.4, hem 13.0, sleeve 6.0, skirt 23.0, flare 0.65, ease 0.05, neck N::Square, extra X::Pendant] Silk ROYAL WHITES [Brocade Solid] F ["crown" "noble" "rich" "metro"] 1.0 0.25 0.0 340.0;
    maiddress "service dress" OuterTop Cloth [top 0.0, hem 12.5, sleeve 7.0, skirt 14.0, flare 0.7, ease 0.2, neck N::Collar, front Fr::Buttons, extra X::Apron] Cotton INK WHITES [Solid] F ["crown" "servant" "tavern" "inn"] 0.55 0.3 0.0 32.0;
    scrubs "scrubs" OuterTop Cloth [top 0.2, hem 14.4, sleeve 7.0, ease 0.8, neck N::Vee] Cotton PASTEL WHITES [Solid] Any ["metro" "kuro" "medic"] 0.3 0.25 0.0 24.0;
    chefcoat "chef's whites" OuterTop Cloth [top 0.0, hem 14.0, sleeve 14.0, ease 0.5, neck N::High, front Fr::Double, extra X::Apron] Cotton WHITES INK [Solid] Any ["cook" "baker" "metro" "crown"] 0.5 0.35 0.0 30.0;
    apronshirt "shirt and work apron" OuterTop Cloth [top 0.0, hem 13.5, sleeve 10.0, ease 0.45, neck N::Collar, front Fr::Bib, extra X::Apron] Linen WHITES HIDES [Solid] Any ["smith" "butcher" "baker" "maker" "hearth" "grau" "deep"] 0.25 0.35 0.1 30.0;
    raggedtop "scavenged top" OuterTop Cloth [top 0.4, hem 12.5, sleeve 5.0, ease 0.6, neck N::Scoop, extra X::Scarf] Canvas EARTH INK [Panel Solid] Any ["salt" "poor" "thug" "outcast"] 0.0 0.3 0.05 5.0;
    vest "waistcoat and shirt" OuterTop Cloth [top 0.0, hem 13.0, sleeve 17.0, ease 0.2, neck N::Collar, front Fr::Buttons, extra X::Tie] Wool ROYAL WHITES [Panel] Any ["crown" "banker" "tavern" "office" "rich"] 0.85 0.4 0.0 84.0;
    uniform "constable's tunic" OuterTop Cloth [top 0.0, hem 14.2, sleeve 17.5, ease 0.25, neck N::Collar, front Fr::Double, extra X::Belt] Wool CONSTABLE METAL [Solid] Any ["watch1" "watch2"] 0.7 0.5 0.15 66.0;
    paperstock "stock smock" OuterTop Cloth [top 0.4, hem 13.0, sleeve 4.0, skirt 8.0, flare 0.1, ease 0.8, neck N::Crew, extra X::Tag] Synthetic HARVEST INK [Hazard] Any ["stock"] 0.0 0.1 0.0 0.5;
    // ---- outer bottoms ----------------------------------------------------
    trousers "work trousers" OuterBottom Cloth [top 11.5, hem 20.0, legs 24.0, ease 0.35] Canvas EARTH EARTH [Solid Panel] Any ["hearth" "salt" "deep" "maker" "farmer" "explorer"] 0.25 0.45 0.0 20.0;
    jeans "jeans" OuterBottom Cloth [top 13.0, hem 20.0, legs 25.0, ease 0.2] Denim DENIMS DENIMS [Solid] Any ["metro" "hearth" "salt" "young" "maker"] 0.2 0.4 0.0 32.0;
    yoga "yoga pants" OuterBottom Cloth [top 11.0, hem 20.0, legs 24.5, ease 0.0] Stretch LEGGING BRIGHT [Solid Panel] F ["metro" "kuro" "sport" "preppy" "young"] 0.1 0.3 0.0 38.0;
    shorts "shorts" OuterBottom Cloth [top 12.5, hem 20.0, legs 7.0, ease 0.35] Denim DENIMS EARTH [Solid] Any ["metro" "salt" "young" "hearth"] 0.1 0.1 0.0 18.0;
    pleated "pleated skirt" OuterBottom Cloth [top 12.0, hem 14.0, skirt 9.0, flare 0.75, ease 0.1] Wool ROYAL WHITES [Plaid Solid] F ["metro" "kuro" "preppy" "scholar"] 0.45 0.2 0.0 30.0;
    longskirt "long skirt" OuterBottom Cloth [top 11.5, hem 14.0, skirt 21.0, flare 0.55, ease 0.1] Wool RUSTIC EARTH [Solid Panel Floral] F ["hearth" "grau" "crown" "soft" "farmer"] 0.45 0.45 0.0 26.0;
    pencil "pencil skirt" OuterBottom Cloth [top 11.5, hem 14.0, skirt 12.5, flare 0.0, ease 0.0] Wool INK INK [Solid] F ["metro" "office" "banker" "crown"] 0.8 0.3 0.0 46.0;
    slacks "pressed slacks" OuterBottom Cloth [top 12.0, hem 20.0, legs 25.5, ease 0.3] Wool INK INK [Solid StripeV] Any ["crown" "metro" "office" "banker" "guard" "police" "rich"] 0.85 0.4 0.0 58.0;
    overalls "overalls" OuterBottom Cloth [top 3.2, hem 20.0, legs 24.5, ease 0.45, front Fr::Bib, extra X::Suspenders] Denim DENIMS EARTH [Solid] Any ["hearth" "farmer" "deep" "miner" "maker"] 0.1 0.5 0.0 34.0;
    cargo "cargo pants" OuterBottom Cloth [top 12.0, hem 20.0, legs 25.0, ease 0.6, extra X::Belt] Canvas INK NEON [Solid Camo] Any ["kuro" "salt" "thug" "explorer" "soldier" "deep"] 0.1 0.45 0.05 44.0;
    techpants "shock-weave pants" OuterBottom Cloth [top 12.0, hem 20.0, legs 25.0, ease 0.25, extra X::Cables] Synthetic INK NEON [Circuit Panel] Any ["kuro" "tech" "night"] 0.35 0.35 0.1 78.0;
    hose "woollen hose" OuterBottom Cloth [top 12.5, hem 20.0, legs 25.5, ease 0.0] Wool ROYAL EARTH [Solid Panel] Any ["grau" "crown"] 0.45 0.45 0.0 18.0;
    breeches "breeches" OuterBottom Cloth [top 12.0, hem 20.0, legs 14.5, ease 0.75, extra X::Belt] Leather HIDES EARTH [Solid] Any ["grau" "crown" "salt" "deep" "explorer"] 0.45 0.45 0.1 36.0;
    greaves "plate greaves" OuterBottom Cloth [top 13.0, hem 20.0, legs 25.0, ease 0.35, extra X::Belt] Plate METAL METAL [Panel] Any ["grau" "soldier" "noble"] 0.5 0.3 0.8 420.0;
    hakama "hakama" OuterBottom Cloth [top 11.0, hem 14.0, skirt 23.0, flare 0.45, ease 0.2, extra X::Obi] Cotton SNOW INK [Solid] Any ["yuki" "shrine" "guard"] 0.75 0.45 0.0 62.0;
    shendyt "wrapped kilt" OuterBottom Cloth [top 13.0, hem 14.5, skirt 10.0, flare 0.25, ease 0.1, extra X::Belt] Linen SANDS SANDS [Solid Chevron] Any ["ossu"] 0.45 0.1 0.0 20.0;
    scrubpants "scrub trousers" OuterBottom Cloth [top 13.0, hem 20.0, legs 24.5, ease 0.7] Cotton PASTEL WHITES [Solid] Any ["medic" "metro" "kuro"] 0.3 0.3 0.0 20.0;
    ragpants "patched trousers" OuterBottom Cloth [top 13.0, hem 20.0, legs 20.0, ease 0.6] Canvas EARTH INK [Panel] Any ["poor" "salt" "outcast" "thug" "beggar"] 0.0 0.35 0.0 4.0;
    // ---- socks ------------------------------------------------------------
    socks "socks" FeetInner Cloth [legs 22.0] Cotton WHITES INK [Solid StripeH] Any ["metro" "hearth" "crown" "deep" "salt" "poor"] 0.2 0.2 0.0 3.0;
    kneesocks "knee socks" FeetInner Cloth [legs 13.5] Knit WHITES ROYAL [Solid StripeH] Any ["metro" "kuro" "crown" "preppy" "grau" "hearth"] 0.4 0.35 0.0 7.0;
    stockings "thigh stockings" FeetInner Cloth [legs 6.0] Stretch INK WHITES [Solid StripeH] F ["kuro" "crown" "metro" "extra" "rich"] 0.5 0.35 0.0 14.0;
    leggings "leggings" FeetInner Cloth [legs 0.5] Stretch LEGGING BRIGHT [Solid] F ["yuki" "metro" "sport" "grau"] 0.2 0.45 0.0 16.0;
    tabi "tabi" FeetInner Cloth [legs 21.5] Cotton WHITES INK [Solid] Any ["yuki" "shrine"] 0.6 0.2 0.0 6.0;
    footwraps "foot wraps" FeetInner Cloth [legs 18.0] Linen SANDS WHITES [Ribs] Any ["ossu" "salt" "poor" "grau"] 0.0 0.25 0.0 1.0;
    // ---- shoes ------------------------------------------------------------
    workboots "work boots" FeetOuter Boot [legs 19.5] Leather HIDES INK [Solid] Any ["hearth" "deep" "salt" "maker" "farmer" "miner" "explorer"] 0.2 0.5 0.1 40.0;
    slateboots "slate boots" FeetOuter TallBoot [legs 19.8] Leather INK INK [Solid] Any ["hearth" "salt" "explorer" "grau" "maker"] 0.3 0.5 0.1 46.0;
    ridingboots "riding boots" FeetOuter TallBoot [legs 13.8] Leather HIDES INK [Solid] Any ["crown" "grau" "noble" "guard" "soldier"] 0.7 0.5 0.15 90.0;
    sneakers "sneakers" FeetOuter Sneaker [legs 23.0] Canvas BRIGHT WHITES [Panel] Any ["metro" "kuro" "young" "sport" "preppy"] 0.1 0.25 0.0 48.0;
    loafers "loafers" FeetOuter Flat [legs 24.5] Leather HIDES INK [Solid] Any ["metro" "crown" "office" "scholar" "shop"] 0.8 0.2 0.0 62.0;
    pumps "low heels" FeetOuter Heel [legs 24.8] Leather INK ROYAL [Solid] F ["crown" "metro" "office" "rich" "night"] 0.9 0.1 0.0 80.0;
    sandals "sandals" FeetOuter Sandal [legs 24.5] Leather HIDES SANDS [Solid] Any ["ossu" "salt" "hearth" "poor"] 0.15 0.0 0.0 9.0;
    geta "geta" FeetOuter Clog [legs 24.8] Leather HIDES SNOW [Solid] Any ["yuki" "shrine"] 0.6 0.1 0.0 18.0;
    neonboots "grav boots" FeetOuter TallBoot [legs 16.0] Rubber INK NEON [Circuit Panel] Any ["kuro" "tech" "night" "thug"] 0.2 0.45 0.15 120.0;
    furboots "fur boots" FeetOuter TallBoot [legs 17.5] Fur HIDES WHITES [Solid] Any ["yuki" "deep"] 0.3 0.9 0.05 52.0;
    sabatons "sabatons" FeetOuter Sabaton [legs 17.0] Plate METAL METAL [Panel] Any ["grau" "soldier" "noble"] 0.5 0.3 0.7 260.0;
    wrappedshoes "split-sole shoes" FeetOuter Flat [legs 23.0] Canvas EARTH INK [Panel] Any ["poor" "beggar" "outcast" "salt" "grau"] 0.0 0.15 0.0 2.0;
    // ---- jackets ----------------------------------------------------------
    denimjacket "denim jacket" Jacket Cloth [top 0.0, hem 12.0, sleeve 17.5, ease 0.6, neck N::Collar, front Fr::Open] Denim DENIMS EARTH [Yoke] Any ["metro" "young" "hearth"] 0.2 0.5 0.0 60.0;
    leatherjacket "leather jacket" Jacket Cloth [top 0.0, hem 12.5, sleeve 18.0, ease 0.45, neck N::Collar, front Fr::Open] Leather INK HIDES [Panel] Any ["metro" "kuro" "thug" "salt" "night"] 0.25 0.6 0.2 140.0;
    suitjacket "suit jacket" Jacket Cloth [top 0.0, hem 14.5, sleeve 18.0, ease 0.35, neck N::Collar, front Fr::Open] Wool INK ROYAL [Solid StripeV] Any ["crown" "metro" "banker" "office" "noble" "rich" "leader"] 1.0 0.5 0.0 220.0;
    longcoat "long coat" Jacket Cloth [top 0.0, hem 13.0, sleeve 18.5, skirt 17.0, flare 0.35, ease 0.5, neck N::Collar, front Fr::Open, extra X::Belt] Wool EARTH INK [Solid] Any ["crown" "metro" "grau" "yuki" "explorer" "detective"] 0.65 0.85 0.1 150.0;
    labcoat "lab coat" Jacket Cloth [top 0.0, hem 13.0, sleeve 18.0, skirt 13.0, flare 0.2, ease 0.5, neck N::Collar, front Fr::Open] Cotton WHITES WHITES [Solid] Any ["medic" "scholar" "tech"] 0.6 0.4 0.0 54.0;
    techcoat "light-piped coat" Jacket Cloth [top 0.0, hem 13.0, sleeve 18.0, skirt 14.0, flare 0.3, ease 0.7, neck N::High, front Fr::Open, extra X::Cables] Synthetic INK NEON [Circuit] Any ["kuro" "tech" "rich" "night"] 0.5 0.65 0.15 210.0;
    winterhaori "quilted haori" Jacket Cloth [top 0.0, hem 13.0, sleeve 16.0, skirt 9.0, flare 0.3, ease 0.8, neck N::Wrap, front Fr::Open] Wool SNOW WHITES [Floral Quilt Solid] Any ["yuki" "rich"] 0.7 0.9 0.0 130.0;
    parka "fur parka" Jacket Cloth [top 0.0, hem 15.0, sleeve 18.5, ease 0.9, neck N::High, front Fr::Zip, extra X::Hood] Fur EARTH WHITES [Solid] Any ["yuki" "deep" "explorer"] 0.15 1.0 0.1 120.0;
    cloak "travelling cloak" Jacket Cloth [top 0.0, hem 3.0, extra X::Cape, neck N::High] Wool ROYAL EARTH [Solid Panel] Any ["grau" "ossu" "explorer" "priest" "noble"] 0.55 0.75 0.05 75.0;
    // ---- hats -------------------------------------------------------------
    strawhat "straw hat" Hat Straw [ease 0.0] Straw SANDS RUSTIC [Solid] Any ["hearth" "farmer" "yuki"] 0.1 0.1 0.0 10.0;
    ballcap "cap" Hat Cap [ease 0.0] Cotton BRIGHT WHITES [Panel] Any ["metro" "young" "deep" "sport" "shop"] 0.05 0.1 0.0 14.0;
    beanie "beanie" Hat Beanie [ease 0.0] Knit SNOW WHITES [Ribs] Any ["yuki" "metro" "salt" "kuro"] 0.1 0.6 0.0 12.0;
    tophat "top hat" Hat TopHat [ease 0.0] Silk INK ROYAL [Solid] Any ["crown" "banker" "noble" "rich"] 1.0 0.3 0.0 95.0;
    fedora "fedora" Hat Fedora [ease 0.0] Wool EARTH INK [Solid] Any ["crown" "metro" "detective" "musician"] 0.75 0.3 0.0 48.0;
    kettlehelm "kettle helm" Hat Helmet [ease 0.0] Plate METAL METAL [Solid] Any ["watch4" "levy4"] 0.3 0.2 0.6 110.0;
    hardhat "lamp helmet" Hat Hard [ease 0.0] Plate BRIGHT METAL [Solid] Any ["deep" "miner" "builder"] 0.1 0.1 0.5 36.0;
    kabuto "kabuto" Hat Kabuto [ease 0.0] Plate SNOW METAL [Solid] Any ["yuki"] 0.6 0.3 0.65 300.0;
    beret "beret" Hat Beret [ease 0.0] Wool ROYAL INK [Solid] Any ["crown" "artist" "scholar" "metro"] 0.55 0.3 0.0 26.0;
    bonnet "bonnet" Hat Bonnet [ease 0.0] Cotton WHITES PASTEL [Solid] F ["hearth" "crown" "servant"] 0.4 0.3 0.0 12.0;
    circlet "circlet" Hat Crown [ease 0.0] Plate METAL BRIGHT [Solid] Any ["noble" "leader" "ossu" "grau"] 1.0 0.0 0.0 800.0;
    headset "neural headset" Hat Headset [ease 0.0] Synthetic INK NEON [Solid] Any ["kuro" "tech"] 0.2 0.0 0.0 130.0;
    coif "coif" Hat Coif [ease 0.0] Linen WHITES EARTH [Solid] Any ["grau" "priest" "servant"] 0.35 0.4 0.0 6.0;
    // ---- faces ------------------------------------------------------------
    glasses "glasses" Face Glasses [ease 0.0] Synthetic INK HIDES [Solid] Any ["metro" "scholar" "office" "crown" "hearth"] 0.5 0.0 0.0 30.0;
    roundspecs "round spectacles" Face Round [ease 0.0] Plate METAL METAL [Solid] Any ["crown" "scholar" "grau" "yuki" "maker"] 0.6 0.0 0.0 34.0;
    shades "sunglasses" Face Shades [ease 0.0] Synthetic INK NEON [Solid] Any ["metro" "kuro" "thug" "extra" "rich"] 0.3 0.0 0.0 28.0;
    goggles "goggles" Face Goggles [ease 0.0] Leather HIDES METAL [Solid] Any ["deep" "maker" "salt" "tech" "miner"] 0.05 0.05 0.1 26.0;
    monocle "monocle" Face Monocle [ease 0.0] Plate METAL METAL [Solid] Any ["crown" "banker" "noble"] 0.95 0.0 0.0 70.0;
    eyepatch "eyepatch" Face Patch [ease 0.0] Leather INK HIDES [Solid] Any ["salt" "thug" "soldier"] 0.1 0.0 0.0 5.0;
    visor "optic visor" Face Visor [ease 0.0] Synthetic INK NEON [Solid] Any ["kuro" "tech" "police"] 0.2 0.0 0.1 150.0;
    bandana "bandana" Face Bandana [ease 0.0] Cotton RUSTIC WHITES [Solid Dots] Any ["thug" "salt" "deep"] 0.0 0.2 0.0 4.0;
    respirator "respirator" Face Respirator [ease 0.0] Rubber INK METAL [Solid] Any ["deep" "salt" "kuro" "miner"] 0.0 0.1 0.1 45.0;
    clothmask "cloth mask" Face Mask [ease 0.0] Cotton WHITES INK [Solid] Any ["medic" "kuro" "yuki"] 0.2 0.1 0.0 3.0;
    makeup "face paint" Face Makeup [ease 0.0] Synthetic ROYAL BRIGHT [Solid] Any ["ossu" "crown" "kuro" "metro" "yuki" "extra" "soft"] 0.5 0.0 0.0 16.0;
    // ---- waist, hands, neck, back -----------------------------------------
    leatherbelt "leather belt" Waist Cloth [extra X::Belt] Leather HIDES METAL [Solid] Any ["hearth" "metro" "crown" "deep" "salt" "grau"] 0.3 0.0 0.0 12.0;
    toolbelt "tool belt" Waist Cloth [extra X::Belt] Leather HIDES METAL [Panel] Any ["maker" "builder" "miner" "smith"] 0.05 0.0 0.0 30.0;
    workgloves "work gloves" Hands Glove [sleeve 16.5] Leather HIDES INK [Solid] Any ["farmer" "miner" "builder" "smith" "maker"] 0.05 0.4 0.1 12.0;
    silkgloves "long gloves" Hands Glove [sleeve 10.0] Silk WHITES INK [Solid] F ["noble" "rich" "crown"] 0.95 0.2 0.0 40.0;
    gauntlets "gauntlets" Hands Gauntlet [sleeve 13.0] Plate METAL METAL [Panel] Any ["soldier" "grau"] 0.4 0.2 0.7 140.0;
    handwraps "hand wraps" Hands Wraps [sleeve 14.0] Linen SANDS WHITES [Ribs] Any ["ossu" "thug" "salt" "kuro"] 0.0 0.1 0.05 3.0;
    scarf "scarf" Neck Cloth [extra X::Scarf] Knit SNOW RUSTIC [StripeH Plaid] Any ["yuki" "metro" "crown" "salt" "hearth"] 0.4 0.6 0.0 18.0;
    necktie "necktie" Neck Cloth [extra X::Tie] Silk ROYAL BRIGHT [Solid] Any ["banker" "office" "leader"] 0.95 0.05 0.0 28.0;
    pendant "pendant" Neck Cloth [extra X::Pendant] Plate METAL BRIGHT [Solid] Any ["rich" "priest" "ossu" "noble" "soft"] 0.7 0.0 0.0 120.0;
    backpack "canvas pack" Back Cloth [extra X::Pack] Canvas EARTH HIDES [Panel] Any ["explorer" "young" "salt" "deep"] 0.1 0.1 0.05 44.0;
    quiver "quiver" Back Cloth [extra X::Quiver] Leather HIDES RUSTIC [Solid] Any ["hunter" "grau"] 0.1 0.0 0.0 24.0;
    // ---- for the night, the bath and the graveside: nobody is dealt these, one has them (`life/attire.rs`)
    nightshirt "nightshirt" OuterTop Cloth [top 0.2, hem 13.5, sleeve 15.0, skirt 12.0, flare 0.30, ease 0.9, neck N::Collar, front Fr::Buttons] Cotton WHITES PASTEL [Solid StripeV] Any ["bed"] 0.05 0.3 0.0 12.0;
    nightgown "nightgown" OuterTop Cloth [top 0.4, hem 13.0, sleeve 8.0, skirt 18.0, flare 0.45, ease 0.6, neck N::Square, extra X::Bow] Cotton PASTEL WHITES [Solid Floral] F ["bed"] 0.1 0.25 0.0 18.0;
    dressinggown "dressing gown" Jacket Cloth [top 0.0, hem 13.0, sleeve 17.5, skirt 17.0, flare 0.25, ease 0.8, neck N::Wrap, front Fr::Open, extra X::Belt] Wool ROYAL RUSTIC [Solid Plaid] Any ["bed"] 0.1 0.6 0.0 38.0;
    towelwrap "bath towel" OuterTop Cloth [top 2.6, hem 13.0, skirt 9.0, flare 0.12, ease 0.35, neck N::Strap] Cotton WHITES PASTEL [Solid StripeH] Any ["bath"] 0.0 0.1 0.0 4.0;
    mourningcoat "mourning coat" Jacket Cloth [top 0.0, hem 13.0, sleeve 18.5, skirt 18.0, flare 0.25, ease 0.5, neck N::High, front Fr::Double] Wool INK INK [Solid] Any ["mourning"] 0.7 0.7 0.0 60.0;
    // ---- the watch of each people, and whoever puts fires out: dealt to them and to nobody else (`life/folk.rs`)
    wardencoat "warden's coat" OuterTop Cloth [top 0.0, hem 14.2, sleeve 16.0, skirt 5.0, flare 0.25, ease 0.5, neck N::Collar, front Fr::Laces, extra X::Belt] Wool WARDEN HIDES [Yoke] Any ["watch0"] 0.45 0.5 0.12 52.0;
    wardenhat "warden's hat" Hat WideBrim [ease 0.0] Wool WARDEN HIDES [Solid] Any ["watch0" "levy0"] 0.4 0.3 0.0 24.0;
    kepi "kepi" Hat Cap [ease 0.0] Wool CONSTABLE TOWN_GOLD [Panel] Any ["watch1" "levy1"] 0.7 0.2 0.05 30.0;
    peakedcap "peaked cap" Hat Cap [ease 0.0] Wool LACQUER METAL [Panel] Any ["watch2" "levy2"] 0.7 0.2 0.05 28.0;
    shellcoat "security shell" OuterTop Cloth [top 0.0, hem 13.6, sleeve 17.5, ease 0.35, neck N::High, front Fr::Zip, extra X::Pads] Synthetic SHELL SHELL_LIT [Circuit] Any ["watch3"] 0.5 0.4 0.3 140.0;
    shellhelm "security helmet" Hat Hard [ease 0.0] Synthetic SHELL SHELL_LIT [Solid] Any ["watch3" "levy3"] 0.4 0.2 0.45 90.0;
    towntabard "town tabard" OuterTop Cloth [top 0.0, hem 14.0, sleeve 16.0, skirt 9.0, flare 0.2, ease 0.55, neck N::High, front Fr::Tabard, extra X::Belt] Wool TOWN_RED TOWN_GOLD [Panel] Any ["watch4"] 0.55 0.5 0.3 70.0;
    watchhaori "watchman's surcoat" OuterTop Cloth [top 0.0, hem 13.5, sleeve 10.0, skirt 8.0, flare 0.2, ease 0.7, neck N::Wrap, front Fr::Wrap, extra X::Obi] Cotton INDIGO WHITES [Chevron] Any ["watch5"] 0.6 0.4 0.1 66.0;
    jingasa "lacquered war hat" Hat Straw [ease 0.0] Straw LACQUER TOWN_GOLD [Solid] Any ["watch5" "levy5"] 0.5 0.1 0.3 40.0;
    gatecoat "gate warden's coat" OuterTop Cloth [top 0.0, hem 14.0, sleeve 17.0, skirt 4.0, flare 0.15, ease 0.6, neck N::High, front Fr::Double, extra X::Pads] Leather PIT BRASSY [Panel] Any ["watch6"] 0.4 0.55 0.3 78.0;
    gatehelm "brass helm" Hat Hard [ease 0.0] Plate BRASSY METAL [Solid] Any ["watch6" "levy6"] 0.3 0.2 0.5 64.0;
    harbourcoat "harbour coat" OuterTop Cloth [top 0.0, hem 14.4, sleeve 18.0, skirt 6.0, flare 0.15, ease 0.5, neck N::High, front Fr::Double] Wool HARBOUR WHITES [Solid] Any ["watch7"] 0.55 0.6 0.1 58.0;
    watchcap "watch cap" Hat Beanie [ease 0.0] Knit SIGNAL WHITES [Ribs] Any ["watch7" "levy7"] 0.2 0.6 0.0 12.0;
    corselet "linen corselet" OuterTop Cloth [top 0.2, hem 13.5, sleeve 4.0, skirt 10.0, flare 0.15, ease 0.3, neck N::Square, extra X::Belt] Linen LINEN TEAL [Chevron] Any ["watch8"] 0.5 0.15 0.25 60.0;
    headcloth "striped headcloth" Hat Coif [ease 0.0] Linen TEAL LINEN [StripeV] Any ["watch8" "levy8"] 0.5 0.1 0.0 14.0;
    firecoat "fire coat" OuterTop Cloth [top 0.0, hem 14.4, sleeve 18.0, skirt 7.0, flare 0.2, ease 0.75, neck N::High, front Fr::Double, extra X::Belt] Canvas FIRE BRASSY [Yoke] Any ["fire"] 0.35 0.6 0.2 60.0;
    firehelm "fire helmet" Hat Hard [ease 0.0] Plate FIRE BRASSY [Solid] Any ["fire"] 0.3 0.2 0.5 58.0;
    // ---- what the works sends its nandroids out in (`gown`): nobody is dealt these either
    nanuniform "nandroid's uniform" OuterTop Cloth [top 0.0, hem 11.2, sleeve 19.0, skirt 20.8, flare 0.44, ease 0.0, neck N::High, front Fr::Pinny, extra X::Pinafore] Canvas HOUSE STARCH [Solid] F ["nandroid"] 0.75 0.4 0.0 46.0;
    lobecap "starched headpiece" Hat Lobes [ease 0.0] Cotton STARCH STARCH [Solid] F ["nandroid"] 0.7 0.05 0.0 9.0;
    courtshoes "heeled shoes" FeetOuter Court [legs 21.0] Leather COURT INK [Solid] F ["nandroid"] 0.8 0.2 0.0 38.0;
    librarygown "librarian's gown" OuterTop Cloth [top 0.0, hem 11.2, sleeve 19.0, skirt 21.8, flare 0.36, ease 0.0, neck N::High, front Fr::Reading, extra X::Reading] Canvas READING BLOUSE [Solid] F ["nandroid"] 0.8 0.45 0.0 52.0;
    wardgown "ward sister's gown" OuterTop Cloth [top 0.0, hem 11.2, sleeve 8.0, skirt 19.8, flare 0.38, ease 0.0, neck N::High, front Fr::Ward, extra X::Ward] Canvas WARDS STARCH [Solid] F ["nandroid"] 0.75 0.35 0.0 48.0;
    foldedcap "folded cap" Hat Folded [ease 0.0] Cotton STARCH STARCH [Solid] F ["nandroid"] 0.7 0.05 0.0 8.0;
    dutytrousers "duty trousers" OuterBottom Cloth [top 11.5, hem 20.0, legs 24.0, ease 0.3] Wool DUTY DUTY [Solid] Any ["watch0" "watch1" "watch2" "watch3" "watch4" "watch5" "watch6" "watch7" "watch8" "fire"] 0.5 0.45 0.08 30.0;
    // ---- made out of somebody, in the great works: nobody is dealt these. (Here is only the leather that goes under them; what one sees of whoever it was is hung on it: `droid::wrought::worn_at`.) What one of them keeps off goes by whose it was (`life::wrought`)
    backplate "shellback" Jacket Cloth [top 0.0, hem 12.5, ease 0.35, neck N::High] Leather HIDES METAL [Solid] Any ["wrought"] 0.3 0.05 0.70 4.0;
    shinplates "shin plates" FeetOuter TallBoot [legs 14.0] Leather HIDES METAL [Solid] Any ["wrought"] 0.2 0.3 0.60 4.0;
    armplates "forearm plates" Hands Gauntlet [sleeve 11.0] Leather HIDES METAL [Solid] Any ["wrought"] 0.2 0.1 0.50 4.0;
    hindsight "hindsight" Hat Coif [ease 0.0] Leather HIDES HIDES [Solid] Any ["wrought"] 0.3 0.3 0.50 12.0;
    // ---- what is worn in a nest: one length for everybody, to the knee, and high at the neck
    nestshift "shift of grown cloth" OuterTop Cloth [top 0.0, hem 13.0, sleeve 10.0, skirt 16.0, flare 0.30, ease 0.75, neck N::High, extra X::Tag] Linen GROWN INK [Solid] Any ["stock"] 0.0 0.40 0.0 0.5;
}

pub fn def(id: &str) -> Option<u16> {
    DEFS.iter().position(|d| d.id == id).map(|i| i as u16)
}

/// One physical piece of clothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Garment {
    pub def: u16,
    pub a: Rgb,
    pub b: Rgb,
    pub pat: Pattern,
    /// 1 new, 2 worn, 3 shabby, 4 torn, 5 rags
    pub quality: u8,
    pub seed: u32,
    /// Soaked-in blood, 0..1
    pub blood: f32,
    /// what has gone through it while somebody was in it: it stays there, whoever wears it next
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub torn: Vec<super::build::Mark>,
    /// the number on it, if it was made out of somebody (`life::wrought`)
    #[serde(default, skip_serializing_if = "has_none")]
    pub wrought: u32,
    /// whose tailors made it, if that is not whoever wears it: one of `civ`'s peoples, counted from one (`folk::cut::Custom`). It is written down when it changes hands, and so a
    /// coat out of the snow goes on being one in the desert
    #[serde(default, skip_serializing_if = "nobodys")]
    pub by: u8,
}
fn has_none(v: &u32) -> bool {
    *v == 0
}
fn nobodys(v: &u8) -> bool {
    *v == 0
}

impl Garment {
    pub fn def(&self) -> &'static Def {
        &DEFS[self.def as usize % DEFS.len()]
    }
    pub fn slot(&self) -> Slot {
        self.def().slot
    }
    pub fn make(def: u16, quality: u8, rng: &mut Rng) -> Garment {
        let d = &DEFS[def as usize];
        Garment {
            def,
            a: Rgb::hex(*rng.pick(d.a)),
            b: Rgb::hex(*rng.pick(d.b)),
            pat: *rng.pick(d.pats),
            quality: quality.clamp(1, 5),
            seed: rng.next_u64() as u32,
            blood: 0.0,
            torn: vec![],
            wrought: 0,
            by: 0,
        }
    }
    pub fn named(id: &str, a: u32, b: u32, pat: Pattern, quality: u8) -> Garment {
        Garment { def: def(id).expect("known garment"), a: Rgb::hex(a), b: Rgb::hex(b), pat, quality, seed: 7, blood: 0.0, torn: vec![], wrought: 0, by: 0 }
    }
    /// Changing hands costs one grade, down to rags.
    pub fn trade(&mut self) {
        self.quality = (self.quality + 1).min(5);
    }
    pub fn price(&self) -> f32 {
        self.def().price * [1.0, 0.78, 0.5, 0.26, 0.1][(self.quality.clamp(1, 5) - 1) as usize]
    }
    pub fn label(&self) -> String {
        let q = ["pristine", "worn", "shabby", "torn", "ragged"][(self.quality.clamp(1, 5) - 1) as usize];
        format!("{q} {}", self.def().name)
    }
}

/// What a person is wearing. The base garment is not a slot: it is part of the
/// underskin and is always present.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Outfit {
    pub items: Vec<Garment>,
    /// Slots temporarily hidden (hat off, jacket slung).
    pub off: Vec<Slot>,
    /// Which people it is worn after the manner of, counted from one (`folk::cut::Custom`; nought: nobody has said), and what they can afford to put on besides, 0 nothing .. 3 gold.
    /// (Nobody writes these down: whoever draws somebody is told, `Person::look`.)
    #[serde(default, skip_serializing_if = "nobodys")]
    pub custom: u8,
    #[serde(default, skip_serializing_if = "nobodys")]
    pub means: u8,
}

impl Outfit {
    pub fn get(&self, s: Slot) -> Option<&Garment> {
        if self.off.contains(&s) {
            return None;
        }
        self.items.iter().find(|g| g.slot() == s)
    }
    pub fn put(&mut self, g: Garment) -> Option<Garment> {
        let s = g.slot();
        let old = self.items.iter().position(|x| x.slot() == s).map(|i| self.items.remove(i));
        self.off.retain(|x| *x != s);
        self.items.push(g);
        old
    }
    pub fn take(&mut self, s: Slot) -> Option<Garment> {
        self.off.retain(|x| *x != s);
        self.items.iter().position(|x| x.slot() == s).map(|i| self.items.remove(i))
    }
    /// Something goes through what they have on to where `m` is: every garment that covers the place has its own share
    /// of it, and keeps it when it is taken off.
    pub fn tear(&mut self, m: &super::build::Mark) {
        use super::build::MarkKind;
        use super::paint::{cover, each, Part as On};
        // (what fire does to skin is a burn; what it does to cloth is a hole)
        let m = &super::build::Mark { kind: if m.kind == MarkKind::Burn { MarkKind::Scorch } else { m.kind }, ..*m };
        /// How many holes one piece of clothing can show before nobody counts them.
        const MOST: usize = 14;
        let part = super::build::PART_LIST[m.part as usize % super::build::PART_LIST.len()];
        let mut at = None;
        each(part, |t, _, _| if t.gx == m.x as i32 && t.row == m.y as i32 { at = Some(t) });
        for g in &mut self.items {
            let s = g.slot();
            if self.off.contains(&s) || !matches!(s, Slot::OuterTop | Slot::OuterBottom | Slot::Jacket | Slot::Hands | Slot::FeetOuter) {
                continue;
            }
            let mut add = |m: super::build::Mark| {
                if g.torn.iter().any(|q| (q.seed, q.part) == (m.seed, m.part)) {
                    return; // (told of it before)
                }
                if g.torn.len() >= MOST {
                    g.torn.remove(0);
                }
                g.torn.push(m);
            };
            if at.is_some_and(|t| cover(DEFS.get(g.def as usize).expect("a garment there is"), &t).is_some()) {
                add(*m);
            }
            // a leg has a skirt round it, and that is cut to a pattern of its own: it begins in the middle of the front
            // and goes round by way of their left, and has both legs side by side underneath
            let cut = &DEFS[g.def as usize % DEFS.len()].cut;
            if let (On::Leg(side), true) = (part, cut.skirt > 0.0) {
                let (r, right) = (m.x as f32 + 0.5, side > 0);
                let x = if r < 8.0 {
                    r * 0.8 + if right { -7.4 } else { 1.0 }
                } else if r < 17.0 {
                    if right { 0.0 } else { 9.0 + (r - 8.0) * 1.5 }
                } else if r < 25.0 {
                    32.0 + (r - 17.0) * 0.8 + if right { 1.0 } else { -7.4 }
                } else if right {
                    41.0 + (r - 25.0) * 1.5
                } else {
                    0.0
                };
                let y = (m.y as f32 * 0.98) as i16 + 3;
                if (y as f32) < cut.skirt {
                    add(super::build::Mark { part: 11, x: (x.round() as i32).rem_euclid(64) as i16, y, ..*m });
                }
            }
        }
    }
    pub fn warmth(&self) -> f32 {
        ALL_SLOTS.iter().filter_map(|s| self.get(*s)).map(|g| g.def().warm).sum()
    }
    /// 0 fully dressed .. 1 down to underclothes. Drives the shame engine.
    pub fn exposure(&self) -> f32 {
        let top = self.get(Slot::OuterTop).or(self.get(Slot::Jacket)).map(|g| g.def().cut);
        let long = top.is_some_and(|c| c.skirt > 6.0);
        let covered_top = top.is_some_and(|c| c.hem > 6.0 || c.extra == Extra::Cape);
        let covered_low = long || self.get(Slot::OuterBottom).is_some();
        let rags = self.items.iter().filter(|g| g.quality == 5 && !self.off.contains(&g.slot())).count() as f32 * 0.05;
        (if covered_top { 0.0 } else { 0.5 }) + (if covered_low { 0.0 } else { 0.5 }) + rags
    }
}

/// How strongly a wearer's tags pull them toward a garment.
pub fn affinity(d: &Def, tags: &[(&str, f32)]) -> f32 {
    tags.iter().filter(|(t, _)| d.tags.contains(t)).map(|(_, w)| w).sum()
}

/// All that anyone under eighteen is ever given to wear.
const PLAIN: &[&str] = &[
    "undershirt", "juban", "mockneck", "turtleneck", "braies", "tshirt", "shirt", "plaid", "henley", "sweater", "hoodie", "tunic", "kimono", "haori", "robe", "trousers", "jeans",
    "longskirt", "overalls", "hose", "breeches", "hakama", "slacks", "socks", "kneesocks", "tabi", "footwraps", "workboots", "sneakers", "loafers", "sandals", "geta", "furboots",
    "wrappedshoes", "denimjacket", "longcoat", "winterhaori", "parka", "cloak", "strawhat", "ballcap", "beanie", "bonnet", "coif", "glasses", "roundspecs", "scarf", "backpack",
    "paperstock", "leatherbelt",
];
impl Def {
    pub fn for_minors(&self) -> bool {
        PLAIN.contains(&self.id)
    }
    /// Kept for one occasion or one calling, and not dealt to anybody without it.
    pub fn private(&self) -> bool {
        self.tags.iter().any(|t| matches!(*t, "stock" | "bed" | "bath" | "mourning" | "fire" | "wrought") || t.starts_with("watch"))
    }
}

/// What is worn in the cities that nobody has found: undyed, or black, long, wrapped and tied, with a band in the colour of the
/// house. Nothing in it has ever had a button.
pub fn elder(male: bool, adult: bool, house: &str, fine: f32, cold: f32, rng: &mut Rng) -> Outfit {
    const BONE: u32 = 0xE9E2D0;
    const NIGHT: u32 = 0x1C1B22;
    let band = [0x4E8C7C, 0xC6A04A, 0x8A3F2C, 0x5A4E78, 0x3E6E9A][(crate::rng::hash_str(7, house) % 5) as usize];
    let mut o = dress(male, adult, &[("ossu", 1.0), ("grau", 0.5)], 0.4, 0.3, 0.2, rng);
    o.items.retain(|g| matches!(g.slot(), Slot::InnerTop | Slot::InnerBottom));
    let (cloth, other) = if rng.chance(0.45) { (NIGHT, BONE) } else { (BONE, NIGHT) };
    let mut v: Vec<(&str, u32, u32, Pattern)> = vec![("footwraps", BONE, BONE, Pattern::Ribs), ("sandals", 0x3A2A20, band, Pattern::Solid)];
    if !adult {
        v.extend([("tunic", cloth, band, Pattern::Yoke), ("hakama", other, band, Pattern::Solid)]);
    } else if rng.chance(0.6) {
        v.push(("robe", cloth, band, if fine > 0.6 { Pattern::Brocade } else { Pattern::Panel }));
    } else {
        v.extend([("haori", cloth, band, Pattern::StripeV), ("hakama", other, band, Pattern::Solid)]);
    }
    if adult && fine > 0.9 {
        v.push(("circlet", 0xC6A04A, band, Pattern::Solid));
    } else if rng.chance(0.55) {
        v.push(("coif", BONE, band, Pattern::Solid));
    }
    if rng.chance(0.15 + 0.7 * cold) {
        v.push(("cloak", NIGHT, band, Pattern::Solid));
    }
    for (id, a, b, pat) in v {
        let q = (2.7 - 1.5 * fine + rng.normal(0.0, 0.5)).round().clamp(1.0, 3.0) as u8;
        o.put(Garment { seed: rng.next_u64() as u32, ..Garment::named(id, a, b, pat, q) });
    }
    o
}

/// Is there something in this place that goes with their calling and with no other? (A smock is never dealt: it is put on them.)
fn called(slot: Slot, tags: &[(&str, f32)]) -> bool {
    DEFS.iter().any(|d| d.slot == slot && d.private() && !d.tags.contains(&"stock") && affinity(d, tags) > 0.0)
}

/// Dress someone from their tags. `wealth` 0..1 sets price range and condition.
pub fn dress(male: bool, adult: bool, tags: &[(&str, f32)], wealth: f32, formal: f32, cold: f32, rng: &mut Rng) -> Outfit {
    let mut out = Outfit::default();
    let choose = |slot: Slot, need: bool, out: &mut Outfit, rng: &mut Rng| {
        let budget = 8.0 + 520.0 * wealth.powf(2.2);
        // whoever has a calling with clothes of its own wears those, and no others
        let own = called(slot, tags);
        let w: Vec<f32> = DEFS
            .iter()
            .map(|d| {
                if d.slot != slot || (d.sex == Sex::F && male) || (d.sex == Sex::M && !male) || d.private() != own || d.tags.contains(&"stock") || (!adult && !d.for_minors()) {
                    return 0.0;
                }
                let a = affinity(d, tags);
                if a <= 0.0 {
                    return 0.0;
                }
                let afford = if d.price <= budget { 1.0 } else { (budget / d.price).powi(2) };
                let fit = (-((d.formal - formal) / 0.33).powi(2)).exp() + 0.06;
                let warm = (-((d.warm - cold) / 0.42).powi(2)).exp() + 0.12;
                // rich people do not wear poor people's clothes
                let snob = if wealth > 0.6 && d.price < 8.0 && slot != Slot::FeetInner { 0.1 } else { 1.0 };
                a * a * afford * fit * warm * snob
            })
            .collect();
        if w.iter().sum::<f32>() <= 1e-6 && !need {
            return;
        }
        let i = if w.iter().sum::<f32>() <= 1e-6 {
            // nothing matches the tags: fall back to anything wearable
            let any: Vec<f32> = DEFS
                .iter()
                .map(|d| if d.slot == slot && !((d.sex == Sex::F && male) || (d.sex == Sex::M && !male)) && !d.private() && (adult || d.for_minors()) { 1.0 / d.price } else { 0.0 })
                .collect();
            rng.weighted(&any)
        } else {
            rng.weighted(&w)
        };
        let q = (4.5 - 3.9 * wealth + rng.normal(0.0, 0.75)).round().clamp(1.0, 5.0) as u8;
        let q = if slot == Slot::InnerTop || slot == Slot::InnerBottom { q.min(3) } else { q };
        out.put(Garment::make(i as u16, q, rng));
    };
    choose(Slot::InnerTop, true, &mut out, rng);
    choose(Slot::InnerBottom, true, &mut out, rng);
    choose(Slot::OuterTop, true, &mut out, rng);
    let dressy = out.get(Slot::OuterTop).is_some_and(|g| g.def().cut.skirt > 9.0);
    if !dressy {
        choose(Slot::OuterBottom, true, &mut out, rng);
    }
    choose(Slot::FeetInner, true, &mut out, rng);
    choose(Slot::FeetOuter, true, &mut out, rng);
    if rng.chance(0.30) {
        choose(Slot::Face, false, &mut out, rng);
    }
    if rng.chance(0.25) || called(Slot::Hat, tags) {
        choose(Slot::Hat, false, &mut out, rng);
    }
    if rng.chance(0.12 + 0.75 * cold + if formal > 0.7 { 0.4 } else { 0.0 }) {
        choose(Slot::Jacket, false, &mut out, rng);
    }
    for (s, p) in [(Slot::Waist, 0.2), (Slot::Hands, 0.08 + 0.3 * cold), (Slot::Neck, 0.12 + 0.3 * cold), (Slot::Back, 0.05)] {
        if rng.chance(p) {
            choose(s, false, &mut out, rng);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everyone_gets_dressed() {
        let mut r = Rng::new(3);
        for c in ["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu"] {
            for i in 0..60 {
                let o = dress(i % 2 == 0, i % 5 != 0, &[(c, 1.0)], (i % 10) as f32 / 9.0, 0.4, 0.3, &mut r);
                assert!(i % 5 != 0 || o.items.iter().all(|g| g.def().for_minors()));
                assert!(o.exposure() < 0.45, "{c} {:?}", o.items.iter().map(|g| g.def().id).collect::<Vec<_>>());
                for s in [Slot::InnerTop, Slot::InnerBottom, Slot::OuterTop, Slot::FeetInner, Slot::FeetOuter] {
                    assert!(o.get(s).is_some(), "{c} {s:?}");
                }
            }
        }
    }
    #[test]
    fn trading_wears_clothes_down() {
        let mut g = Garment::named("jeans", 0x4A6A92, 0, Pattern::Solid, 1);
        let p = g.price();
        for _ in 0..9 {
            g.trade();
        }
        assert_eq!(g.quality, 5);
        assert!(g.price() < p);
    }
    #[test]
    fn ids_unique() {
        let mut v: Vec<_> = DEFS.iter().map(|d| d.id).collect();
        v.sort();
        let n = v.len();
        v.dedup();
        assert_eq!(n, v.len());
    }
}
