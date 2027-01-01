//! How each garment is made for a body that was born: its collar, its cuffs, how it fastens, what it is tied with, and what each of the peoples' own makers put on it.
//!
//! A `wardrobe::Def` says what a thing is, who wears it, what it covers and what it costs. [`sewn`] says the rest: a table by its name, and for whatever has no line in it what can be read
//! off its cut. So something new that is put into the wardrobe is worn at once, and looks plain until somebody gives it a line here.

use crate::body::wardrobe::*;

/// The people whose clothes something is cut after. (The first nine are those of `civ`; the last two have no towns: the ones nobody has found, and whoever lives with the woods.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Custom { #[default] None, Hearth, Crown, Metro, Kuro, Grau, Yuki, Deep, Salt, Ossu, Stock, Elder, Wild }
impl Custom {
    pub const ALL: [Custom; 13] = [Custom::None, Custom::Hearth, Custom::Crown, Custom::Metro, Custom::Kuro, Custom::Grau, Custom::Yuki, Custom::Deep, Custom::Salt, Custom::Ossu, Custom::Stock, Custom::Elder, Custom::Wild];
    /// As it is written down: nought, when nobody has said.
    pub fn of(n: u8) -> Custom {
        Custom::ALL.get(n as usize).copied().unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Shirt, Tee, Tank, Sweater, Tunic, Robe, Dress, Corset, Mail, Wrap }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nk { Crew, V, Scoop, Laced, Flaps, Collar, Stand, High, Turtle, Hood, Ruffle, Cross, Off, Torn, Strap, Square, Lace }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sl { Plain, Puff, Wide, Rolled }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fall { Straight, Tight, Wrap, Regular, Loose, Flared, Full, Pleated }
impl Fall {
    /// How many folds there are in it, and how deep they are.
    pub fn folds(self) -> (usize, f32) {
        match self { Fall::Straight | Fall::Tight => (0, 0.0), Fall::Wrap => (3, 0.02), Fall::Regular => (6, 0.035), Fall::Loose => (7, 0.045), Fall::Flared => (8, 0.05), Fall::Full => (10, 0.055), Fall::Pleated => (12, 0.055) }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tied { None, Belt, Sash, Knot, Obi }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coat { Denim, Biker, Suit, Long, Lab, Tech, Haori, Puffer, Gown, Mourning, Plate }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shoe { Boot, Sneaker, Loafer, Oxford, Flat, Heel, Sandal, Geta, Clog, Wraps }

/// What is sewn on it, riveted to it or hung about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trim {
    Stitch, Nails, Shawl, Plates, Rivets, Gauge, Hose, Gaiters, Greatcape, Coins, Disc, Gauze, Folds, FurTrim, Toggles, Runes, Leaves, Vines, Feathers, Petals, Brocade, Epaulettes, Clockheart,
    Strings, Stripes, Bag, Choker, Reflect, Scrap, Ribs, Chains, Rags, Gems, Toolbelt, Knot, Scales, Circuit, Litspine, Carapace, Biolume, Bonespine,
}
/// What is woven into the lower edge of whatever hangs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hem { Stitch, Patchwork, Plated, Coins, Fur, Rune, Leaf, Key, Tiers, Sport, Rags, Knot, Circuit, Glow }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnHat { Wheat, Ribbon, Gauges, SunDisc, Antlers, Flowers, Plume, Tiara, Phones, Horns, Candle, Cat, Halo }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnShoe { Carved, Steelcap, Bells, FurCuff, Vinewrap, Buckled, Glow, Treads, Hobnail, Shells }

/// All of that for one garment.
#[derive(Clone, Copy, Debug)]
pub struct Sewn {
    pub kind: Kind,
    pub neck: Nk,
    pub sleeve: Sl,
    pub fall: Fall,
    pub tied: Tied,
    pub coat: Option<Coat>,
    pub shoe: Option<Shoe>,
    pub trims: &'static [Trim],
    pub yoke: bool,
    pub cuffs: bool,
    pub buttons: bool,
    pub tie: bool,
    pub bow: bool,
    pub waistcoat: bool,
    pub apron: bool,
    pub pocket: bool,
    pub laced: bool,
    pub stole: bool,
    pub plate: bool,
    pub quilted: bool,
    pub badge: bool,
    pub tag: bool,
    pub zip: bool,
    pub tabard: bool,
    pub scarf: bool,
    pub mesh: bool,
    pub seams: bool,
    pub crease: bool,
    pub cargo: bool,
    pub stripe: bool,
    pub gathered: bool,
    pub patches: bool,
    pub torn: bool,
    pub fur: bool,
    pub bib: bool,
    pub hakama: bool,
    pub tight: bool,
    pub loose: bool,
}
const BARE: Sewn = Sewn {
    kind: Kind::Shirt, neck: Nk::Crew, sleeve: Sl::Plain, fall: Fall::Regular, tied: Tied::None, coat: None, shoe: None, trims: &[], yoke: false, cuffs: false, buttons: false, tie: false, bow: false, waistcoat: false, apron: false, pocket: false,
    laced: false, stole: false, plate: false, quilted: false, badge: false, tag: false, zip: false, tabard: false, scarf: false, mesh: false, seams: false, crease: false, cargo: false, stripe: false, gathered: false, patches: false, torn: false,
    fur: false, bib: false, hakama: false, tight: false, loose: false,
};

/// How it is made. (A garment without a line of its own is read off its cut.)
pub fn sewn(d: &Def) -> Sewn {
    use {Fall as F, Kind as K, Nk as N, Shoe as S, Sl as L, Tied as T, Trim as X};
    let q = &d.cut;
    let b = BARE;
    match d.id {
        // ---- tops
        "alexshirt" => Sewn { neck: N::Flaps, yoke: true, cuffs: true, tied: T::Knot, ..b },
        "tshirt" => Sewn { kind: K::Tee, ..b },
        "croptop" => Sewn { kind: K::Tee, neck: N::Scoop, ..b },
        "blouse" => Sewn { neck: N::Collar, bow: true, buttons: true, cuffs: true, ..b },
        "shirt" => Sewn { neck: N::Collar, buttons: true, pocket: false, cuffs: true, ..b },
        "plaid" => Sewn { neck: N::Collar, buttons: true, sleeve: L::Rolled, ..b },
        "henley" => Sewn { neck: N::Laced, ..b },
        "sweater" => Sewn { kind: K::Sweater, neck: N::Turtle, ..b },
        "hoodie" => Sewn { kind: K::Tee, neck: N::Hood, pocket: true, loose: true, zip: true, ..b },
        "techtop" => Sewn { kind: K::Tee, neck: N::High, tight: true, zip: true, trims: &[X::Circuit], ..b },
        "meshcrop" => Sewn { kind: K::Tee, neck: N::High, tight: true, mesh: true, trims: &[X::Circuit], ..b },
        "tunic" => Sewn { kind: K::Tunic, neck: N::Laced, tied: T::Belt, ..b },
        "gambeson" => Sewn { kind: K::Tunic, neck: N::Stand, quilted: true, tied: T::Belt, laced: true, ..b },
        "hauberk" => Sewn { kind: K::Mail, neck: N::High, tied: T::Belt, ..b },
        "breastplate" => Sewn { neck: N::High, plate: true, ..b },
        "corsettop" => Sewn { neck: N::Off, sleeve: L::Puff, laced: true, tight: true, trims: &[X::Brocade], ..b },
        "kimono" => Sewn { kind: K::Robe, neck: N::Cross, sleeve: L::Wide, tied: T::Obi, fall: F::Straight, ..b },
        "haori" => Sewn { kind: K::Robe, neck: N::Cross, sleeve: L::Wide, tied: T::Obi, fall: F::Regular, ..b },
        "robe" => Sewn { kind: K::Robe, neck: N::V, sleeve: L::Wide, stole: true, tied: T::Belt, fall: F::Loose, ..b },
        "wrapdress" => Sewn { kind: K::Tank, neck: N::Strap, tied: T::Sash, fall: F::Wrap, trims: &[X::Folds], ..b },
        "sundress" => Sewn { kind: K::Dress, neck: N::Scoop, sleeve: L::Puff, fall: F::Flared, ..b },
        "gown" => Sewn { kind: K::Dress, neck: N::Off, sleeve: L::Puff, fall: F::Full, tight: true, trims: &[X::Brocade], ..b },
        "maiddress" => Sewn { kind: K::Dress, neck: N::Collar, sleeve: L::Puff, buttons: true, apron: true, fall: F::Full, ..b },
        "scrubs" => Sewn { kind: K::Tee, neck: N::V, pocket: true, loose: true, ..b },
        "chefcoat" => Sewn { neck: N::Stand, buttons: true, apron: true, ..b },
        "apronshirt" => Sewn { neck: N::Collar, sleeve: L::Rolled, apron: true, ..b },
        "raggedtop" => Sewn { kind: K::Tee, neck: N::Torn, torn: true, scarf: true, ..b },
        "vest" => Sewn { neck: N::Collar, waistcoat: true, tie: true, buttons: true, cuffs: true, ..b },
        "uniform" => Sewn { neck: N::Stand, buttons: true, badge: true, tied: T::Belt, cuffs: true, ..b },
        "paperstock" => Sewn { kind: K::Dress, neck: N::Crew, tag: true, loose: true, fall: F::Straight, ..b },
        "nestshift" => Sewn { kind: K::Dress, neck: N::High, tag: true, loose: true, fall: F::Regular, ..b },
        "nightshirt" => Sewn { kind: K::Dress, neck: N::Collar, buttons: true, loose: true, fall: F::Regular, ..b },
        "nightgown" => Sewn { kind: K::Dress, neck: N::Ruffle, bow: true, sleeve: L::Puff, loose: true, fall: F::Loose, ..b },
        "towelwrap" => Sewn { kind: K::Wrap, neck: N::Strap, fall: F::Straight, ..b },
        "wardencoat" => Sewn { kind: K::Tunic, neck: N::Flaps, yoke: true, tied: T::Belt, badge: true, ..b },
        "shellcoat" => Sewn { neck: N::High, zip: true, badge: true, trims: &[X::Circuit, X::Litspine], ..b },
        "towntabard" => Sewn { kind: K::Tunic, neck: N::High, tabard: true, tied: T::Belt, ..b },
        "watchhaori" => Sewn { kind: K::Robe, neck: N::Cross, sleeve: L::Wide, tied: T::Obi, badge: true, ..b },
        "gatecoat" => Sewn { neck: N::High, buttons: true, trims: &[X::Rivets, X::Scales], ..b },
        "harbourcoat" => Sewn { neck: N::High, buttons: true, badge: true, ..b },
        "corselet" => Sewn { kind: K::Tunic, neck: N::Square, tied: T::Belt, trims: &[X::Folds, X::Disc], ..b },
        "firecoat" => Sewn { neck: N::High, buttons: true, tied: T::Belt, loose: true, trims: &[X::Reflect], ..b },
        "nanuniform" | "wardgown" => Sewn { kind: K::Dress, neck: N::High, apron: true, buttons: true, fall: F::Full, ..b },
        "librarygown" => Sewn { kind: K::Dress, neck: N::Collar, waistcoat: true, bow: true, fall: F::Pleated, ..b },
        // ---- bottoms
        "trousers" => Sewn { seams: true, patches: true, ..b },
        "jeans" => Sewn { seams: true, ..b },
        "yoga" => Sewn { tight: true, stripe: true, ..b },
        "shorts" => Sewn { seams: true, ..b },
        "pleated" => Sewn { fall: F::Pleated, ..b },
        "longskirt" => Sewn { fall: F::Regular, ..b },
        "pencil" => Sewn { fall: F::Tight, ..b },
        "slacks" => Sewn { crease: true, ..b },
        "overalls" => Sewn { bib: true, seams: true, ..b },
        "cargo" => Sewn { cargo: true, loose: true, tied: T::Belt, ..b },
        "techpants" => Sewn { tight: true, trims: &[X::Circuit], ..b },
        "hose" => Sewn { tight: true, ..b },
        "breeches" => Sewn { gathered: true, loose: true, tied: T::Belt, ..b },
        "greaves" => Sewn { plate: true, tied: T::Belt, ..b },
        "hakama" => Sewn { hakama: true, fall: F::Pleated, ..b },
        "shendyt" => Sewn { fall: F::Wrap, tied: T::Belt, ..b },
        "scrubpants" => Sewn { loose: true, ..b },
        "ragpants" => Sewn { torn: true, patches: true, loose: true, ..b },
        "dutytrousers" => Sewn { crease: true, stripe: true, tied: T::Belt, ..b },
        // ---- over it all
        "denimjacket" => Sewn { coat: Some(Coat::Denim), buttons: true, ..b },
        "leatherjacket" => Sewn { coat: Some(Coat::Biker), zip: true, ..b },
        "suitjacket" => Sewn { coat: Some(Coat::Suit), buttons: true, ..b },
        "longcoat" => Sewn { coat: Some(Coat::Long), buttons: true, tied: T::Belt, ..b },
        "labcoat" => Sewn { coat: Some(Coat::Lab), buttons: true, badge: true, ..b },
        "techcoat" => Sewn { coat: Some(Coat::Tech), trims: &[X::Circuit, X::Litspine], ..b },
        "winterhaori" => Sewn { coat: Some(Coat::Haori), sleeve: L::Wide, quilted: true, fur: true, ..b },
        "parka" => Sewn { coat: Some(Coat::Puffer), neck: N::Hood, zip: true, fur: true, ..b },
        "dressinggown" => Sewn { coat: Some(Coat::Gown), tied: T::Belt, ..b },
        "mourningcoat" => Sewn { coat: Some(Coat::Mourning), buttons: true, ..b },
        "backplate" => Sewn { coat: Some(Coat::Plate), ..b },
        "cloak" => b,
        // ---- shoes
        "workboots" => Sewn { shoe: Some(S::Boot), laced: true, ..b },
        "slateboots" | "ridingboots" | "neonboots" | "shinplates" => Sewn { shoe: Some(S::Boot), buttons: d.id == "ridingboots", ..b },
        "furboots" => Sewn { shoe: Some(S::Boot), fur: true, ..b },
        "sabatons" => Sewn { shoe: Some(S::Boot), plate: true, ..b },
        "sneakers" => Sewn { shoe: Some(S::Sneaker), ..b },
        "loafers" => Sewn { shoe: Some(S::Loafer), ..b },
        "pumps" | "courtshoes" => Sewn { shoe: Some(S::Heel), ..b },
        "sandals" => Sewn { shoe: Some(S::Sandal), ..b },
        "geta" => Sewn { shoe: Some(S::Geta), ..b },
        "wrappedshoes" => Sewn { shoe: Some(S::Wraps), ..b },
        _ => Sewn {
            kind: if q.sleeve < 0.0 && q.neck == Neckline::Strap { K::Tank } else if q.skirt > 9.0 { K::Dress } else if q.skirt > 0.0 { K::Tunic } else { K::Shirt },
            neck: match q.neck { Neckline::Crew => N::Crew, Neckline::Vee => N::V, Neckline::Scoop => N::Scoop, Neckline::Square => N::Square, Neckline::Collar => N::Collar, Neckline::Turtle => N::Turtle, Neckline::Strap => N::Strap, Neckline::Wrap => N::Cross, Neckline::High => N::High, Neckline::Cowl => N::Flaps },
            fall: if q.flare > 0.6 { F::Flared } else if q.flare < 0.1 { F::Straight } else { F::Regular },
            tied: match q.extra { Extra::Belt => T::Belt, Extra::Sash => T::Sash, Extra::Obi => T::Obi, _ => T::None },
            buttons: matches!(q.front, Front::Buttons | Front::Double), zip: q.front == Front::Zip, laced: q.front == Front::Laces, apron: q.extra == Extra::Apron, tie: q.extra == Extra::Tie, bow: q.extra == Extra::Bow, loose: q.ease > 0.6, tight: q.ease < 0.1,
            coat: (d.slot == Slot::Jacket).then_some(if q.skirt > 0.0 { Coat::Long } else { Coat::Denim }),
            shoe: (d.slot == Slot::FeetOuter).then_some(match d.form { Form::Boot | Form::TallBoot | Form::Sabaton => S::Boot, Form::Sneaker => S::Sneaker, Form::Heel | Form::Court => S::Heel, Form::Sandal => S::Sandal, Form::Clog => S::Geta, _ => S::Flat }),
            ..b
        },
    }
}

/// What a people's tailors do to everything: the leather it is girt with, the metal it is fastened with, the fur it is edged with.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shop {
    pub metal: Option<u32>,
    pub belt: Option<u32>,
    pub fur: Option<u32>,
    pub brace: Option<u32>,
    pub cuffs: bool,
    pub tuck: bool,
    pub flaps: bool,
}
pub fn shop(c: Custom) -> Shop {
    let s = Shop::default();
    match c {
        Custom::Hearth => Shop { cuffs: true, tuck: true, flaps: true, ..s },
        Custom::Crown => Shop { cuffs: true, metal: Some(0xD0A44C), ..s },
        Custom::Grau => Shop { cuffs: true, metal: Some(0xA8AEB8), belt: Some(0x54382A), brace: Some(0x54382A), tuck: true, ..s },
        Custom::Yuki => Shop { fur: Some(0xDED8CC), metal: Some(0xA8AEB8), belt: Some(0x54382A), tuck: true, ..s },
        Custom::Deep => Shop { belt: Some(0x463A2E), metal: Some(0xC79A3C), fur: Some(0x96846C), brace: Some(0x5A4432), tuck: true, ..s },
        Custom::Salt => Shop { brace: Some(0x463C32), metal: Some(0x786C5C), ..s },
        Custom::Ossu | Custom::Elder => Shop { metal: Some(0xD0A44C), ..s },
        _ => s,
    }
}

/// What this one has on it, of all that they put on things: by its number, so that it is the same piece whoever wears it. Better things have more on them.
pub fn trims(c: Custom, d: &Def, seed: u32) -> Vec<Trim> {
    use Trim as X;
    let mut out: Vec<Trim> = sewn(d).trims.to_vec();
    let roll = |k: u32| (crate::rng::splitmix((seed as u64) << 8 ^ k as u64) >> 40) as f32 / (1u64 << 24) as f32;
    let (fine, plain) = (d.formal >= 0.45 || d.price > 45.0, d.formal < 0.35);
    let long = d.cut.skirt > 9.0;
    let mut may = |t: Trim, p: f32, k: u32| if roll(k) < p && !out.contains(&t) { out.push(t) };
    match (d.slot, c) {
        _ if matches!(d.id, "paperstock" | "nestshift" | "towelwrap" | "nightshirt" | "nightgown" | "nanuniform" | "librarygown" | "wardgown" | "backplate" | "uniform" | "chefcoat" | "scrubs" | "labcoat" | "mourningcoat") => {}
        (Slot::OuterTop, Custom::Hearth) => { may(X::Stitch, 0.42, 1); may(X::Nails, 0.20, 2); if long || plain { may(X::Shawl, 0.10, 3); } }
        (Slot::OuterTop, Custom::Crown) => { if fine { may(X::Brocade, 0.42, 1); may(X::Clockheart, 0.14, 2); } }
        (Slot::OuterTop, Custom::Metro) => { if d.id == "hoodie" { may(X::Strings, 0.9, 1); } may(X::Bag, 0.24, 2); if plain { may(X::Choker, 0.16, 3); may(X::Stripes, 0.16, 4); } }
        (Slot::OuterTop, Custom::Kuro) => { may(X::Circuit, 0.55, 1); may(X::Litspine, 0.28, 2); may(X::Choker, 0.24, 3); }
        (Slot::OuterTop, Custom::Grau) => { may(X::Rivets, 0.38, 1); may(X::Plates, 0.24, 2); may(X::Chains, 0.10, 3); }
        (Slot::OuterTop, Custom::Yuki) => { if d.warm > 0.42 { may(X::FurTrim, 0.36, 1); } may(X::Toggles, 0.16, 2); if fine { may(X::Runes, 0.10, 3); } }
        (Slot::OuterTop, Custom::Deep) => { may(X::Knot, 0.30, 1); may(X::Gems, 0.16, 2); may(X::Hose, 0.18, 3); may(X::Gauge, 0.22, 4); may(X::Scales, 0.12, 5); }
        (Slot::OuterTop, Custom::Salt) => { may(X::Rags, 0.26, 1); may(X::Scrap, 0.26, 2); may(X::Chains, 0.24, 3); may(X::Ribs, 0.10, 4); }
        (Slot::OuterTop, Custom::Ossu) => { may(X::Folds, 0.36, 1); may(X::Disc, 0.30, 2); may(X::Coins, 0.30, 3); if long { may(X::Gauze, 0.28, 4); } }
        (Slot::OuterTop, Custom::Elder) => { may(X::Biolume, 0.6, 1); may(X::Bonespine, 0.4, 2); may(X::Carapace, 0.22, 3); }
        (Slot::OuterTop, Custom::Wild) => { may(X::Leaves, 0.34, 1); may(X::Vines, 0.40, 2); may(X::Feathers, 0.30, 3); }
        (Slot::OuterBottom, Custom::Metro) => if plain { may(X::Stripes, 0.24, 1) },
        (Slot::OuterBottom, Custom::Kuro) => may(X::Circuit, 0.42, 1),
        (Slot::OuterBottom, Custom::Grau) => { may(X::Gaiters, 0.22, 1); }
        (Slot::OuterBottom, Custom::Deep) => { may(X::Gaiters, 0.26, 1); may(X::Gauge, 0.20, 2); may(X::Toolbelt, 0.24, 3); }
        (Slot::OuterBottom, Custom::Salt) => { may(X::Chains, 0.24, 1); may(X::Rags, 0.24, 2); }
        (Slot::OuterBottom, Custom::Ossu) => may(X::Coins, 0.34, 1),
        (Slot::OuterBottom, Custom::Yuki) => if d.warm > 0.4 && d.cut.legs > 0.0 { may(X::FurTrim, 0.2, 1) },
        (Slot::OuterBottom, Custom::Wild) => may(X::Leaves, 0.3, 1),
        (Slot::Jacket, Custom::Crown) => if fine { may(X::Epaulettes, 0.22, 1) },
        (Slot::Jacket, Custom::Grau) => { may(X::Greatcape, 0.34, 1); may(X::Rivets, 0.2, 2); }
        (Slot::Jacket, Custom::Yuki) => { may(X::Toggles, 0.34, 1); }
        (Slot::Jacket, Custom::Kuro) => may(X::Circuit, 0.4, 1),
        (Slot::Jacket, Custom::Metro) => may(X::Reflect, 0.10, 1),
        (Slot::Jacket, Custom::Salt) => { may(X::Scrap, 0.3, 1); may(X::Ribs, 0.12, 2); }
        (Slot::Jacket, Custom::Deep) => { may(X::Scales, 0.2, 1); may(X::Gems, 0.14, 2); }
        (Slot::Jacket, Custom::Elder) => { may(X::Carapace, 0.4, 1); may(X::Bonespine, 0.3, 2); }
        (Slot::Jacket, Custom::Wild) => may(X::Feathers, 0.4, 1),
        _ => {}
    }
    out.truncate(3);
    out
}
/// And what is woven into its lower edge, if anything of it hangs.
pub fn hem(c: Custom, d: &Def, seed: u32) -> Option<Hem> {
    if d.cut.skirt < 4.0 || d.private() && !matches!(d.id, "corselet" | "watchhaori") { return None; }
    let roll = crate::rng::splitmix(seed as u64 ^ 0x4E3) % 100;
    match c {
        Custom::Hearth if roll < 40 => Some(Hem::Stitch), Custom::Hearth if roll < 58 && d.formal < 0.5 => Some(Hem::Patchwork),
        Custom::Crown if roll < 46 => Some(Hem::Key), Custom::Crown if roll < 66 => Some(Hem::Tiers), Custom::Metro if roll < 22 => Some(Hem::Tiers), Custom::Metro if roll < 40 && d.cut.skirt < 11.0 => Some(Hem::Sport),
        Custom::Kuro if roll < 60 => Some(Hem::Circuit), Custom::Grau if roll < 40 => Some(Hem::Plated), Custom::Yuki if roll < 30 && d.warm > 0.4 => Some(Hem::Fur), Custom::Deep if roll < 50 => Some(Hem::Knot),
        Custom::Salt if roll < 60 => Some(Hem::Rags), Custom::Ossu if roll < 60 => Some(Hem::Coins), Custom::Elder => Some(Hem::Glow), Custom::Wild if roll < 60 => Some(Hem::Leaf),
        _ => None,
    }
}
pub fn on_shoe(c: Custom, d: &Def, seed: u32) -> Option<OnShoe> {
    let roll = crate::rng::splitmix(seed as u64 ^ 0x5A1) % 100;
    let boot = matches!(d.form, Form::Boot | Form::TallBoot);
    match (d.id, c) {
        ("neonboots", _) => Some(OnShoe::Glow), ("furboots", _) => Some(OnShoe::FurCuff),
        (_, Custom::Crown) if roll < 40 && d.formal > 0.6 => Some(OnShoe::Buckled), (_, Custom::Grau) if roll < 40 && boot => Some(OnShoe::Steelcap), (_, Custom::Deep) if roll < 50 && boot => Some(if roll < 25 { OnShoe::Hobnail } else { OnShoe::Steelcap }), (_, Custom::Salt) if roll < 35 && boot => Some(OnShoe::Treads),
        (_, Custom::Ossu) if roll < 34 => Some(OnShoe::Bells), (_, Custom::Kuro) if roll < 30 => Some(OnShoe::Glow), (_, Custom::Elder) if roll < 40 => Some(OnShoe::Shells), (_, Custom::Wild) if roll < 60 => Some(OnShoe::Vinewrap), (_, Custom::Hearth) if roll < 14 && !boot => Some(OnShoe::Carved),
        _ => None,
    }
}
/// What goes on a hat, or is worn with it; and does it stand in for the hat?
pub fn on_hat(c: Custom, d: &Def, seed: u32) -> Option<(OnHat, bool)> {
    let roll = crate::rng::splitmix(seed as u64 ^ 0x7C9) % 100;
    match (d.form, c) {
        (Form::Straw, Custom::Hearth) if roll < 40 => Some((OnHat::Wheat, false)), (Form::Bonnet, _) => Some((OnHat::Ribbon, false)), (Form::TopHat, Custom::Crown) if roll < 24 => Some((OnHat::Gauges, false)),
        (Form::Fedora | Form::Beret | Form::TopHat, Custom::Crown) if roll < 54 => Some((OnHat::Plume, false)), (Form::Crown, Custom::Ossu) => Some((OnHat::SunDisc, false)), (Form::Crown, Custom::Crown) => Some((OnHat::Tiara, true)), (Form::Crown, Custom::Elder) => Some((OnHat::Halo, false)),
        (Form::Crown, Custom::Wild) => Some((if roll < 50 { OnHat::Antlers } else { OnHat::Flowers }, true)), (Form::Headset, Custom::Kuro) => Some((OnHat::Cat, true)), (Form::Headset, _) => Some((OnHat::Phones, true)),
        (Form::Hard, Custom::Deep) if roll < 34 => Some((OnHat::Candle, false)), (Form::Hard, Custom::Deep) if roll < 60 => Some((OnHat::Gauges, false)), (Form::Beanie | Form::Hard, Custom::Salt) if roll < 24 => Some((OnHat::Horns, false)), (Form::Helmet, Custom::Grau) if roll < 20 && d.private() => None,
        (Form::Straw, Custom::Wild) => Some((OnHat::Flowers, false)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every garment there is has somebody who knows how it is made; and a trouser leg is never taken for a sleeve.
    #[test]
    fn everything_can_be_made() {
        for d in DEFS {
            let s = sewn(d);
            assert_eq!(s.coat.is_some(), d.slot == Slot::Jacket && d.id != "cloak", "{}", d.id);
            assert_eq!(s.shoe.is_some(), d.slot == Slot::FeetOuter, "{}", d.id);
            for c in Custom::ALL { for seed in 0..40 { assert!(trims(c, d, seed).len() <= 3 && (hem(c, d, seed).is_none() || d.cut.skirt > 0.0)); } }
        }
        // the same piece has the same things on it whoever looks at it, and not every piece of a people has them
        let d = &DEFS[def("tunic").unwrap() as usize];
        assert_eq!(trims(Custom::Hearth, d, 5), trims(Custom::Hearth, d, 5));
        let n = (0..200).filter(|s| !trims(Custom::Hearth, d, *s).is_empty()).count();
        assert!((40..190).contains(&n), "{n} of 200");
    }
}
