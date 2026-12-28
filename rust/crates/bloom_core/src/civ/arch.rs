//! What there is to build: a hundred-odd kinds of place, and what goes in them.
//!
//! Floor plans are written in a small notation. `split:a/5,b/3` divides a storey into
//! rooms by weight, `hall:a;b` runs a corridor between a front room and as many `b` as
//! fit, `one:a` leaves it whole. Rooms are furnished from recipes: `w` along a wall,
//! `k` in a corner, `c` in the middle, `f` a counter line, `a` hung on a wall,
//! `h` from the ceiling, `r` in rows, `T` small things for the tops of tables.

use super::shell::Front;
use super::style::*;
pub use super::own::machina::{ANDROID_FACTORY, ANDROID_WORKS, RECLAIM_YARD, RECYCLER};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Cat { Home, Shop, Table, Civic, Faith, Craft, Farm, Works, Play, Mega, Husk }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mass { Box, Ell, Tee, You, Pavilions, Cross, Court, Tower, Corner, Round, Oct, Hall, Step, Twin, Stack, Row, Special }

#[derive(Clone, Copy)]
pub struct Arch {
    pub name: &'static str,
    pub cat: Cat,
    pub w: (i32, i32),
    pub d: (i32, i32),
    pub floors: (i32, i32),
    pub tier: (u8, u8),
    pub mass: &'static [Mass],
    pub front: Front,
    /// clear height of the ground storey
    pub tall: i32,
    pub roof: Option<Roof>,
    pub ground: &'static str,
    pub upper: &'static str,
    /// working roles that have no bench of their own
    pub staff: &'static str,
    pub feat: &'static str,
    /// yard in front, at the sides, behind
    pub yard: (i32, i32, i32),
    /// cultures that build it, one bit each
    pub who: u16,
    /// drawn by hand, by the only people who build it (`own`)
    pub own: Option<Own>,
}

/// Where in a town a structure belongs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Site {
    /// along a street: at the square, close to it, further out, by the edge
    Centre,
    Inner,
    Middle,
    Outer,
    /// beyond the last houses
    Land,
    /// on dry ground with the water in sight
    Shore,
    /// its first six rows on the bank, and the rest out over the water
    Quay,
    /// the highest ground there is
    Height,
    /// the head of the square in a capital: one of these to a people's first city, by its own choice
    Crown,
}

/// What goes with a structure that one people alone builds.
#[derive(Clone, Copy)]
pub struct Own {
    /// the kind everybody knows, that it counts as when somebody asks what it is good for
    pub like: u16,
    /// how many people a place has before it wants one, and one more for every so many after that
    pub want: (u32, u32),
    pub site: Site,
    pub draw: fn(&mut super::own::Work),
}

pub const ALL: u16 = 0b01_1111_1111;
pub const MOD: u16 = 1 << METRO | 1 << KURO;
pub const OLD: u16 = ALL & !MOD;
const fn no(c: &[u8]) -> u16 {
    let (mut v, mut i) = (ALL, 0);
    while i < c.len() {
        v &= !(1 << c[i]);
        i += 1;
    }
    v
}
const HOME: &str = "split:living/5,kitchen/4,bath/2";
const BEDS: &str = "split:bedroom/5,nursery/4,bath/2";
const FLAT: &str = "split:living/4,kitchen/3,bedroom/4,bath/2";

macro_rules! arch {
    ($($id:ident $n:literal $cat:ident $w:tt $d:tt $f:tt $t:tt [$($m:ident)*] $fr:ident $tall:literal $roof:expr, $g:expr, $u:expr, $staff:literal, $feat:literal, $yard:tt $who:expr;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u16)]
        enum Ax { $($id),*, COUNT }
        $(pub const $id: u16 = Ax::$id as u16;)*
        /// How many kinds there are that anybody might build.
        pub const PLAIN: usize = Ax::COUNT as usize;
        const COMMON: [Arch; PLAIN] = [$(Arch {
            name: $n, cat: Cat::$cat, w: $w, d: $d, floors: $f, tier: $t, mass: &[$(Mass::$m),*], front: Front::$fr, tall: $tall,
            roof: $roof, ground: $g, upper: $u, staff: $staff, feat: $feat, yard: $yard, who: $who, own: None,
        }),*];
    };
}
const R0: Option<Roof> = None;

/// How many kinds of structure there are, everybody's and each people's own.
pub const COUNT: usize = PLAIN + super::own::COUNT;
pub static ARCHES: [Arch; COUNT] = {
    let mut v = [COMMON[0]; COUNT];
    let mut n = 0;
    while n < PLAIN {
        v[n] = COMMON[n];
        n += 1;
    }
    let mut t = 0;
    while t < super::own::TABLES.len() {
        let mut k = 0;
        while k < super::own::TABLES[t].len() {
            v[n] = super::own::TABLES[t][k];
            n += 1;
            k += 1;
        }
        t += 1;
    }
    v
};
/// What a structure counts as, when somebody asks what it is good for: itself, or the common
/// kind it stands in for.
pub fn kin(a: u16) -> u16 {
    ARCHES.get(a as usize).and_then(|q| q.own).map_or(a, |o| o.like)
}

/// The pictogram by which one finds such a house on a map from close by; nothing for a house somebody only lives in. What only one
/// people builds is looked up as what it stands for.
pub fn house_sign(a: u16) -> &'static str {
    match kin(a) {
        BAKERY | GROCER | BUTCHER | DAIRY | FISHERY | SMOKEHOUSE => "food",
        TAVERN | INN | BREWERY | WINERY | CAFE | TEAHOUSE => "cup",
        PHARMACY | CLINIC | HOSPITAL => "bandage",
        TAILOR | COBBLER | WEAVER => "shirt",
        BOOKSHOP | LIBRARY | SCHOOL | ACADEMY => "book",
        PRESS_HOUSE | BINDERY => "news",
        ARMS | BARRACKS => "gun",
        WATCH_HOUSE | PRISON => "cuffs",
        GATEHOUSE | WATCHTOWER => "tower",
        FIRE_STATION => "fire",
        FLORIST => "bloom",
        PARK => "leaf",
        PLAYGROUND | ORPHANAGE => "baby",
        POST_OFFICE => "letter",
        ELECTRONICS | ARCADE => "chip",
        ANDROID_FACTORY => "body",
        RECYCLER => "crush",
        BATHHOUSE => "soap",
        TOILETS => "relief",
        THEATRE => "mask",
        MUSEUM => "eye",
        BANK | JEWELLER => "coin",
        COURTHOUSE => "scales",
        TOWN_HALL => "crown",
        HOTEL => "bed",
        GRAVEYARD => "skull",
        STATION | TRAM_STOP => "tram",
        MINE_HEAD | QUARRY => "pick",
        WHARF | BOATYARD | LIGHTHOUSE => "boat",
        k => match ARCHES[k as usize].cat {
            Cat::Home => "",
            Cat::Shop => "bag",
            Cat::Table => "food",
            Cat::Civic => "crown",
            Cat::Faith => "star",
            Cat::Craft => "hammer",
            Cat::Farm => "grow",
            Cat::Works => "gear",
            Cat::Play => "music",
            Cat::Mega => "globe",
            Cat::Husk => "hook",
        },
    }
}

/// Is it a business that somebody had to find a name for? What is only called what it is, is not.
pub fn signed(a: u16) -> bool {
    matches!(ARCHES[a as usize].cat, Cat::Shop | Cat::Craft) || matches!(kin(a), TAVERN | CLUB | WINERY | BREWERY | CAFE | RESTAURANT | NOODLES | TEAHOUSE | STREETFOOD | INN | HOTEL | LODGING)
}

/// Does such a place keep hours, and have a door to say so on?
pub fn keeps_hours(a: u16) -> bool {
    let q = &ARCHES[a as usize];
    let k = kin(a);
    !matches!(q.front, super::shell::Front::Open)
        && match q.cat {
            Cat::Shop | Cat::Table | Cat::Craft => k != HOTEL,
            Cat::Play => !matches!(k, BANDSTAND | ARENA | PLAYGROUND | PARK),
            Cat::Civic => matches!(k, LIBRARY | MUSEUM | BANK | POST_OFFICE | TOWN_HALL | GUILDHALL | COURTHOUSE | PRESS_HOUSE | SCHOOL | ACADEMY),
            _ => matches!(k, DAIRY | WINERY | FISHERY | BREWERY | RECYCLER),
        }
}

arch! {
    // ---- homes, from the bottom up
    SHACK "shack" Home (5, 7) (5, 7) (1, 1) (0, 0) [Box] Blank 3 Some(Roof::Shed), "one:garret", "", "", "crates,laundry", (0, 0, 2) no(&[OSSU]);
    COTTAGE "cottage" Home (7, 10) (7, 9) (1, 1) (0, 2) [Box Ell] House 3 R0, "split:living/5,bedroom/4", "", "", "garden", (2, 1, 4) no(&[METRO, KURO]);
    FARMHOUSE "farmhouse" Home (10, 14) (8, 11) (2, 2) (1, 3) [Box Ell Tee] House 3 R0, HOME, BEDS, "farmhand", "garden,laundry,logs", (3, 2, 6) no(&[METRO, KURO]);
    ROW_HOUSE "row house" Home (6, 8) (9, 12) (2, 3) (1, 3) [Row] House 3 R0, HOME, BEDS, "", "flowers", (0, 0, 3) ALL;
    TOWNHOUSE "town house" Home (8, 11) (9, 12) (2, 3) (2, 3) [Box Corner Ell] House 3 R0, "split:hall/2,living/5,kitchen/4,dining/4", BEDS, "", "garden", (2, 1, 4) ALL;
    TENEMENT "tenement" Home (12, 18) (11, 14) (4, 6) (0, 1) [Box Ell] Blank 3 R0, "hall:hall;flat", "hall:hall;flat", "caretaker", "laundry,escape,bins", (0, 0, 2) no(&[HEARTH, SALT, YUKI]);
    APARTMENTS "apartment house" Home (14, 22) (12, 16) (4, 8) (1, 3) [Box You Pavilions Court] Grand 4 R0, "hall:lobby;flat", "hall:hall;flat", "caretaker", "garden,dish", (1, 0, 2) no(&[HEARTH, SALT, YUKI, DEEP]);
    VILLA "villa" Home (13, 18) (11, 15) (2, 2) (3, 4) [Ell Tee You Corner] House 4 R0, "split:hall/3,living/6,dining/5,kitchen/4,study/4", "split:bedroom/6,bedroom/5,study/4,bath/3,nursery/4", "servant", "garden,hedge,pool", (4, 3, 6) ALL;
    MANSION "mansion" Home (20, 28) (14, 18) (2, 3) (4, 4) [Pavilions You Court] Grand 5 R0, "split:lobby/6,living/6,dining/6,kitchen/4,study/5,gallery/5", "split:bedroom/6,bedroom/6,study/5,bath/3,bath/3,nursery/5", "servant*3,guard*2", "garden,hedge,statues,fountain", (6, 4, 6) ALL;
    PALACE "palace" Home (30, 40) (22, 28) (3, 4) (4, 4) [Court Pavilions] Grand 6 R0, "split:throne/9,guild/6,dining/6,kitchen/5,gallery/6,study/5", "split:bedroom/7,bedroom/6,study/6,library/6,bath/3,living/6", "servant*4,guard*4,ruler", "hedge,statues,flags,fountain", (6, 3, 4) ALL;
    LODGING "lodging house" Home (11, 15) (10, 13) (2, 4) (0, 2) [Box Ell] House 3 R0, "split:dining/5,kitchen/3,living/4", "hall:hall;garret", "landlord", "laundry,bins", (0, 0, 2) ALL;
    LONGHOUSE "longhouse" Home (9, 11) (16, 22) (1, 1) (0, 2) [Hall] House 4 R0, "split:dining/6,dorm/7,kitchen/3", "", "", "logs,barrels", (1, 1, 3) no(&[METRO, KURO, CROWN]);
    LOFT "artist's loft" Home (9, 12) (9, 12) (3, 4) (1, 3) [Box Oct] House 4 R0, "split:gallery/6,store/3", "split:studio/6,living/4,bath/2", "painter", "flowers", (0, 0, 2) no(&[HEARTH, DEEP]);
    CAPSULE "capsule block" Home (10, 14) (10, 13) (6, 12) (0, 2) [Stack Tower] Blank 3 R0, "hall:lobby;pod", "hall:hall;pod", "caretaker", "dish,vending,cables", (0, 0, 1) 1 << KURO;
    SKYSCRAPER "residential tower" Home (16, 22) (16, 22) (14, 26) (2, 4) [Tower Twin Oct] Grand 6 R0, "hall:lobby;flat", "hall:hall;flat", "caretaker*2,guard", "dish,planters", (2, 1, 2) MOD;

    // ---- shops
    BAKERY "bakery" Shop (8, 11) (10, 13) (2, 2) (1, 3) [Box Corner Ell] Shop 4 R0, "split:bakery/6,bakehouse/5", FLAT, "seller", "sign,stack,tables", (1, 0, 2) ALL;
    BUTCHER "butcher" Shop (7, 10) (9, 12) (2, 2) (1, 3) [Box Row] Shop 4 R0, "split:butcher/6,coldroom/4", FLAT, "", "sign,barrels", (0, 0, 2) ALL;
    GROCER "grocer" Shop (8, 11) (9, 12) (2, 3) (1, 3) [Box Row] Shop 4 R0, "split:grocer/6,store/3", FLAT, "seller", "sign,crates,baskets", (1, 0, 2) ALL;
    GENERAL "general store" Shop (10, 14) (10, 13) (1, 2) (0, 2) [Box Ell] Shop 4 R0, "split:general/7,store/3", FLAT, "seller", "sign,barrels,crates", (1, 0, 3) ALL;
    TAILOR "tailor" Shop (7, 10) (10, 12) (2, 3) (1, 4) [Box Row Corner] Shop 4 R0, "split:tailor/5,sewing/5", FLAT, "seller", "sign,flowers", (0, 0, 2) ALL;
    COBBLER "leatherworker" Shop (7, 10) (9, 12) (1, 2) (0, 2) [Box] Shop 4 R0, "split:cobbler/6,store/3", FLAT, "", "sign,barrels", (0, 0, 2) ALL;
    JEWELLER "jeweller" Shop (7, 9) (9, 11) (2, 3) (2, 4) [Box Row Oct] Shop 4 R0, "split:jeweller/6,study/3", FLAT, "guard", "sign,planters", (0, 0, 1) ALL;
    BOOKSHOP "bookshop" Shop (8, 11) (9, 12) (2, 3) (1, 4) [Box Corner Row] Shop 4 R0, "split:books/7,bindery/4", FLAT, "seller", "sign,planters", (0, 0, 1) no(&[SALT]);
    FLORIST "florist" Shop (7, 9) (8, 10) (1, 2) (1, 3) [Box] Shop 4 R0, "one:florist", FLAT, "", "sign,flowers,planters", (1, 0, 2) no(&[DEEP, OSSU]);
    BARBER "barber" Shop (7, 9) (8, 11) (2, 2) (0, 3) [Box Row] Shop 4 R0, "one:barber", FLAT, "", "pole,flowers", (0, 0, 1) ALL;
    PHARMACY "apothecary" Shop (8, 10) (9, 12) (2, 3) (1, 4) [Box Corner] Shop 4 R0, "split:apothecary/6,lab/4", FLAT, "seller", "cross,planters", (0, 0, 1) ALL;
    TOYSHOP "toy shop" Shop (7, 10) (8, 11) (2, 2) (1, 4) [Box Corner] Shop 4 R0, "split:toys/6,joinery/4", FLAT, "seller", "sign,flowers", (0, 0, 1) no(&[DEEP, OSSU, SALT]);
    FURNITURE "furnisher" Shop (11, 15) (10, 13) (2, 3) (1, 4) [Box Row] Shop 4 R0, "split:furniture/7,joinery/4", "one:furniture", "seller", "sign,crates", (0, 0, 2) no(&[SALT]);
    TOOLSHOP "ironmonger" Shop (8, 11) (9, 12) (1, 2) (0, 3) [Box Ell] Shop 4 R0, "split:tools/6,store/3", FLAT, "seller", "sign,barrels", (0, 0, 2) ALL;
    ARMS "arms dealer" Shop (8, 11) (9, 12) (1, 2) (0, 4) [Box Corner] Shop 4 R0, "split:arms/6,armoury/4", FLAT, "guard", "sign,barrels", (0, 0, 1) ALL;
    PAWN "pawnbroker" Shop (7, 9) (9, 11) (2, 3) (0, 2) [Box Row] Shop 4 R0, "split:pawn/6,strongroom/3", FLAT, "", "sign,bins", (0, 0, 1) no(&[HEARTH, YUKI]);
    MART "all-night store" Shop (10, 14) (9, 12) (1, 3) (1, 3) [Box Row] Shop 4 R0, "split:mart/7,store/3", FLAT, "seller", "vending,bins,cables", (1, 0, 1) MOD;
    ELECTRONICS "electronics store" Shop (9, 12) (9, 12) (2, 4) (1, 4) [Box Stack] Shop 4 R0, "split:electronics/7,workshop/4", "one:electronics", "seller*2", "dish,cables,vending", (0, 0, 1) MOD;
    DEPARTMENT "department store" Shop (20, 28) (16, 20) (4, 6) (2, 4) [Box Pavilions Court] Grand 5 R0, "split:department/8,perfumer/5,cafe/5", "one:department", "seller*5,guard", "flags,planters", (1, 0, 1) 1 << CROWN | MOD;
    MARKET_HALL "market hall" Shop (16, 22) (18, 26) (1, 1) (1, 3) [Hall] Open 7 Some(Roof::Vault), "one:market", "", "seller*3", "crates,barrels,flags", (2, 1, 1) no(&[KURO]);

    // ---- food and drink
    CAFE "cafe" Table (9, 13) (10, 13) (2, 3) (1, 4) [Box Corner Oct] Shop 4 R0, "split:cafe/8,scullery/3", FLAT, "waiter*2", "sign,tables,planters", (3, 0, 1) no(&[DEEP]);
    TAVERN "tavern" Table (11, 15) (11, 14) (2, 2) (0, 3) [Box Ell Tee] House 4 R0, "split:tavern/8,scullery/3", "hall:hall;guestroom", "waiter*2,minstrel", "sign,barrels,tables", (2, 0, 3) ALL;
    INN "inn" Table (13, 18) (12, 15) (2, 3) (1, 3) [Ell You Tee] House 4 R0, "split:lobby/4,tavern/7,scullery/3", "hall:hall;guestroom", "waiter,porter", "sign,garden,carts", (2, 1, 4) no(&[KURO]);
    HOTEL "grand hotel" Table (20, 28) (16, 20) (4, 9) (2, 4) [Pavilions Box You Tower] Grand 5 R0, "split:lobby/6,restaurant/7,scullery/4", "hall:hall;guestroom", "waiter*2,porter*2,guard", "flags,planters,statues", (2, 0, 2) 1 << CROWN | MOD | 1 << YUKI | 1 << OSSU;
    RESTAURANT "restaurant" Table (10, 14) (11, 14) (1, 3) (2, 4) [Box Ell Corner] Shop 4 R0, "split:restaurant/7,scullery/4", FLAT, "waiter*2", "sign,tables,planters", (2, 0, 1) ALL;
    NOODLES "noodle bar" Table (6, 9) (8, 11) (1, 2) (0, 3) [Box Row] Shop 3 R0, "one:noodle", FLAT, "waiter", "sign,lanterns,stools", (1, 0, 1) 1 << KURO | 1 << YUKI | 1 << METRO;
    TEAHOUSE "tea house" Table (9, 12) (9, 12) (1, 2) (1, 4) [Box Oct] House 3 R0, "split:tearoom/7,scullery/3", "one:tearoom", "hostess", "garden,lanterns,pond", (3, 2, 3) no(&[METRO, DEEP, GRAU]);
    STREETFOOD "food court" Table (12, 16) (10, 14) (1, 1) (0, 2) [Hall] Open 4 Some(Roof::Low), "one:foodcourt", "", "cook,waiter", "lanterns,crates,stools", (1, 0, 0) no(&[GRAU, CROWN]);

    // ---- night
    CLUB "nightclub" Play (13, 18) (14, 18) (1, 3) (1, 4) [Box Stack Oct] Blank 5 R0, "split:club/9,lounge/3", "split:lounge/6,office/3", "dancer*2,guard*2,waiter", "neon,bins,vending", (0, 0, 1) no(&[HEARTH, YUKI, GRAU]);
    CASINO "gaming house" Play (14, 20) (14, 18) (2, 3) (2, 4) [Box Pavilions Oct] Grand 5 R0, "split:casino/9,strongroom/2,lounge/3", "split:casino/7,office/3", "dealer*3,guard*2,waiter", "neon,flags,planters", (1, 0, 1) no(&[HEARTH, YUKI]);
    THEATRE "theatre" Play (15, 20) (20, 26) (2, 2) (2, 4) [Hall] Grand 7 R0, "split:auditorium/9,backstage/3", "one:lounge", "actor*3,usher", "marquee,flags", (1, 0, 1) no(&[HEARTH, SALT, DEEP]);
    MUSIC_HALL "music hall" Play (12, 16) (14, 18) (1, 2) (1, 3) [Box Oct] Grand 6 R0, "split:concert/8,lounge/3", "one:lounge", "minstrel*3,waiter", "marquee,sign", (1, 0, 1) ALL;
    ARCADE "amusement arcade" Play (10, 14) (11, 14) (1, 3) (0, 3) [Box Stack] Shop 4 R0, "one:arcade", "one:arcade", "attendant", "neon,vending,cables", (0, 0, 1) MOD;
    BATHHOUSE "bath house" Play (12, 17) (13, 17) (1, 2) (1, 4) [Box Court Oct] House 5 R0, "split:lobby/3,bathhall/8,changing/3", "one:lounge", "attendant*2", "stack,garden,lanterns", (2, 1, 2) no(&[HEARTH]);
    GYM "gymnasium" Play (12, 16) (13, 17) (1, 2) (1, 3) [Hall Box] Bay 5 R0, "split:gym/8,changing/3", "one:gym", "trainer", "sign,targets", (0, 0, 2) ALL;
    BANDSTAND "bandstand" Play (9, 11) (9, 11) (1, 1) (1, 4) [Special] Open 4 R0, "one:stage", "", "minstrel*2", "flowers", (2, 2, 2) no(&[DEEP, KURO]);
    ARENA "arena" Play (36, 44) (36, 44) (1, 1) (1, 4) [Special] Open 6 R0, "one:arena", "", "gladiator*4,guard*2,usher*2", "flags", (2, 2, 2) no(&[HEARTH, YUKI]);
    PLAYGROUND "playground" Play (12, 16) (12, 16) (1, 1) (1, 4) [Special] Open 3 R0, "one:play", "", "", "trees", (0, 0, 0) ALL;
    PARK "park" Play (18, 28) (18, 26) (1, 1) (1, 4) [Special] Open 3 R0, "one:park", "", "gardener", "trees", (0, 0, 0) ALL;

    // ---- civic
    TOWN_HALL "town hall" Civic (15, 21) (13, 17) (2, 3) (1, 4) [Corner Pavilions Tee] Grand 5 R0, "split:lobby/5,council/7,offices/5", "hall:hall;office", "mayor,guard*2,clerk", "clock,flags,planters", (2, 1, 2) ALL;
    WATCH_HOUSE "watch house" Civic (12, 16) (12, 16) (2, 3) (1, 3) [Box Ell Corner] House 4 R0, "split:police/6,cells/5,armoury/3", "split:barracks/6,office/4,interrogation/3", "guard*4,captain", "bluelamps,flags,targets", (1, 0, 3) ALL;
    PRISON "prison" Civic (20, 26) (18, 24) (2, 4) (0, 2) [Court Box] Blank 4 R0, "split:police/4,cells/9,armoury/3", "one:cells", "guard*5,warden", "watchtowers,wire", (2, 2, 2) no(&[HEARTH, YUKI]);
    COURTHOUSE "courthouse" Civic (16, 22) (16, 20) (2, 2) (2, 4) [Box Pavilions] Grand 6 R0, "split:court/8,offices/4", "hall:hall;office", "judge,clerk*2,guard*2", "statues,flags", (2, 0, 1) no(&[HEARTH, SALT, DEEP]);
    LIBRARY "library" Civic (14, 20) (15, 20) (2, 3) (1, 4) [Box Oct Cross Pavilions] Grand 6 R0, "split:library/9,study/3", "one:library", "librarian*2,scribe", "statues,planters", (2, 0, 1) ALL;
    SCHOOL "school" Civic (16, 22) (12, 16) (2, 2) (1, 3) [Ell You Pavilions] House 4 R0, "hall:lobby;classroom", "hall:hall;classroom", "teacher*3,caretaker", "bell,playground,flags", (2, 0, 9) ALL;
    ACADEMY "academy" Civic (24, 32) (22, 28) (3, 4) (2, 4) [Court Pavilions] Grand 5 R0, "split:lobby/4,lecture/7,library/7,lab/5", "hall:hall;classroom", "teacher*4,scholar*3,librarian", "clock,statues,hedge", (3, 1, 2) no(&[HEARTH, SALT]);
    HOSPITAL "hospital" Civic (18, 26) (15, 20) (3, 6) (1, 4) [Tee Cross You Box] Grand 4 R0, "split:reception/5,surgery/5,ward/7,apothecary/4", "hall:hall;ward", "medic*3,nurse*4", "cross,planters", (2, 0, 2) no(&[HEARTH]);
    CLINIC "healer's house" Civic (10, 13) (10, 13) (1, 2) (0, 3) [Box Ell] House 4 R0, "split:reception/4,ward/5,surgery/4", FLAT, "medic,nurse", "cross,flowers", (1, 0, 2) ALL;
    POST_OFFICE "post office" Civic (10, 14) (10, 13) (1, 2) (1, 3) [Box Corner] Shop 4 R0, "split:post/6,sorting/4", FLAT, "courier*2", "sign,mailbox,flags", (1, 0, 1) no(&[OSSU]);
    BANK "bank" Civic (12, 17) (13, 17) (2, 3) (2, 4) [Box Oct] Grand 6 R0, "split:bankhall/7,strongroom/4", "hall:hall;office", "banker*2,guard*2", "statues,flags", (1, 0, 1) ALL;
    MUSEUM "museum" Civic (20, 26) (16, 22) (2, 2) (2, 4) [Pavilions Cross Court] Grand 7 R0, "split:gallery/6,gallery/6,museum/6,lobby/4", "split:gallery/6,museum/6", "curator,guard*2,usher", "statues,flags,fountain", (3, 0, 1) no(&[HEARTH, SALT, DEEP]);
    GUILDHALL "guildhall" Civic (14, 19) (15, 20) (2, 3) (1, 4) [Hall Tee Corner] Grand 6 R0, "split:guild/8,offices/4", "hall:hall;office", "guildmaster,clerk", "flags,statues", (1, 0, 1) ALL;
    FIRE_STATION "fire house" Civic (12, 16) (13, 16) (2, 2) (1, 3) [Corner] Bay 5 R0, "split:enginebay/7,store/3", "split:barracks/6,living/4,kitchen/3", "firefighter*4", "bell,flags,tank", (2, 0, 1) no(&[OSSU]);
    BARRACKS "barracks" Civic (14, 20) (14, 18) (2, 3) (1, 3) [Court You Box] Blank 4 R0, "split:armoury/4,barracks/7,messhall/5", "one:barracks", "soldier*6,captain", "flags,targets,weapons", (3, 1, 4) ALL;
    PRESS_HOUSE "news office" Civic (11, 15) (11, 14) (2, 3) (1, 3) [Box Row] Shop 4 R0, "split:press/6,offices/4", "one:offices", "reporter*2", "sign,crates", (0, 0, 1) no(&[HEARTH, SALT, YUKI, OSSU]);
    ORPHANAGE "foundling home" Civic (13, 18) (12, 15) (2, 3) (0, 2) [Ell Box] House 4 R0, "split:dining/5,kitchen/3,classroom/5", "one:dorm", "matron,nurse", "playground,laundry", (2, 0, 8) ALL;
    EMBASSY "embassy" Civic (13, 17) (12, 15) (2, 3) (3, 4) [Pavilions Box] Grand 5 R0, "split:lobby/5,council/6,study/4", "hall:hall;office", "envoy,clerk,guard*2", "flags,hedge", (3, 2, 2) no(&[HEARTH, SALT, DEEP]);
    TOILETS "public conveniences" Civic (6, 9) (6, 8) (1, 1) (0, 3) [Box] Blank 3 R0, "one:toilets", "", "", "bins", (0, 0, 0) ALL;

    // ---- faith
    CHAPEL "chapel" Faith (9, 11) (15, 20) (1, 1) (0, 3) [Hall Cross] Grand 7 Some(Roof::Steep), "one:chapel", "", "priest", "steeple,graves", (2, 2, 5) no(&[YUKI, OSSU, METRO, KURO]);
    CATHEDRAL "cathedral" Faith (26, 32) (44, 54) (2, 2) (3, 4) [Special] Grand 9 Some(Roof::Steep), "one:nave", "", "priest*3,choir*3", "statues", (4, 2, 3) 1 << CROWN | 1 << GRAU;
    TEMPLE "temple" Faith (18, 24) (18, 24) (1, 2) (2, 4) [Oct Cross Step Hall] Grand 7 R0, "split:temple/9,study/3", "one:study", "priest*2,acolyte*2", "statues,braziers,fountain", (4, 2, 3) no(&[HEARTH, METRO, KURO]);
    SHRINE "shrine" Faith (7, 10) (8, 11) (1, 1) (0, 4) [Box Oct] Grand 4 R0, "one:shrine", "", "priest", "lanterns,torii,flowers", (5, 2, 2) ALL;
    GRAVEYARD "graveyard" Faith (18, 26) (18, 26) (1, 1) (0, 4) [Special] Open 3 R0, "one:crypt", "", "gravedigger", "graves,trees", (0, 0, 0) ALL;
    MONASTERY "monastery" Faith (24, 30) (24, 30) (2, 2) (1, 3) [Court] Grand 5 R0, "split:chapel/7,library/6,dining/5,kitchen/4", "hall:hall;monkcell", "priest,monk*5,scribe*2", "bell,garden,graves", (3, 2, 4) no(&[METRO, KURO]);
    PAGODA "pagoda" Faith (11, 15) (11, 15) (4, 6) (2, 4) [Special] Grand 4 Some(Roof::Swept), "one:shrine", "one:shrine", "priest,acolyte", "lanterns,statues", (3, 3, 3) 1 << YUKI | 1 << KURO;

    // ---- making things
    SMITHY "smithy" Craft (9, 12) (9, 12) (1, 2) (0, 3) [Box Ell] Open 4 R0, "split:smithy/7,store/3", FLAT, "apprentice", "stack,barrels,sign,logs", (1, 0, 2) no(&[METRO]);
    JOINERY "carpenter" Craft (10, 14) (11, 14) (1, 2) (0, 3) [Box Ell] Bay 4 R0, "split:joinery/7,store/3", FLAT, "apprentice", "logs,crates,sign", (1, 0, 3) ALL;
    SAWMILL "sawmill" Craft (12, 16) (16, 22) (1, 1) (0, 2) [Hall] Open 5 R0, "one:sawmill", "", "woodcutter*3", "logs,logs,crates", (2, 1, 3) no(&[METRO, KURO, OSSU]);
    POTTERY "pottery" Craft (9, 12) (10, 13) (1, 2) (0, 3) [Box Ell] Shop 4 R0, "split:pottery/6,kilnroom/4", FLAT, "apprentice", "stack,barrels,sign", (0, 0, 2) no(&[METRO, KURO]);
    WEAVER "weaving shed" Craft (11, 15) (12, 16) (1, 2) (0, 3) [Box Hall] House 4 R0, "split:weaving/8,store/3", "one:weaving", "weaver*2", "laundry,crates", (0, 0, 3) no(&[KURO]);
    TANNERY "tannery" Craft (10, 14) (11, 14) (1, 1) (0, 2) [Ell Box] Open 4 R0, "split:tannery/8,store/3", "", "tanner", "barrels,racks", (0, 0, 5) ALL;
    FACTORY "manufactory" Craft (20, 28) (20, 28) (1, 2) (0, 3) [Hall Ell] Bay 6 Some(Roof::Saw), "split:factory/9,offices/3,store/3", "one:factory", "labourer*6,foreman", "stack,stack,crates,tank", (2, 1, 2) no(&[HEARTH, YUKI, OSSU]);
    FOUNDRY "foundry" Craft (18, 24) (18, 24) (1, 1) (0, 3) [Hall Tee] Bay 8 R0, "split:foundry/9,store/3", "", "smelter*4,foreman", "stack,stack,carts,tank", (2, 1, 2) no(&[HEARTH, YUKI]);
    WAREHOUSE "warehouse" Craft (14, 22) (16, 24) (1, 2) (0, 3) [Hall Box] Bay 6 R0, "one:warehouse", "one:warehouse", "porter*3", "crates,barrels,carts", (1, 0, 1) ALL;
    GLASSWORKS "glassworks" Craft (11, 15) (12, 15) (1, 2) (1, 3) [Box Ell] Shop 5 R0, "split:glassworks/7,store/3", FLAT, "apprentice", "stack,crates,sign", (0, 0, 2) no(&[YUKI]);
    BINDERY "papermill" Craft (11, 14) (11, 14) (1, 2) (1, 3) [Box Ell] House 4 R0, "split:papermill/6,bindery/5", FLAT, "scribe", "racks,barrels,sign", (0, 0, 3) no(&[KURO, SALT]);
    MASON "mason's yard" Craft (10, 13) (9, 12) (1, 1) (0, 3) [Ell Box] Open 4 R0, "one:masonry", "", "mason*2", "statues,blocks,carts", (1, 1, 5) ALL;
    SOAPWORKS "chandlery" Craft (9, 12) (10, 12) (1, 2) (0, 3) [Box] Shop 4 R0, "split:chandlery/7,store/3", FLAT, "apprentice", "stack,barrels,sign", (0, 0, 2) no(&[KURO, METRO]);
    LABORATORY "laboratory" Craft (13, 18) (13, 17) (2, 4) (2, 4) [Box Oct Stack] Blank 4 R0, "split:lab/6,lab/5,offices/4", "hall:hall;lab", "scholar*3,guard", "tank,dish,cables", (1, 0, 1) no(&[HEARTH, SALT, YUKI]);
    BOATYARD "boatyard" Craft (12, 16) (16, 20) (1, 1) (0, 3) [Hall] Open 6 R0, "one:boatshop", "", "shipwright*3", "nets,anchor,barrels,boats", (1, 1, 3) 1 << SALT | 1 << CROWN | 1 << YUKI | 1 << HEARTH | 1 << METRO;
    GENERATOR "power house" Works (14, 20) (14, 18) (1, 2) (0, 3) [Hall Box] Blank 7 R0, "split:boiler/8,control/3", "", "engineer*2", "stack,stack,tank,cables", (1, 1, 2) MOD | 1 << DEEP;

    // ---- the land
    BARN "barn" Farm (11, 14) (14, 19) (1, 1) (0, 3) [Hall] Bay 5 Some(Roof::Barn), "one:barn", "", "farmhand*2", "paddock,logs,vane", (1, 2, 3) no(&[METRO, KURO, OSSU]);
    STABLE "stable" Farm (9, 12) (13, 18) (1, 1) (0, 3) [Hall Ell] Open 4 R0, "one:stable", "", "groom", "paddock,barrels", (1, 1, 6) no(&[METRO, KURO]);
    COOP "hen house" Farm (6, 8) (6, 9) (1, 1) (0, 2) [Box] Blank 3 R0, "one:coop", "", "farmhand", "paddock", (0, 1, 5) no(&[METRO, KURO]);
    GRANARY "granary" Farm (8, 11) (8, 11) (2, 2) (0, 3) [Box Round Oct] Blank 4 R0, "one:granary", "one:granary", "porter", "carts,sacks", (1, 0, 1) no(&[METRO, KURO]);
    WINDMILL "windmill" Farm (9, 11) (9, 11) (4, 4) (0, 3) [Special] House 4 R0, "one:millroom", "one:store", "miller", "sails,sacks,carts", (2, 2, 2) no(&[METRO, KURO, OSSU]);
    WATERMILL "water mill" Farm (10, 13) (10, 13) (2, 2) (0, 3) [Box Ell] House 4 R0, "split:millroom/6,store/3", FLAT, "miller", "wheel,sacks,logs", (1, 2, 2) no(&[METRO, KURO, OSSU]);
    GREENHOUSE "glasshouse" Farm (9, 12) (14, 20) (1, 1) (1, 4) [Hall] House 5 Some(Roof::Vault), "one:greenhouse", "", "gardener*2", "planters,barrels", (1, 1, 1) ALL;
    APIARY "apiary" Farm (10, 14) (10, 14) (1, 1) (0, 3) [Special] Open 3 R0, "one:apiary", "", "beekeeper", "flowers", (0, 0, 0) no(&[METRO, KURO, OSSU]);
    DAIRY "dairy" Farm (10, 13) (10, 13) (1, 2) (1, 3) [Box Ell] House 4 R0, "split:dairy/7,coldroom/3", FLAT, "farmhand", "churns,sign,paddock", (1, 0, 4) no(&[KURO, OSSU]);
    WINERY "winery" Farm (12, 16) (12, 16) (1, 2) (1, 4) [Ell Box] Grand 4 R0, "split:winery/7,cellar/5", FLAT, "vintner", "barrels,vines,sign", (1, 0, 6) no(&[KURO, YUKI, DEEP]);
    FISHERY "fish market" Farm (12, 16) (10, 14) (1, 1) (0, 2) [Hall Box] Open 4 R0, "one:fishery", "", "fisher*3", "nets,barrels,crates", (1, 0, 2) no(&[OSSU, GRAU, DEEP]);
    SMOKEHOUSE "smokehouse" Farm (6, 8) (7, 9) (1, 1) (0, 2) [Box] Blank 4 R0, "one:smokehouse", "", "cook", "stack,logs,barrels", (0, 0, 2) no(&[METRO]);
    BREWERY "brewery" Farm (13, 18) (14, 18) (1, 2) (1, 3) [Ell Box Tee] Bay 6 R0, "split:brewhouse/8,cellar/4", "one:store", "brewer*2", "stack,barrels,sign,carts", (1, 0, 2) no(&[OSSU]);
    ORCHARD "orchard" Farm (18, 26) (18, 26) (1, 1) (0, 4) [Special] Open 3 R0, "one:orchard", "", "farmhand*2", "", (0, 0, 0) no(&[METRO, KURO, DEEP]);
    FIELD "field" Farm (20, 30) (18, 28) (1, 1) (0, 4) [Special] Open 3 R0, "one:field", "", "farmhand*2", "", (0, 0, 0) no(&[METRO, KURO]);
    PASTURE "pasture" Farm (20, 28) (20, 28) (1, 1) (0, 3) [Special] Open 3 R0, "one:pasture", "", "herder", "", (0, 0, 0) no(&[METRO, KURO]);

    // ---- works and ways
    WATCHTOWER "watchtower" Works (6, 8) (6, 8) (4, 6) (0, 3) [Round Box Oct] Blank 4 Some(Roof::Crown), "one:guardpost", "one:guardpost", "guard*2", "flags,braziers", (0, 0, 0) ALL;
    GATEHOUSE "gatehouse" Works (17, 21) (9, 11) (3, 3) (1, 4) [Special] Open 6 Some(Roof::Crown), "one:gate", "one:guardpost", "guard*3", "flags,braziers", (0, 0, 0) no(&[METRO, KURO]);
    LIGHTHOUSE "lighthouse" Works (9, 11) (9, 11) (7, 9) (0, 4) [Special] House 4 R0, "one:keeper", "one:store", "keeper", "barrels", (1, 1, 1) 1 << SALT | 1 << CROWN | 1 << YUKI | 1 << METRO | 1 << HEARTH;
    STATION "railway station" Works (26, 34) (16, 20) (2, 2) (1, 4) [Special] Grand 6 R0, "split:ticket/7,cafe/4,offices/4", "hall:hall;office", "porter*2,stationmaster", "clock,flags", (2, 0, 8) no(&[HEARTH, OSSU, YUKI]);
    GARAGE "machine shop" Works (12, 16) (11, 15) (1, 2) (0, 3) [Box] Bay 5 R0, "split:garage/8,office/3", FLAT, "mechanic", "bins,tank,cables", (2, 0, 1) MOD;
    BIKE_TOWER "bicycle tower" Works (17, 19) (17, 19) (4, 6) (0, 3) [Special] Open 4 R0, "one:racks", "one:racks", "attendant", "cables", (1, 0, 0) MOD;
    RADIO_MAST "radio mast" Works (9, 11) (9, 11) (1, 1) (1, 4) [Special] Blank 4 R0, "one:signal", "", "engineer", "cables", (1, 1, 1) MOD | 1 << DEEP | 1 << CROWN | 1 << SALT;
    OBSERVATORY "observatory" Works (13, 17) (13, 17) (2, 2) (2, 4) [Round Oct] Grand 5 Some(Roof::Dome), "split:library/6,study/4", "one:observatory", "scholar*2", "statues", (2, 1, 1) ALL;
    CLOCK_TOWER "clock tower" Works (7, 9) (7, 9) (6, 8) (1, 4) [Special] House 4 Some(Roof::Spire), "one:store", "one:store", "caretaker", "clock,flags", (1, 1, 1) no(&[DEEP, SALT]);
    WATER_TOWER "water tower" Works (9, 11) (9, 11) (1, 1) (0, 3) [Special] Open 4 R0, "one:tank", "", "engineer", "", (0, 0, 0) ALL;
    MINE_HEAD "mine head" Works (13, 17) (13, 17) (1, 2) (0, 3) [Special] Open 6 R0, "one:minehead", "", "miner*6,foreman", "carts,logs,crates,tank", (1, 1, 2) no(&[METRO, YUKI]);
    QUARRY "quarry" Works (26, 34) (26, 34) (1, 1) (0, 3) [Special] Open 3 R0, "one:quarry", "", "miner*4,mason", "carts", (0, 0, 0) no(&[METRO, KURO]);
    WELLHOUSE "well square" Works (9, 12) (9, 12) (1, 1) (0, 4) [Special] Open 3 R0, "one:wellyard", "", "", "", (0, 0, 0) ALL;
    ARCH "memorial arch" Works (15, 19) (8, 10) (1, 1) (2, 4) [Special] Open 9 R0, "one:monument", "", "", "flags", (1, 1, 1) no(&[HEARTH, DEEP]);
    MONUMENT "monument" Works (9, 13) (9, 13) (1, 1) (1, 4) [Special] Open 3 R0, "one:monument", "", "", "", (0, 0, 0) ALL;
    TRAM_STOP "tram stop" Works (7, 9) (5, 6) (1, 1) (0, 4) [Special] Open 3 R0, "one:stop", "", "", "", (0, 0, 0) MOD | 1 << CROWN | 1 << DEEP;
    WHARF "wharf" Works (14, 20) (18, 26) (1, 1) (0, 3) [Special] Open 4 R0, "one:wharf", "", "sailor*3,porter", "crates,barrels,nets,boats", (0, 0, 0) no(&[OSSU, DEEP, GRAU]);
    CAMP "camp" Works (14, 18) (14, 18) (1, 1) (0, 2) [Special] Open 3 R0, "one:camp", "", "wanderer*2", "", (0, 0, 0) ALL;
    RUIN "ruin" Works (12, 20) (12, 18) (1, 3) (0, 4) [Special] Open 4 R0, "one:ruin", "", "", "", (0, 0, 0) ALL;

    // ---- the largest things people have made
    MEGA_KEEP "great keep" Mega (72, 72) (72, 72) (1, 1) (4, 4) [Special] Grand 9 R0, "one:throne", "", "ruler,guard*10,servant*6,priest*2", "", (0, 0, 0) 1 << GRAU;
    MEGA_DOME "assembly dome" Mega (64, 64) (64, 64) (1, 1) (4, 4) [Special] Grand 9 R0, "one:council", "", "ruler,clerk*6,guard*6", "", (0, 0, 0) 1 << CROWN;
    MEGA_SPIRE "arcology" Mega (56, 56) (56, 56) (1, 1) (4, 4) [Special] Grand 9 R0, "one:lobby", "", "ruler,guard*8,engineer*4,clerk*8", "", (0, 0, 0) MOD;
    MEGA_HALL "harvest hall" Mega (40, 40) (70, 70) (1, 1) (3, 4) [Special] Grand 9 R0, "one:guild", "", "ruler,cook*4,farmhand*6", "", (0, 0, 0) 1 << HEARTH;
    MEGA_TEMPLE "mountain temple" Mega (64, 64) (70, 70) (1, 1) (4, 4) [Special] Grand 9 R0, "one:temple", "", "ruler,priest*6,acolyte*6", "", (0, 0, 0) 1 << YUKI;
    MEGA_PIT "the great shaft" Mega (72, 72) (72, 72) (1, 1) (3, 4) [Special] Grand 9 R0, "one:minehead", "", "ruler,miner*12,engineer*6", "", (0, 0, 0) 1 << DEEP;
    MEGA_HULK "the grounded leviathan" Mega (44, 44) (92, 92) (1, 1) (3, 4) [Special] Grand 9 R0, "one:tavern", "", "ruler,sailor*10,shipwright*4", "", (0, 0, 0) 1 << SALT;
    MEGA_ZIGGURAT "ziggurat" Mega (76, 76) (76, 76) (1, 1) (4, 4) [Special] Grand 9 R0, "one:temple", "", "ruler,priest*8,guard*6", "", (0, 0, 0) 1 << OSSU;

    // ---- the Husbandry
    HUSK_PEN "holding pens" Husk (22, 30) (20, 28) (1, 1) (0, 4) [Special] Bay 6 R0, "one:pens", "", "", "", (1, 1, 1) 1 << HUSK;
    HUSK_LINE "disassembly line" Husk (20, 26) (30, 38) (1, 1) (0, 4) [Special] Bay 8 R0, "one:line", "", "", "", (1, 1, 1) 1 << HUSK;
    HUSK_VATS "gestation hall" Husk (22, 28) (22, 28) (1, 1) (0, 4) [Special] Bay 8 R0, "one:vats", "", "", "", (1, 1, 1) 1 << HUSK;
    HUSK_RENDER "rendering works" Husk (18, 24) (18, 24) (1, 1) (0, 4) [Special] Bay 8 R0, "one:render", "", "", "", (1, 1, 1) 1 << HUSK;
    HUSK_ARCHIVE "ledger house" Husk (14, 18) (14, 18) (2, 3) (0, 4) [Special] Bay 6 R0, "one:ledger", "", "", "", (1, 1, 1) 1 << HUSK;
    HUSK_SCRAP "scrap farm" Husk (28, 36) (28, 36) (1, 1) (0, 4) [Special] Open 4 R0, "one:scrap", "", "", "", (0, 0, 0) 1 << HUSK;
    HUSK_HEART "the Granary" Husk (84, 84) (84, 84) (1, 1) (4, 4) [Special] Bay 12 R0, "one:heart", "", "", "", (0, 0, 0) 1 << HUSK;
}

pub fn builds(culture: u8, a: u16) -> bool {
    ARCHES[a as usize].who >> culture & 1 == 1
}
pub fn find(name: &str) -> Option<u16> {
    ARCHES.iter().position(|a| a.name == name).map(|i| i as u16)
}

/// Rooms and what stands in them: `civ/rooms.rs` reads this. A name is a thing, `#` a
/// workstation, `=` anything that serves that purpose and that these people have at their class
/// (the words are at the end of each line in `props!`). `S:` is laid before whoever sits at a
/// table, `T:` stands about on tops. What the poor have ends in `<0` or `<1`, what takes money in
/// `@2` or `@3`.
pub static ROOMS: &[(&str, &str)] = &[
    // home
    ("hall", "c:=rug@1 w:=coats a:=mirror a:=coatwall<1 w:=side@1 k:=plant@2 a:=wall@1 a:=walllamp?5@1 w:=tallclock?4@3 w:=curio?3@3 w:=litter?4<0 h:=hang|lamp T:=keep,=bloom@1,=paper,=lamp,=bell?5"),
    ("living", "c:=rug w:=hearth^o w:=telly?8^m c:=firepit?6 w:=couch@1 w:=easy&2 w:=bench<0 c:=kneel+ c:=low a:=wall&2@1 a:=wall<0 a:=holywall?5 a:=clock?6@1 w:=alcove w:=tallclock?4@2 w:=books?8@2 w:=shelf?6 w:=music?4@2 k:=stand@1 k:=plant@2 w:=curio?5@3 w:=gacha?3 w:=shrine?4 w:=pipe?6 w:=screen?4@2 w:=chore?3<2 w:=craft?4<1^o k:=fuel?5^o w:=litter?6<1 h:=hang|lamp T:=read,=game,=drink,=keep?6,=smoke?5,=tune?5,=sweet@2,=fruit@2,=bloom@2,=gadget?6^m,=curiotop?4@2,=pet?6,=topclock?4@2,=work?5<2,=drawing?3"),
    ("kitchen", "w:=stove w:=sink|=wash w:=worktop*2@1 w:=worktop<0 w:=cold^m w:=cupboard@1 w:=cupboard?5@2 w:=craft&2?8^o w:=cask?5^o c:=kneel|=table+ a:=kitchenwall&2@1 a:=kitchenwall?5<0 w:=pail<1 k:=broom?5 k:=bin@1 w:=cooler?5 h:=hangfood?5@1^o w:=litter?6<1 h:=hang|lamp S:=dish,=drink T:=kitchentop,=kitchentop,=bread,=brewer?6^m,=fruit?6,=larder?5,=pet?4,=topclock?3,=recipe?5"),
    ("bedroom", "c:=rug@1 w:=double@2 w:=bed*2<1 w:=side w:=store w:=chest?6@1 a:=mirror w:=dressing@2 a:=wall@1 a:=wall?6<0 k:=stand@1 w:=wash?4<2^o w:=desk+?4@2 w:=hearth?4@3^o w:=cradle?2 w:=screen?4@2 k:=plant?5@2 a:=holywall?3 a:=coatwall?4<1 w:=litter?4<1 h:=hang|lamp T:=lamp,=read,=keep,=toilet,=dressings?5,=bloom@2,=drink?4"),
    ("nursery", "c:=rug@1 w:=cradle w:=bed*2 w:=chest w:=nursery@3 c:=toy&2 a:=wall a:=wall?5@2 w:=books?4@2 h:=hang|lamp T:=toy,=toy,=plaything,=read,=lamp,=drawing"),
    ("bath", "w:=bath@1 w:=shower?5^m w:=privy w:=wash a:=mirror w:=side?6@1 w:=bidet?7@2 w:=pail<2 w:=litter?4<0 k:=plant?4@3 a:=walllamp?6@2 h:=hang|lamp T:=toilet,=toilet,=lamp?5,=bloom?4@2"),
    ("study", "c:=rug@1 w:=desk+ w:=books*2@1 w:=books<0 w:=easy@1 a:=wall&2@1 c:=globe?6@2 w:=bookstand?6 k:=bust?6@3 w:=curio?5@3 w:=hearth?3@2^o k:=stand@1 k:=bin@2 w:=files?3 h:=hang|lamp T:=lamp,=read,=paper,=desktop,=typing?7,=terminal^m,=drink?5,=curiotop?4,=smoke?4,=ledger?4"),
    ("dining", "c:=rug@2 c:=long|=kneel+*2 w:=cupboard&2 a:=wall&2 w:=tallclock?7@3 w:=hearth?5@2^o w:=screen?3@3 k:=plant?6@3 k:=stand?5@3 h:=grand@3|=hang|lamp S:=dish,=strong?7,=drink?5 T:=lamp,=bread,=fruit,=feast@2,=bloom@2,=party?4@2"),
    ("store", "w:#chest w:=supplies&3 w:barrel*2 w:sack of grain*2 w:=stores w:=cask?5 k:broom w:=litter?4<1 h:lamp T:=larder,=tool"),
    ("garret", "w:=bed w:=chest w:=seat c:=table+?6<1 a:=wallshelf a:=coatwall?5 a:=wall?6 w:=pail?6 w:=litter?7<1 h:=hang|lamp T:=lamp,=drink,=bread,=read,=keep"),
    ("flat", "c:=rug@1 w:=bed w:=stove w:=worktop w:=sink w:=cold?8^m w:=store c:=kneel|=table+ w:=desk+?4 w:=easy@1 a:=wall&2 w:=telly?7^m w:=shelf?6 w:=books?4@1 k:=stand?5@2 k:=plant?5@2 w:=gacha?2 w:=shrine?2 w:=litter?6<1 h:=hang|lamp S:=dish,=drink T:=lamp,=kitchentop,=drink,=read,=gadget?7^m,=bread,=game"),
    ("pod", "w:=bed w:=desk+ w:=telly?8^m w:=cold?5^m w:=cooler?3 a:=wall a:=walllamp?7 w:=gacha?2 w:=litter?6<1 h:lamp T:=terminal^m,=drink,=dish,=gadget,=read"),
    ("dorm", "w:=bunk* w:=lockers?7 w:=chest*2 c:=table+ a:=coatwall a:=clock?6 h:lamp*2 T:=game,=read,=drink,=bread"),
    ("servants", "w:=bed*3 w:=chest*2 a:=coatwall a:=callwall w:=wash?5 h:=hang|lamp"),
    ("lobby", "f:#clerk's desk c:=rug@2 w:=couch*2@1 w:=bench<1 k:=plant*2 a:=wall&2 a:=clock w:=easy*2@2 w:=side@1 w:=curio&2@3 w:=cooler?7 k:=bin h:=grand@3|=hang|lamp h:lamp*2 T:=read,=bloom,=lamp,=bell,=paper"),
    ("guestroom", "c:=rug@1 w:=double|=bed w:=side w:=store w:=wash a:=wall w:=chest?6 w:=dressing?5@3 a:=mirror?5 k:=stand?6@2 h:=hang|lamp T:=lamp,=drink,=toilet,=bloom?5@2"),
    ("lounge", "c:=rug@2 w:=couch*3 c:=kneel|=low+*2 w:=easy&2 a:=wall&3 k:=plant*2 w:=juke?5^m w:=music?5@2 w:=curio?7@3 w:=pipe?7 w:=screen?5 k:=stand*2 a:=garland?5 h:=cluster|=hang|lamp h:lamp T:=strong,=drink,=sweet,=game,=smoke,=party@2,=fruit@2"),
    ("office", "w:=desk+ w:=desk+?5 w:=files*2|=store w:=books a:=clock a:=wall a:=board?5 w:=easy?5@1 k:=plant@1 k:=bin w:=coats?6 w:=cooler?4 h:=hang|lamp T:=paper,=phone,=typing?7^o,=terminal^m,=drink,=desktop,=lamp,=ledger?7"),
    ("offices", "c:#clerk's desk*2 w:=files*3|=store w:=desk+*2 a:=clock a:=board?7 w:=books k:=plant w:=officework w:=cooler w:=coats?5 k:=bin h:lamp*2 T:=paper,=phone,=terminal^m,=typing^o,=drink,=desktop,=brewer?4^m,=ledger"),
    // shops
    ("bakery", "f:#till|=cakes|=cakes w:=goods a:=wallshelf*2 a:=menu c:=table+?5 k:=plant a:=wall?5@1 w:=supplies?6<1 a:=shopsign?4 h:=cluster|=hang|lamp h:lamp S:=drink,=sweet T:=bread,=sweet,=bread,=party@2"),
    ("bakehouse", "w:#baker's oven*2 w:=worktop*2 w:sack of grain*3 w:=craft&2 w:=cask c:=table w:=sink a:=kitchenwall k:broom h:=hang|lamp T:=bread,=sweet,=bread,chopping board,=kitchentop,=recipe"),
    ("butcher", "f:#butcher's block|display case|#till h:=hangfood*3 a:=wallshelf w:=cask w:=cold^m w:=pail k:broom?5 a:=menu?5 h:lamp T:=meat,=meat,hanging ham"),
    ("coldroom", "w:=supplies*2 w:barrel*2 h:=hangfood*3 w:=stores w:refrigerator*2^m a:=kitchenwall?5 h:lamp"),
    ("grocer", "f:#till|#shop counter|=cakes w:=goods*3 w:=stores w:=supplies*3 c:basket*4 w:=cask a:=menu?6 h:lamp*2 T:=fruit,=fruit,preserve jar,=weigh,=bread,=larder,=ledger?6"),
    ("general", "f:#till|#shop counter|#shop counter w:=goods*4 w:=stores*2 w:barrel*2 w:crate c:crate*2 a:=clock a:=wallshelf k:broom h:lamp*2 T:=strong,preserve jar,=weigh,=kitchentop,=tool,=bell,=ledger"),
    ("tailor", "f:#till|#shop counter w:clothes rail*3 c:tailor's dummy*2 a:=mirror w:=dressing?7@2 w:bale of cloth*2 w:=seat a:=wall?5 c:=rug@2 h:=hang|lamp h:lamp T:=work,=bell,=keep?4,=ledger?6"),
    ("sewing", "w:#tailor's table*2 w:#loom w:bale of cloth*3 w:spinning wheel^o c:tailor's dummy w:=seat*2 h:=hang|lamp T:=work"),
    ("cobbler", "f:#till|#shop counter w:#workbench w:#tanning rack w:=goods*2 w:=shoes*2 w:=seat w:barrel a:=wallshelf?6 h:lamp T:=tool,=bell,=ledger?5"),
    ("jeweller", "f:display case|#till|display case w:#jeweller's bench w:=safe a:=clock a:=mirror k:=plant c:=rug@2 w:=curio?5@3 h:=grand@3|=hang|lamp h:lamp T:=keep,=keep,=weigh,=curiotop,=ledger?5"),
    ("books", "w:bookcase* f:#till c:=table c:bookcase*2 w:=easy@1 w:=bookstand?6 k:=globe h:=hang|lamp h:lamp T:=read,=read,=paper,=lamp,=bell,=notebook?6"),
    ("florist", "f:#till w:=plant*4 c:=bloom&4 w:=goods w:barrel h:lamp T:=bloom,=bloom,watering can"),
    ("barber", "w:#barber's chair*2 a:=mirror*3 w:=seat*3 f:#till w:=cupboard w:=wash a:=wall?6 a:=clock?5 h:lamp*2 T:=toilet,=toilet,=read,=strong?3"),
    ("apothecary", "f:#till|#shop counter w:#apothecary bench w:=cupboard*2 w:=goods*2 w:=curio?3@2 a:=wallshelf?6 h:=hang|lamp h:lamp T:glassware,preserve jar,=weigh,=cure,=strong?4,=bell,=ledger?6"),
    ("toys", "f:#till w:=goods*2 w:=nursery@3 c:=table*2 c:=toy&3 a:=wall h:=hang|lamp h:lamp T:=toy,=toy,=plaything,=game"),
    ("furniture", "c:=rug w:=store w:=couch w:=easy&2 w:=books w:=chest c:=table+ w:=double|=bed w:=dressing?6@2 k:=stand&2 w:=side&2 f:#till h:=hang|lamp h:lamp*2 T:=lamp,=lamp,=bloom,=curiotop"),
    ("tools", "f:#till|#shop counter w:#workbench w:weapon rack w:=goods*2 w:barrel w:crate*2 k:broom h:lamp T:=tool,=tool,bucket,=lamp,=ledger?5"),
    ("arms", "f:#till|#shop counter w:weapon rack*4 k:suit of armour*2 c:display case w:crate a:banner?5 h:lamp*2"),
    ("pawn", "f:#till|display case w:=goods w:=stores w:=tallclock w:=music?6 w:=chest w:=store?5 a:=wall&3 a:=clock w:=safe w:=curio@2 h:=hang|lamp T:=tune,=keep,=keep,=curiotop,=phone?5,=toy,=ledger"),
    ("mart", "f:#till|service counter w:refrigerator*3^m w:=stores c:=goods*4 w:vending machine^m a:=clock w:=gacha?7 a:=shopsign k:=bin h:lamp*3 T:=canned|=drink,=read,=sweet"),
    ("electronics", "f:#till|display case w:television*3^m c:display case*2 w:=goods*2 w:arcade cabinet?4^m w:=machine a:=shopsign?5 h:lamp*2 T:=gadget,=gadget,=phone,=tune,=terminal^m"),
    ("department", "f:#till|service counter|#till w:clothes rail*3 c:tailor's dummy*2 c:display case*3 w:=goods*3 k:=plant*2 a:=mirror*2 w:=dressing?7@2 c:=rug@3 h:=grand@3|=hang|lamp h:lamp*3 T:=bloom,=toilet,=keep,=sweet?4"),
    ("perfumer", "w:=cupboard*3 c:display case*2 f:#till a:=mirror*2 w:=dressing@2 k:=votive?5 h:=hang|lamp h:lamp T:=toilet,=toilet,=bloom,glassware"),
    ("market", "r:#market stall w:=supplies*4 w:barrel*3 w:basket*4 w:=fuel?3 k:=bin h:lamp*4"),
    // tables
    ("cafe", "f:#coffee bar|=cakes|#till b:=booth|=couch*2@1 c:=kneel|=table+*3 w:=easy?5@2 a:=wall&3 a:=menu a:=clock k:=plant*2 w:=juke?8^m w:=music?5@2 k:=bin a:=shopsign?3 h:=fan?6 h:=cluster|=hang|lamp h:lamp S:=sweet,=drink T:=cloth?8,=lamp,=bloom,=bread,=read?4"),
    ("tavern", "f:#tavern bar|#tavern bar|#till w:=hearth^o w:=juke^m b:=couch*2 c:=table+*4 w:=cask*2 a:=wall&2 a:=walllamp?7 a:=menu?3 w:billiard table?4@1 w:=music?5 k:drum?3 w:=gameboard?4 k:=fuel?5^o h:=hang|lamp*2 h:lamp S:=strong,=dish?6 T:=lamp,=bread,=strong,=game,=smoke"),
    ("scullery", "w:#stove w:=sink w:=worktop*3 w:=cask w:=cold^m w:=cupboard w:=craft?6^o a:=kitchenwall&2 h:=hangfood*2 k:broom k:=bin h:lamp T:=kitchentop,=kitchentop,=plate,=bread,=meat?5,=recipe"),
    ("restaurant", "f:#till b:=booth|=couch*2?6@1 c:=table+*5 a:=wall&3 a:=menu?5 k:=plant*2 w:=music?4@2 w:=wine w:=screen?4@2 c:=rug@3 h:=grand@3|=cluster|=hang|lamp h:lamp S:=dish,=strong?7,=drink?5 T:=cloth?8,=lamp,=bread,=bloom,=fruit?3"),
    ("noodle", "f:#stove|#shop counter|#till c:=table+*2 w:=cold^m w:=stove?7 a:banner*2 a:=menu w:=cask?5^o w:=gacha?6 k:=bin h:=hang|lamp h:lamp S:=dish,=drink T:=dish,=strong,=canned?5^m"),
    ("tearoom", "c:=kneel|low table~*3 a:banner*2 w:=alcove w:=screen w:=brazier?6 k:=plant*2 w:=cupboard h:=hang|lamp h:lamp S:=drink,=sweet T:=bloom,teapot,=sweet"),
    ("foodcourt", "w:#stove*2 w:#market stall*2 c:=table+*5 w:=cooler w:vending machine?6^m k:=bin*2 a:=menu h:lamp*4 S:=dish,=drink T:=canned|=drink,=lamp?3"),
    ("messhall", "c:=long+*3 w:#stove w:=cask*2 w:=cupboard a:=clock?6 a:=coatwall?6 h:lamp*2 S:=dish,=strong?5,=drink T:=bread,=bread,=kitchentop,=lamp"),
    // night and play
    ("club", "f:#tavern bar|#tavern bar|#till k:loudspeaker*2^m w:mixing decks^m w:=music?8^o w:=couch*3 c:=low|=kneel*2 a:=walllamp*2 a:=garland?4 h:=hang|lamp h:lamp T:=strong,=strong,=canned?5^m,=smoke,=party?3"),
    ("casino", "f:#till|service counter c:card table*3 w:slot machine*^m c:=table+?8^o w:=gacha k:=plant*2 a:=wall&2 c:=rug@2 h:=grand|=hang|lamp*2 h:lamp T:=strong,=game,=smoke"),
    ("auditorium", "!stage r:=seat h:=grand|=hang|lamp*2 h:lamp*2 a:banner*4 a:=walllamp*2"),
    ("backstage", "w:=store*2 w:clothes rail*2 a:=mirror*2 w:=dressing@2 w:crate c:tailor's dummy w:=seat h:=hang|lamp T:=tune,=strong,=toilet,=dressings,=plaything"),
    ("concert", "!stage r:=seat w:=music k:drum k:harp a:banner*3 h:=grand@2|=hang|lamp h:lamp*2"),
    ("arcade", "w:arcade cabinet* c:arcade cabinet*4 w:=gacha*2 k:vending machine f:#till a:=wall&2 h:lamp*2"),
    ("bathhall", "!pool w:=bench*3 k:=plant*3 w:=statue?5@2 w:=cooler?5 w:=screen?5 a:=walllamp*2@1 h:lamp*3"),
    ("changing", "w:locker*4 w:=bench w:shower*2^m w:=basins|=wash a:=mirror a:=coatwall w:=shoes h:lamp"),
    ("gym", "c:weight bench*3 h:punchbag*2 w:locker*3 w:=bench a:=mirror*2 w:=exercise&2 w:archery target^o w:=cooler?6 a:=clock?5 h:lamp*2"),
    // civic
    ("council", "c:=long+*2 !dais w:=books*2 a:banner*3 k:flag c:=rug@2 w:=tallclock?7@2 w:=hearth?6^o h:=grand@2|=hang|lamp h:lamp T:=paper,=bell,=lamp,=read,=topclock?5,=strong?3,=ledger?7"),
    ("police", "f:#duty desk|service counter w:=bench*2 w:=files*3|=store c:#clerk's desk*2 w:locker*2 a:=clock a:=wall a:=board?6 w:weapon rack k:#notice board k:=plant w:=coats w:=officework?5 k:=bin h:lamp*2 a:=orders T:=phone,=paper,=drink,=typing^o,=terminal^m,=lamp,=ledger?4"),
    ("cells", "!cells w:=torture?6 h:lamp*2"),
    ("interrogation", "c:=table+ w:=files|=store a:=mirror w:=torture h:=hang|lamp T:=paper,=torturetop,=drink,=lamp"),
    ("armoury", "w:weapon rack*3 w:locker*3 c:crate*2 w:#workbench k:suit of armour^o h:lamp a:=orders?6"),
    ("court", "!dais r:=bench w:=books a:banner*2 a:=clock w:=torture?3 h:lamp*3"),
    ("library", "f:#clerk's desk w:bookcase* c:bookcase*4 c:=table+*2 k:=globe w:#lectern w:=bookstand k:=bust*2@2 w:=easy*2@1 c:=rug@2 h:=hang|lamp h:lamp*2 T:=read,=read,=lamp,=paper,=bell,=notebook?6"),
    ("classroom", "a:blackboard!n k:#lectern r:school desk w:=books k:=globe a:=wall&2 a:=clock h:lamp*2 T:=read,=paper,=toy?2,=fruit?2,=drawing?4"),
    ("lecture", "!dais a:blackboard!n r:=bench w:=books*2 a:=wall&2 w:=plan?5 h:lamp*3"),
    ("lab", "w:#laboratory bench*3 c:#laboratory bench w:=cupboard*2 a:blackboard a:=board?5 w:=cold?3^m w:=sink w:=plan?7 w:=cooler?4 k:=bin h:lamp*2 T:=lab,=lab,=paper,=drink?4"),
    ("reception", "f:#clerk's desk w:=bench*2 w:=couch?5@2 k:=plant*2 a:=clock a:=wall w:=files|=store w:=cooler k:=bin h:=hang|lamp h:lamp T:=read,=phone,=bell,=bloom"),
    ("ward", "w:examination bed* w:=cupboard w:=wash k:drip stand*2 w:=screen?6 a:=clock?6 h:lamp*2 T:glassware,=cure,=bloom?4"),
    ("surgery", "c:#operating table w:=cupboard*2 w:=sink k:drip stand*2 w:#apothecary bench a:=clock?5 h:lamp*2 T:glassware,=cure"),
    ("post", "f:#till|#clerk's desk w:=files*3|=store w:=bench a:=clock a:=board?6 k:post box w:=supplies w:=machine?5 h:lamp*2 T:=paper,=paper,=weigh,=wire,=phone?5,=bell"),
    ("sorting", "c:=table*2 w:=files*3|=store w:sack of grain*2 w:crate a:=clock h:lamp T:=paper,=paper,=weigh"),
    ("bankhall", "f:#till|service counter|#till|service counter c:queue post*3 k:=plant*2 a:=clock w:=bench w:#clerk's desk w:cash machine^m c:=rug@2 a:=wall&2 h:=grand@3|=hang|lamp h:lamp*2 T:=weigh,=paper,=bell,=lamp,=ledger"),
    ("strongroom", "w:#vault*2 w:safe*2 c:stack of bullion@2 h:lamp"),
    ("gallery", "a:=wall&4 a:painting* c:=statue c:display case*2 w:=bench k:=bust*2 w:=curio&2 c:queue post*2 h:lamp*2 T:=curiotop,=bloom,=keep"),
    ("museum", "c:display case*4 k:suit of armour*2 c:=globe w:=statue w:=curio&3 w:=torture a:=wall&3 w:=bench k:queue post*2 h:lamp*3 T:=curiotop,=curiotop,=read,=keep"),
    ("guild", "c:=long+*2 w:=hearth^o a:banner*4 k:suit of armour*2 w:=cupboard w:=cask*2 w:=curio?5@2 h:=grand|=hang|lamp*2 S:=dish,=strong T:=lamp,=bread,=feast@2,=curiotop?5,=bell"),
    ("enginebay", "c:handcart c:bicycle*2^m w:locker*4 w:barrel*2 w:toolbox w:bucket*3 a:=coatwall h:lamp*2"),
    ("barracks", "w:=bunk* w:locker*3 w:weapon rack c:=table+ w:=wash a:=coatwall?6 h:lamp*2 a:=orders?7 S:=dish,=strong?5 T:=game,=bread,=smoke"),
    ("press", "c:#printing press*2 w:#clerk's desk w:crate*2 w:=files|=store w:=stores a:=clock h:lamp*2 T:=read,=paper,=paper,=typing?5"),
    ("toilets", "w:=privy*3 w:=basins|=wash*2 a:=mirror k:=bin k:broom?5 h:lamp"),
    ("throne", "!throne c:=rug a:banner*6 a:=wall&2 k:suit of armour*4 w:=bench*2 w:=curio&2 k:=stand*4 w:brazier*2 h:=grand|lamp*2"),
    // faith
    ("chapel", "!altar r:pew a:banner*2 a:=holywall k:=votive*2 k:=statue w:#lectern w:=offering?5 w:=shrine?4 h:=holyhang|=grand|lamp"),
    ("nave", "!altar r:pew a:banner*6 a:=holywall&2 k:=votive*4 w:=statue*4 w:#lectern w:=music w:=shrine*2 w:=offering h:=holyhang|=grand|lamp*4"),
    ("temple", "!altar c:=rug c:floor cushion*6 k:=votive*4 w:=offering*2 w:=statue*2 w:=brazier*2 a:=holywall&2 a:banner*2 w:drum h:lamp*3"),
    ("shrine", "!altar c:=rug c:floor cushion*3 k:=votive*3 w:=offering*2 a:=holywall&2 w:=shrine h:=holyhang|lamp"),
    ("crypt", "w:coffin*4 k:=votive*2 w:=statue w:=torture?4 h:lamp"),
    ("monkcell", "w:=bed w:=desk+ w:=chest a:=holywall a:=wallshelf w:=shrine?7 h:=hang|lamp T:=read,=lamp,=holy?5"),
    // craft
    ("smithy", "w:#forge c:#anvil w:#workbench w:weapon rack w:barrel*2 w:crate w:log pile k:=fuel?6 a:=coatwall?5 h:lamp"),
    ("joinery", "c:#saw table w:#workbench*2 w:log pile w:crate w:=seat*2 w:=chest w:=store?5 k:broom h:lamp T:=tool"),
    ("sawmill", "c:#saw table*2 w:log pile*4 w:#workbench w:crate*2 k:broom h:lamp*2"),
    ("pottery", "f:#till|#shop counter w:#potter's wheel*2 w:=goods*3 w:=stores h:lamp T:=bloom,=plate,=plate,teapot"),
    ("kilnroom", "w:#kiln*2 w:log pile w:barrel*2 w:crate w:=pail h:lamp"),
    ("weaving", "w:#loom*3 w:spinning wheel*2 w:bale of cloth*3 c:=table w:=seat h:lamp*2 T:=work"),
    ("tannery", "c:#tanning rack*3 w:barrel*4 w:#workbench w:crate w:=pail h:lamp"),
    ("workshop", "w:#workbench*2 w:toolbox w:=goods*2 w:crate c:=table a:=board?4 k:broom h:lamp T:=tool,=tune?4,=gadget^m,=drink?4"),
    ("factory", "c:#workbench*3 c:#tailor's table*3 w:#generator w:crate*4 w:locker*3 w:barrel*2 a:=clock w:=cooler h:lamp*4 T:=tool"),
    ("foundry", "w:#forge*3 c:#anvil*3 w:mine cart*2 w:crate*2 w:#workbench w:locker*2 k:=fuel h:lamp*3"),
    ("warehouse", "c:crate*10 w:crate*6 w:barrel*5 w:bale of cloth*3 w:=stores*3 w:#clerk's desk w:handcart h:lamp*3 T:=shippapers,=ledger"),
    ("glassworks", "w:#kiln*2 w:#workbench f:#till|display case w:=goods*2 w:crate h:lamp*2 T:=strong,glassware,=bloom"),
    ("papermill", "w:barrel*3 w:#workbench w:bale of cloth c:=table*2 w:log pile h:lamp T:=paper,=read"),
    ("bindery", "w:#printing press w:#workbench w:=books*2 c:=table w:=stores h:lamp T:=read,=read"),
    ("masonry", "w:#workbench*2 c:=statue*2 w:=bust w:crate h:lamp T:=tool"),
    ("chandlery", "f:#till|#shop counter w:#brewing copper w:#beehive?4 w:=craft?6^o w:=goods*2 w:barrel*2 h:=hang|lamp h:lamp T:=lamp,=lamp,preserve jar"),
    ("boatshop", "c:rowing boat*2 w:#workbench*2 w:barrel*2 w:log pile w:anchor a:=coatwall h:lamp*2 T:=shippapers"),
    ("boiler", "c:#generator*3 w:locker*2 w:crate*2 w:toolbox k:=fuel h:lamp*2"),
    ("control", "w:#terminal*3 w:=deskseat|=seat*2 a:=clock w:=files|=store a:=board?6 w:=cooler?5 h:lamp"),
    // land
    ("barn", "w:haystack*3 w:#trough*3 w:sack of grain*4 w:handcart w:wheelbarrow k:milk churn w:barrel*2 h:lamp*2"),
    ("stable", "w:#trough*5 w:haystack*2 w:barrel w:bucket*2 w:sack of grain*2 h:lamp*2"),
    ("coop", "w:#nest box*5 w:sack of grain w:bucket h:lamp"),
    ("granary", "w:sack of grain*8 w:crate*3 w:barrel*2 c:sack of grain*4 h:lamp"),
    ("millroom", "c:#millstone w:sack of grain*4 w:barrel w:crate k:broom h:lamp"),
    ("greenhouse", "!beds w:watering can*2 w:barrel w:#compost bin h:lamp*2"),
    ("dairy", "w:#cheese press*2 w:milk churn*3 w:=goods w:=worktop w:=craft?6^o f:#till h:lamp T:=larder,=larder,bucket"),
    ("winery", "f:#till|#tavern bar w:#brewing copper w:=wine*3 c:=table+*2 w:=cask*3 w:=press h:=hang|lamp h:lamp S:=strong T:=strong,=larder,=bread,=ledger?5"),
    ("cellar", "w:=cask*4 w:barrel*2 w:=wine*2 w:crate*2 w:=press?5 h:lamp T:=strong"),
    ("fishery", "w:#butcher's block*2 r:#market stall w:barrel*4 w:crate*3 h:=hangfood*2 h:lamp*2 T:fish,fish"),
    ("smokehouse", "h:=hangfood*6 c:brazier w:barrel w:log pile h:lamp"),
    ("brewhouse", "c:#brewing copper*3 w:barrel*6 w:sack of grain*3 w:crate h:lamp*2"),
    // works
    ("guardpost", "w:weapon rack w:=seat*2 c:=table w:=cask w:=bed?5 w:=brazier?5 a:=coatwall h:=hang|lamp a:=orders T:=game,=strong,=bread,=lamp"),
    ("keeper", "w:=bed w:=stove w:=desk w:=cask w:=cupboard c:=kneel|=table+ a:=clock a:=coatwall h:=hang|lamp S:=dish,=drink T:=read,=lamp,=topclock,=smoke,=shippapers?6"),
    ("ticket", "f:#till|service counter|#till w:=bench*4 a:=clock*2 k:=plant*2 k:vending machine^m a:=wall&2 k:=bin*2 h:=grand@2|=hang|lamp h:lamp*3 T:=read,=paper,=bell,=shippapers?4"),
    ("garage", "c:gear-wheel table c:bicycle*2 w:#workbench*2 w:#saw table?5 w:toolbox w:locker*2 w:barrel w:crate h:lamp*2"),
    ("signal", "w:#terminal*2^m w:#clerk's desk^o w:=files|=store a:=clock w:#generator w:=seat h:lamp T:=tune?3,=phone,=wire,=paper"),
    ("observatory", "c:telescope w:=books*3 w:=desk+ k:=globe w:=cupboard w:=curio@2 w:=plan h:lamp T:=read,=paper,=desktop,=curiotop"),
    ("studio", "c:easel*3 w:=table*2 a:=wall&4 w:=cupboard w:=seat*2 k:=stand c:=rug h:lamp T:=bloom,=strong,=fruit,=curiotop"),
    // where androids are made, shown, mended and taken apart (`own/machina.rs`)
    ("showroom", "f:#till|service counter c:showroom plinth*2^m w:arm on a stand*2^m w:=easy?6 k:=plant a:=wall&2 h:lamp*2 T:=read,=gadget"),
    ("headroom", "w:head rack*3^m w:waking frame^m w:#terminal h:lamp T:=read"),
    ("fitters", "w:assembly bench*2^m w:#workbench w:diagnostic frame^m w:charging post*2^m k:drum of oil with a pump^m w:tool trolley^m h:lamp*2 T:=tool"),
    ("assembly", "c:conveyor*2^m w:#workbench*2 w:assembly bench*2^m w:rack of arms^m w:rack of legs^m w:tool trolley^m h:lamp*3 T:=tool"),
    ("partstore", "w:rack of arms^m w:rack of legs^m w:rail of bodies^m w:cabinet of small parts*2^m w:bin of parts*2^m h:lamp"),
    ("charging", "w:charging post*5^m w:rack of cells*2^m w:=desk+ h:lamp"),
    ("partsyard", "c:heap of arms and legs*2^m k:heap of heads^m w:pressed bale*3^m w:bin of parts*2^m"),
    ("crusher", "c:crusher^m w:pressed bale*3^m w:#generator k:drum of oil with a pump^m h:lamp*2"),
    ("rackhall", "w:head rack*6^m w:#clerk's desk h:lamp*2"),
    ("partsorting", "c:conveyor^m w:bin of parts*4^m w:#workbench*2 w:tool trolley^m h:lamp*2"),
    ("partshop", "f:#till|service counter w:wanted-parts board^m w:platform scale^m w:cabinet of small parts^m w:rack of arms^m h:lamp*2 T:=paper"),
];

pub fn recipe(room: &str) -> &'static str {
    ROOMS.iter().find(|r| r.0 == room).map_or("h:lamp", |r| r.1)
}

/// How each people names a place, where it differs from the plain word.
/// What goes over the door after somebody's name: a carpenter keeps a carpentry.
pub fn over_the_door(a: u16, culture: u8) -> &'static str {
    match a {
        JOINERY => "carpentry",
        TAILOR => "tailoring",
        BARBER => "barbershop",
        JEWELLER => "jewellery",
        GROCER => "grocery",
        BUTCHER => "butchery",
        FLORIST => "flowers",
        TOOLSHOP => "ironmongery",
        COBBLER => "leather goods",
        PAWN => "pawn shop",
        ARMS => "arms",
        ELECTRONICS => "electronics",
        FURNITURE => "furniture",
        _ => title(a, culture),
    }
}
/// With a word before it: a bakery, an inn, the Stack.
pub fn some(name: &str) -> String {
    if name.starts_with("the ") || name.starts_with(char::is_uppercase) { name.to_string() } else { format!("{} {name}", if name.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" }) }
}
pub fn title(a: u16, culture: u8) -> &'static str {
    match (a, culture) {
        (WATCH_HOUSE, METRO) => "police precinct",
        (WATCH_HOUSE, KURO) => "security koban",
        (WATCH_HOUSE, GRAU) => "garrison house",
        (WATCH_HOUSE, OSSU) => "house of wardens",
        (WATCH_HOUSE, CROWN) => "gendarmerie",
        (TOWN_HALL, YUKI) => "elders' hall",
        (TOWN_HALL, OSSU) => "house of measures",
        (TOWN_HALL, METRO) => "city hall",
        (TOWN_HALL, KURO) => "district office",
        (TOWN_HALL, SALT) => "captains' hall",
        (TOWN_HALL, DEEP) => "shift hall",
        (TAVERN, METRO) => "bar",
        (TAVERN, KURO) => "izakaya",
        (TAVERN, YUKI) => "sake house",
        (TAVERN, OSSU) => "wine court",
        (INN, YUKI) => "ryokan",
        (INN, OSSU) => "caravanserai",
        (CLINIC, METRO | KURO) => "clinic",
        (PHARMACY, METRO | KURO) => "pharmacy",
        (BATHHOUSE, YUKI) => "onsen",
        (BATHHOUSE, OSSU) => "cistern baths",
        (SHRINE, HEARTH) => "wayside altar",
        (SHRINE, METRO) => "chapel of rest",
        (CLUB, CROWN) => "cabaret",
        (FACTORY, METRO | KURO) => "factory",
        (LODGING, KURO) => "capsule hostel",
        (GENERAL, METRO) => "corner store",
        (BARRACKS, KURO) => "security compound",
        (SCHOOL, YUKI) => "terakoya",
        (THEATRE, METRO | KURO) => "cinema",
        (THEATRE, YUKI) => "noh stage",
        (MEGA_SPIRE, METRO) => "Meridian Spire",
        (MEGA_SPIRE, KURO) => "the Kurogane Needle",
        _ => ARCHES[a as usize].name,
    }
}

#[cfg(test)]
mod tests {
    /// Whatever somebody new in a town looks for has a picture of its own on the map, and every picture can be drawn.
    #[test]
    fn every_house_has_its_sign() {
        use super::*;
        for (a, q) in ARCHES.iter().enumerate() {
            let s = house_sign(a as u16);
            assert!(!s.is_empty() || ARCHES[kin(a as u16) as usize].cat == Cat::Home, "{} is just a house on the map", q.name);
            assert!(s.is_empty() || crate::world::glyph::names().any(|n| n == s), "{} asks for a picture called {s}", q.name);
        }
        let signs: std::collections::HashSet<&str> = [WATCH_HOUSE, CLINIC, ARMS, BAKERY, TAVERN, BANK, TAILOR, BOOKSHOP, TOWN_HALL, HOTEL, FIRE_STATION, POST_OFFICE].into_iter().map(house_sign).collect();
        assert_eq!(signs.len(), 12, "two that one looks for look the same");
        // what only one people builds is found by what it stands for
        assert!(ARCHES.iter().enumerate().any(|(a, q)| q.own.is_some_and(|o| o.like == WATCH_HOUSE) && house_sign(a as u16) == "cuffs"));
    }

    use super::*;
    #[test]
    fn every_people_builds_at_least_eighty_things() {
        for c in 0..9u8 {
            let n = (0..COUNT as u16).filter(|a| builds(c, *a)).count();
            eprintln!("{:14} {n}", PEOPLES[c as usize]);
            assert!(n >= 80, "{} only {n}", PEOPLES[c as usize]);
        }
    }
}
