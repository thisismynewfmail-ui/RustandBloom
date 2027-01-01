//! Badges: how a stranger knows from across the street what a place is.
//!
//! A people dresses all its walls alike, so that a watch house, a library and a dentist would pass for one another.
//! Two things put that right, on top of whatever the people did (`face::crown_it`): a picture of the trade, drawn once
//! in small squares and made up in what each people makes signs of, and the things without which the place would not
//! be that place: bars, a hose tower, a cross on a mast.
//!
//! Nothing here stands before a door or a lit window, leans on a neighbour or leaves the plot. What goes on a wall or on
//! the ground is asked for with `Dresser::hang`, which sees to it.

use super::{peak, seat};
use crate::civ::arch::*;
use crate::civ::canvas::*;
use crate::civ::mover::{Motion, Mover};
use crate::civ::shell::{Front, Shell, Wing};
use crate::civ::style::*;
use crate::rng::Rng;
use crate::world::block::*;
use crate::world::props::p;
use std::sync::OnceLock;

/// Something a kind of place is known by, besides its picture.
type Give = fn(&mut Dresser);
/// What each kind shows the street: a picture off the sheet, and what else gives it away.
#[rustfmt::skip]
const SHOWS: &[(u16, &str, &[Give])] = &[
    (LODGING, "bed", &[]), (LOFT, "palette", &[]),
    (BAKERY, "loaf", &[]), (BUTCHER, "ham", &[]), (GROCER, "apple", &[]), (GENERAL, "kettle", &[]),
    (TAILOR, "scissors", &[]), (COBBLER, "boot", &[]), (JEWELLER, "ring", &[bars]), (BOOKSHOP, "books", &[spines]),
    (FLORIST, "flower", &[]), (BARBER, "pole", &[pole]), (PHARMACY, "mortar", &[]), (TOYSHOP, "bear", &[]),
    (FURNITURE, "chair", &[]), (TOOLSHOP, "key", &[]), (ARMS, "swords", &[bars]), (PAWN, "balls", &[bars]),
    (MART, "always", &[]), (ELECTRONICS, "telly", &[]), (DEPARTMENT, "gift", &[canopy]), (MARKET_HALL, "basket", &[]),
    (CAFE, "cup", &[lamps]), (TAVERN, "tankard", &[lamps]), (INN, "moon", &[lamps]),
    (HOTEL, "trunk", &[canopy, lamps]), (RESTAURANT, "fork", &[lamps]), (NOODLES, "bowl", &[lamps]),
    (TEAHOUSE, "teapot", &[lamps]), (STREETFOOD, "skewer", &[lamps]),
    (CLUB, "glass", &[bulbs]), (CASINO, "dice", &[bulbs, canopy]), (THEATRE, "masks", &[bulbs]),
    (MUSIC_HALL, "notes", &[bulbs]), (ARCADE, "stick", &[]), (BATHHOUSE, "bath", &[steam, towels]),
    (GYM, "weights", &[]),
    (TOWN_HALL, "arms", &[drapes]), (WATCH_HOUSE, "shield", &[cage, bars, lookout]),
    (PRISON, "lock", &[slits, gibbets]), (COURTHOUSE, "scales", &[drapes]), (LIBRARY, "book", &[spines]),
    (SCHOOL, "abc", &[]), (ACADEMY, "owl", &[spines]), (HOSPITAL, "", &[litter, mast]), (CLINIC, "heart", &[]),
    (POST_OFFICE, "envelope", &[loft]), (BANK, "coin", &[bars, vault]), (MUSEUM, "skull", &[ribs]),
    (GUILDHALL, "hive", &[drapes]), (FIRE_STATION, "flame", &[red_doors, hoses]),
    (BARRACKS, "helmet", &[sentries, drapes]), (PRESS_HOUSE, "paper", &[]), (ORPHANAGE, "horse", &[]),
    (EMBASSY, "globe", &[sentries, drapes]), (TOILETS, "couple", &[]),
    (SMITHY, "anvil", &[]), (JOINERY, "saw", &[great_doors]), (SAWMILL, "blade", &[]), (POTTERY, "jug", &[kiln]),
    (WEAVER, "spool", &[dyed]), (TANNERY, "hide", &[hides]), (FACTORY, "gear", &[great_doors, hoist]),
    (FOUNDRY, "pot", &[great_doors]), (WAREHOUSE, "crate", &[great_doors, hoist]), (GLASSWORKS, "goblet", &[kiln]),
    (BINDERY, "scroll", &[papers]), (MASON, "arch", &[]), (SOAPWORKS, "candle", &[]), (LABORATORY, "flask", &[steam]),
    (BOATYARD, "ship", &[]), (GENERATOR, "bolt", &[steam]), (GARAGE, "spanner", &[great_doors, hoist]),
    (STABLE, "shoe", &[]), (COOP, "hen", &[]), (GRANARY, "wheat", &[hoist]), (WATERMILL, "wheel", &[]),
    (GREENHOUSE, "leaf", &[]), (DAIRY, "cheese", &[]), (BARN, "cow", &[barn_doors, hoist]), (WINERY, "grapes", &[]),
    (FISHERY, "fish", &[]), (SMOKEHOUSE, "smoked", &[]), (BREWERY, "barrel", &[great_doors, still]),
    (WATCHTOWER, "eye", &[beacon]), (OBSERVATORY, "saturn", &[telescope]),
];
/// Pictures of things that go round, and do.
const TURN: [&str; 3] = ["gear", "blade", "wheel"];

/// Is there a picture for that trade?
pub fn shown(kind: u16) -> bool {
    SHOWS.iter().any(|q| q.0 == kind && !q.1.is_empty())
}

/// The pictures, each under its name, one square to a block. A dot is the dark ground of a sign and a comma the pale
/// one, and a picture keeps to one of them; the letters are colours, in `INKS`.
const SHEET: &str = "
shield   arms     lock   heart    mortar  coin   helmet   hive   globe  paper    books  cross    couple   envelope
bbbbbbb  yyyyyyy  .sss.  .......  ...nn   .yyy.  ...r...  ..y..  .bgb.  wwwwwww  rrrrr  ,ggggg,  .w...w.  rrrrrrr
bbbybbb  ybbywwy  s...s  .rr.rr.  yyyyy   yyoyy  ..rrr..  .yyy.  bggbb  wkkkkkw  .wwwr  gggwggg  .......  wrrrrrw
bbyyybb  ybbywwy  yyyyy  .rrrrr.  yygyy   yoooy  .sssss.  .nnn.  bbgbg  wwwwwww  bbbbb  gggwggg  bbb.rrr  wwrrrww
byyyyyb  yyyyyyy  yykyy  .rrrrr.  ygggy   yyoyy  sssssss  yyyyy  bgbgg  wkkwbbw  bwww.  gwwwwwg  bbb.rrr  wwwrwww
bbyyybb  ywwybby  yyyyy  ..rrr..  yygyy   .yyy.  skkkkks  nnnnn  .bbg.  wwwwbbw  ggggg  gggwggg  bbb.rrr  wwwwwww
bbybybb  ywwybby         ...r...  .yyy.          sssksss  yykyy         wwwwwww  .wwwg  gggwggg  .b..rrr  wwwwwww
.bbbbb.  .ywyby.         .......                 sssksss                                ,ggggg,  .b...r.
..bbb..  ..yyy..                                 .sssss.

scales     book      abc          owl      skull      flame    horse     loaf     ham     apple  kettle  scissors
....y....  rrrrrrr.  rrr.bb..ggg  n.....n  ..wwwwww.  ...r...  ,,,,,nn,  ,nnnnn,  ..pp..  ...g.  .sss..  s.....s
.yyyyyyy.  ryrrryrw  r.r.b.b.g..  nn...nn  .wwkkwwww  ...rr..  ,n,,nnnn  nynynyn  .prrp.  ..ng.  .s.s..  ss...ss
.y..y..y.  rrrrrrrw  rrr.bb..g..  nnnnnnn  wwwkkwwww  .r.rrr.  n,,,nnkn  nnynynn  prrrrp  .rrr.  sssss.  .ss.ss.
y.y.y.y.y  rrryrrrw  r.r.b.b.g..  nyynyyn  wwwwwwwkw  .rrrorr  nnnnnn,,  nnnnnnn  .prrp.  rwrrr  ssssss  ..sss..
yyy.y.yyy  rryyyrrw  r.r.bbb.ggg  nykykyn  wwwwwwwww  rrroorr  ,nnnnn,,  ,nnnnn,  .wpp..  rrrrr  sssss.  .rr.rr.
.y..y..y.  rrryrrrw               nyynyyn  www......  rrooyor  ,n,,,n,,           ww....  .rrr.  .sss..  r.r.r.r
....y....  rrrrrrrw               nnnonnn  w.w.w.w..  .royyr.  r,,,,,r,                                  rrr.rrr
..yyyyy..  ryrrryrw               nwwwwwn  .w.w.w.ww  ..yyo..  ,rrrrr,,
           .wwwwwww               .n...n.  wwwwwwww.

boot   ring   flower  pole   bear   chair  key    swords   balls    always   telly   gift     basket  cup
nn,,,  .bbb.  .r.r.   yyyyy  n,,,n  n,,,   .yyy.  s.....s  nnnnnnn  ggg.g.g  s...s.  .rr.rr.  ,nnn,   .w..w..
nn,,,  .bwb.  rrrrr   .rwb.  nnnnn  n,,,   .y.y.  .s...s.  .n.n.n.  ..g.g.g  .s.s..  ..rrr..  n,,,n   ..w..w.
nnn,,  ..b..  .ryr.   .wbw.  nknkn  nrrr   .yyy.  ..s.s..  yy.n.yy  ggg.ggg  nnnnnn  bbbrbbb  rrgyy   rrrrr..
nnnnn  .yyy.  rrrrr   .bwr.  nwkwn  nnnn   ..y..  y..s..y  yy.n.yy  g.....g  nbwbyn  bbbrbbb  nnnnn   rrrrrrr
nnnnn  y...y  .r.r.   .wrw.  ,nwn,  n,,n   ..yy.  .ys.sy.  ...n...  ggg...g  nbbbnn  rrrrrrr  nynyn   rrrrr.r
kk,kk  y...y  ..g..   .rwb.         n,,n   ..y..  .n.y.n.  ..yyy..           nnnnnn  bbbrbbb  ,nnn,   rrrrrr.
       .yyy.  .ggg.   yyyyy                ..yy.           ..yyy..                   bbbrbbb          .rrr...
                                                                                                      wwwwwww

tankard   moon    bed       trunk  fork      bowl     teapot      skewer  glass  dice   masks        notes   stick
.ww.ww..  .yyy..  n,,,,,,n  ,nnn,  ........  ....n.n  ..........  .n.     p...r  rrrrr  wwwww.yyyyy  .yyyyy  .rrr.
wwwwwww.  yy..w.  nww,,,,n  ,n,n,  .s.s.ss.  ...n.n.  ....g.....  rrr     ppppp  rwrwr  wkwkw.ykyky  .y...y  .rwr.
yyyyyyyy  y..www  nwwrrrrn  nnnnn  .s.s.ss.  .yyyyy.  ..ggggg...  rrr     .ppp.  rrrrr  wwwww.yyyyy  .y...y  .rrr.
yyyyyy.y  y...w.  nrrrrrrn  nyyyn  .sss.ss.  yywywyy  .gggggg.g.  .n.     ..p..  rwrwr  kwwwk.ykkky  .y...y  ..s..
yyyyyy.y  yy....  nnnnnnnn  nnnnn  ..s...s.  rrrrrrr  .gggggggg.  yyy     ..p..  rrrrr  wkkkw.kyyyk  yy..yy  ..s..
yyyyyyyy  .yyyy.  n,,,,,,n  nnnnn  ..s...s.  rwrwrwr  .g.ggggg..  yyy     .ppp.         .www...yyy.  yy..yy  nnnnn
yyyyyy..                           ..s...s.  .rrrrr.  ...ggg....  .n.                                        nnnnn

bath       weights    anvil       saw          blade      jug    spool  hide     gear       pot       crate  goblet
.r..r..r.  .........  ..........  ...........  .s..s..s.  ,nnn,  nnnnn  n,,,,,n  ...sss...  ..s.s...  nnnnn  b...b
..r..r..r  .s.....s.  ....oo....  ........nn.  ..sssss..  n,n,n  .rrr.  nnnonnn  .s.sss.s.  .s...s..  nyynn  bbwbb
.r..r..r.  ss.....ss  ....oo....  .ssssssnnn.  .sssssss.  ,yyy,  .rwr.  ,nnonn,  ..sssss..  sssssss.  nynyn  .bbb.
r..r..r..  sssssssss  .ssssssss.  .ssssssn.n.  .sss.sss.  ,nnn,  .rrr.  ,nnonn,  ssss.ssss  sooyoos.  nnyyn  ..b..
r.......r  ss.....ss  ..sssssss.  .ssssssnnn.  sss.y.sss  ,yyy,  nnnnn  ,nnonn,  sss...sss  sosoooss  nnnnn  ..b..
rr.....rr  .s.....s.  ....sss...  .s.s.s.....  .sss.sss.  ,,n,,         nnnonnn  ssss.ssss  .sssss..         .bbb.
.rrrrrrr.  .........  ...sssss..  ...........  .sssssss.                n,,,,,n  ..sssss..
..rrrrr..                                      ..sssss..                         .s.sss.s.
                                               .s..s..s.                         ...sss...

scroll  arch   candle  flask  ship     bolt   spanner  cow        shoe   hen     wheat    leaf   cheese  grapes
nnnnnn  .wyw.  ..o..   .www.  ...n...  ..yyy  s..s     w.......w  s...s  ..r...  y.y.y.y  ..ggg  ...yy.  ...n.gg
.wkkw.  wwyww  ..y..   ..w..  ...nw..  .yyy.  s..s     wwnnnnnww  s...s  .ww..w  yyyyyyy  .ggyg  .yyyyy  ...ngg.
.wwww.  ww.ww  .www.   .w.w.  .w.nww.  yyyyy  ssss     .nknnnkn.  s...s  oww.ww  .yyyyy.  gggyg  yyyoyy  .bbbbb.
.wkkw.  w...w  .www.   .wgw.  ww.nwww  ...yy  .ss.     .nnnnnnn.  ss.ss  .wwwww  ..rrr..  ggygg  yyyyyy  .bwbbb.
.wwww.  w...w  .www.   wgggw  ...n...  ..yy.  .ss.     ..nnnnn..  .sss.  .wwww.  ..yyy..  .yggg  yoyyoy  .bbbbb.
nnnnnn  w...w  nnnnn   wwwww  bbbbbbb  .yy..  .ss.     ..ppppp..         ..o.o.  .yyyyy.  y....          ..bbw..
                              .bbbbb.  .y...  ssss     ..pkpkp..                 y.yyy.y                 ...b...
                                                       ..ppppp..

fish     barrel  smoked   wheel      eye      saturn     palette
.ooo..o  ,nnn,   ...b...  ,,nnnnn,,  .wwwww.  ...yyy...  ,nnnnn,
okoooo.  sssss   ..bbb..  ,n,,n,,n,  wwbbbww  ..yyyyy.o  nrnbnnn
ooooooo  nnnnn   ..bkb..  n,n,n,n,n  wbbkbbw  ..yyyyoo.  nnnnngn
.ooo..o  nnynn   ..bbb..  n,,nnn,,n  wwbbbww  .oyyooy..  nynnnnn
         nnnnn   ...b...  nnnnnnnnn  .wwwww.  o.ooyyy..  nnwnn,n
         sssss   ..b.b..  n,,nnn,,n           ...yyy...  ,nnnn,,
         ,nnn,   o..r..o  n,n,n,n,n
                 oorroro  ,n,,n,,n,
                 .rryrr.  ,,nnnnn,,";
/// The two grounds, then yellow, red, blue, green, white, black, brown, grey, orange, pink.
const INKS: &str = ".,yrbgwknsop";

struct Picture {
    name: &'static str,
    w: i32,
    rows: Vec<&'static [u8]>,
}
/// The sheet cut up.
fn pictures() -> &'static [Picture] {
    static ALL: OnceLock<Vec<Picture>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut v = vec![];
        for strip in SHEET.trim_matches('\n').split("\n\n") {
            let (head, body) = strip.split_once('\n').unwrap_or((strip, ""));
            let starts: Vec<usize> = head.char_indices().filter(|(i, q)| *q != ' ' && (*i == 0 || head.as_bytes()[i - 1] == b' ')).map(|q| q.0).collect();
            for (k, a) in starts.iter().enumerate() {
                let cut = |l: &'static str| l.get(*a..starts.get(k + 1).map_or(l.len(), |b| (*b).min(l.len())).max(*a)).unwrap_or("").trim_end();
                let rows: Vec<&[u8]> = body.lines().map(|l| cut(l).as_bytes()).filter(|l| !l.is_empty()).collect();
                v.push(Picture { name: cut(head), w: rows.first().map_or(0, |l| l.len() as i32), rows });
            }
        }
        v
    })
}

/// How the board under a picture is cut.
#[derive(Clone, Copy, PartialEq)]
enum Cut {
    /// square, for a frame to go round
    Square,
    /// the same a size larger, with the corners off
    Soft,
    Round,
    /// a finger's breadth outside the picture, whatever shape that is
    Close,
}
/// What a people makes its signs of, and what it puts round them.
struct Hand {
    /// in the order of `INKS`
    paint: [Id; 12],
    cut: Cut,
    /// what the frame wants under the board and over it
    foot: i32,
    head: i32,
    frame: fn(&mut Dresser, Board),
}
#[rustfmt::skip]
static HANDS: [Hand; 9] = [
    // boards somebody painted, in the Hearthvale
    Hand { paint: [DARK_OAK, SIDING_WHITE, SIDING_YELLOW, SIDING_RED, SIDING_BLUE, SIDING_GREEN, SIDING_WHITE, SIDING_BLACK, TEAK, GREY_WOOD, TILE_TERRACOTTA, PLASTER_PINK], cut: Cut::Square, foot: 1, head: 2, frame: painted },
    // stone and enamel, carved and gilded, in the Crownlands
    Hand { paint: [BLACK_MARBLE, ASHLAR_WHITE, GILT, CLAD_RED, GLAZED_LAPIS, GLAZED_GREEN, MARBLE, BLACK_MARBLE, COPPER, IRON, BRASS, ASHLAR_ROSE], cut: Cut::Square, foot: 1, head: 3, frame: carved },
    // a box with a light in it, in Meridian
    Hand { paint: [CLAD_BLACK, LAMP, LAMP_WARM, CLAD_RED, CLAD_BLUE, TILE_TEAL, LAMP, CLAD_BLACK, CORTEN, STEEL, COPPER, PLASTER_PINK], cut: Cut::Soft, foot: 1, head: 0, frame: boxed },
    // tubes and screens, in Kurogane
    Hand { paint: [CLAD_BLACK, CLAD_BLACK, NEON_YELLOW, NEON_RED, POLICE_LAMP, NEON_FRAME, LAMP, CLAD_BLACK, LAMP_WARM, LAMP_TUBE, EMBER, NEON_PINK], cut: Cut::Close, foot: 1, head: 0, frame: tubed },
    // iron with the picture cut out of it and a fire behind, in Grauholt
    Hand { paint: [STEEL_DARK, STEEL_DARK, LAMP_WARM, EMBER, IRON, EMBER, LAMP_WARM, STEEL_DARK, EMBER, LAMP_WARM, EMBER, LAMP_WARM], cut: Cut::Close, foot: 0, head: 2, frame: pierced },
    // cloth hung between lacquered posts, in Yukimori
    Hand { paint: [DAMASK_BLUE, SAILCLOTH, PLASTER_YELLOW, RED_LACQUER, CLAD_BLUE, SIDING_GREEN, PLASTER_WHITE, LACQUER_BLACK, TEAK, ROOF_ZINC, MESA_OCHRE, PLASTER_PINK], cut: Cut::Square, foot: 1, head: 2, frame: hung },
    // the end of a boiler, in the Deepworks
    Hand { paint: [RIVETED, RIVETED, BRASS, EMBER, VERDIGRIS, VERDIGRIS, IRON, STEEL_DARK, COPPER, STEEL, COPPER, COPPER], cut: Cut::Round, foot: 1, head: 1, frame: riveted },
    // planks off a wreck, in the Saltmarch
    Hand { paint: [HULL_GREEN, SIDING_WHITE, SIDING_YELLOW, HULL_RED, SIDING_BLUE, SIDING_GREEN, SIDING_WHITE, TARRED, TEAK, DRIFTWOOD, TILE_TERRACOTTA, PLASTER_PINK], cut: Cut::Close, foot: 0, head: 1, frame: planked },
    // glazed tile, in Ossuun
    Hand { paint: [GLAZED_LAPIS, ADOBE_WHITE, GILT, CLAD_RED, TILE_TEAL, GLAZED_GREEN, GLAZED_WHITE, BLACK_MARBLE, TILE_TERRACOTTA, TRAVERTINE, MESA_OCHRE, ASHLAR_ROSE], cut: Cut::Square, foot: 1, head: 2, frame: glazed },
];

/// Where a picture went: the corners of its board, without the frame, and the plane it is in.
#[derive(Clone, Copy, Debug)]
struct Board {
    x0: i32,
    x1: i32,
    y0: i32,
    y1: i32,
    z: i32,
}
/// A stretch of the street front with nothing standing over it: from x to x, the plane of its wall, the storeys below.
#[derive(Clone, Copy, Debug)]
struct Brow {
    x0: i32,
    x1: i32,
    z: i32,
    f: i32,
}
/// Somewhere to hang a sign: its left end, its foot and its plane; on a wall, or up against the sky.
#[derive(Clone, Copy, Debug)]
struct Spot {
    x: i32,
    y: i32,
    z: i32,
    wall: bool,
}

struct Dresser<'a> {
    c: &'a mut Canvas,
    sh: &'a Shell,
    r: Rng,
    hand: &'static Hand,
    arch: u16,
    /// where somebody stands who is about to go in
    door: (i32, i32, i32),
    /// what is being put up hangs on a wall, and needs no legs
    held: bool,
    /// the picture, once it is up
    sign: Option<Board>,
}

/// Put its badge on a building everybody knows. What only one people builds speaks for itself.
pub fn wear(c: &mut Canvas, sh: &Shell, arch: u16, r: &mut Rng) {
    let (Some(hand), Some((_, name, gives))) = (HANDS.get(sh.st.culture as usize), SHOWS.iter().find(|q| q.0 == arch)) else { return };
    #[cfg(test)]
    if tests::BARE.get() {
        return;
    }
    let door = c.marks.iter().find(|m| m.kind == MarkKind::Entry).map_or((c.w / 2, 1, 0), |m| m.at);
    // (the furniture after us falls as it always fell)
    let mut d = Dresser { c, sh, r: r.clone(), hand, arch, door, held: false, sign: None };
    let shown = d.sketch(name);
    #[cfg(test)]
    tests::note(arch, sh.st.culture, shown);
    let _ = shown;
    for give in *gives {
        give(&mut d);
    }
}

impl Dresser<'_> {
    fn paint(&self, ink: u8) -> Id {
        let m = self.hand.paint[INKS.bytes().position(|q| q == ink).unwrap_or(0)];
        if m == GILT && self.sh.st.tier < 2 { BRASS } else { m }
    }
    fn row(&mut self, (x0, x1): (i32, i32), y: i32, z: i32, v: State) {
        for x in x0..=x1 {
            self.c.put(x, y, z, v);
        }
    }
    /// What holds something up from `y` down: nothing, if there is a wall behind it; a post, if there is roof not far below;
    /// or an arm back to the building.
    fn leg(&mut self, x: i32, y: i32, z: i32, v: State) {
        if self.held || !self.open(x, y, z + 1) || !self.open(x, y + 1, z + 1) {
            return;
        }
        if let Some(n) = (0..5).find(|n| !self.open(x, y - n, z)) {
            for k in 0..n {
                self.c.put(x, y - k, z, v);
            }
            seat(self.c, x, z);
        } else if let Some(n) = (1..6).find(|n| !self.open(x, y + 1, z + n)) {
            for k in 1..n {
                self.c.put(x, y + 1, z + k, st(id(v), shape::BEAM_Z));
            }
        }
    }
    /// A brace from the back of something down to the roof behind it, if it would get there.
    fn brace(&mut self, x: i32, y: i32, z: i32, v: State) {
        let Some(n) = (1..12).find(|k| !self.open(x, y - k, z + k)).filter(|_| !self.held) else { return };
        for k in 1..n {
            self.c.soft(x, y - k + 1, z + k, v);
            self.c.put(x, y - k, z + k, v);
        }
    }
    /// A lantern on an arm, one block out from something, to see it by.
    fn lamp(&mut self, x: i32, y: i32, z: i32, arm: State) {
        self.c.put(x, y, z - 1, arm);
        self.c.put(x, y - 1, z - 1, st(LANTERN, 1));
    }
    /// Is this cell in one of the rooms?
    fn within(&self, x: i32, y: i32, z: i32) -> bool {
        (0..self.sh.storeys()).any(|f| y > self.sh.ys[f as usize] && y <= self.sh.ys[f as usize + 1] && self.sh.mask(f, x, z))
    }

    fn glass(&self, x: i32, y: i32, z: i32) -> bool {
        let v = self.c.get(x, y, z);
        v != KEEP && fast()[id(v) as usize].kind == Kind::Glass
    }
    fn open(&self, x: i32, y: i32, z: i32) -> bool {
        matches!(self.c.get(x, y, z), KEEP | AIR)
    }
    /// The wall one sees at this height from the street.
    fn face(&self, x: i32, y: i32) -> Option<i32> {
        (0..self.c.d).find(|z| self.within(x, y, *z))
    }

    /// Where the front of the building meets the sky. Two wings with a yard between them count as one front, too.
    fn brows(&self) -> Vec<Brow> {
        let mut v: Vec<Brow> = vec![];
        for f in 1..=self.sh.storeys() {
            let from = v.len();
            let mut open: Option<Brow> = None;
            for x in 0..=self.c.w {
                let z = (0..self.c.d).find(|z| self.sh.mask(f - 1, x, *z)).filter(|z| !(-3..5).any(|k| self.sh.mask(f, x, z + k)));
                match (&mut open, z) {
                    (Some(b), Some(z)) if (b.z - z).abs() <= 1 && x == b.x1 + 1 => {
                        b.x1 = x;
                        b.z = b.z.min(z);
                    }
                    (o, z) => {
                        v.extend(o.take());
                        *o = z.map(|z| Brow { x0: x, x1: x, z, f });
                    }
                }
            }
            for i in from..v.len() {
                let a = v[i];
                if let Some(b) = v[i + 1..].iter().find(|b| (b.z - a.z).abs() <= 1).copied().filter(|b| b.x0 - a.x1 < 12) {
                    v.push(Brow { x0: a.x0, x1: b.x1, z: a.z.min(b.z), f });
                }
            }
        }
        v
    }

    /// Find the best place on the front for something so wide and so high, frame and all.
    fn place(&self, w: i32, h: i32) -> Option<Spot> {
        let mut best: Option<(f32, Spot)> = None;
        let mut offer = |s: f32, p: Spot| {
            if best.is_none_or(|q| s < q.0) {
                best = Some((s, p));
            }
        };
        let off = |x: i32| (x as f32 + (w - 1) as f32 * 0.5 - self.door.0 as f32).abs();
        // a bare wall over the door is best, if there is one: it is nearest to the people it is meant for
        for y in self.door.1 + 4..=self.sh.ys[self.sh.storeys() as usize] - h {
            for x in 0..=self.c.w - w {
                let Some(z) = self.face(x, y).filter(|z| *z > 0) else { continue };
                let bare = |q: i32, k: i32| self.face(q, k) == Some(z) && full_opaque(self.c.get(q, k, z)) && !full_opaque(self.c.get(q, k, z - 1)) && !self.glass(q, k, z - 1) && (2..=z).all(|a| self.open(q, k, z - a));
                if (y..y + h).all(|k| (x..x + w).all(|q| bare(q, k))) {
                    offer(off(x) * 0.8 + (y - self.door.1) as f32 * 0.3 - 6.0, Spot { x, y, z: z - 1, wall: true });
                }
            }
        }
        for b in self.brows() {
            let top = self.sh.ys[b.f as usize];
            let flat = self.sh.wings.iter().any(|g| g.to == b.f && matches!(g.roof, Roof::Flat | Roof::Crown) && (b.x0..=b.x1).any(|x| g.covers(x, b.z)));
            for step in 0..3 {
                let z = if flat { b.z } else { b.z - 1 } - step;
                for x in b.x0 - 2..=b.x1 + 3 - w {
                    let over = (x..x + w).filter_map(|q| peak(self.c, q, z)).max().unwrap_or(top) - top;
                    if flat && over > 4 {
                        // (a word is there already)
                        continue;
                    }
                    // against a gable it hangs on the wall; anywhere else it stands on the eaves
                    let y = top + if flat { over.max(0) + 1 } else if over > 3 { 1 } else { 0 };
                    let cells = || (y..y + h).flat_map(move |k| (x..x + w).map(move |q| (q, k)));
                    if cells().any(|(q, k)| !self.c.inside(q, k, z) || self.within(q, k, z) || (1..3).any(|a| self.within(q, k, z + a) && self.glass(q, k, z + a))) {
                        continue;
                    }
                    let lost = cells().filter(|(q, k)| (0..=2).any(|a| self.glass(*q, *k, z + a))).count() as f32;
                    offer(off(x) + (x as f32 + (w - 1) as f32 * 0.5 - (b.x0 + b.x1) as f32 * 0.5).abs() * 0.7 + b.z as f32 * 0.4 + b.f as f32 * 1.2 + step as f32 * 4.0 + lost * 0.5, Spot { x, y, z, wall: false });
                }
            }
        }
        best.map(|q| q.1)
    }

    /// The board of a picture and what is on it, `big` blocks to a square: columns from the left as one reads, rows from the
    /// bottom.
    fn board(&self, pic: &Picture, cut: Cut, big: i32) -> Vec<(i32, i32, Id)> {
        let (w, h) = (pic.w, pic.rows.len() as i32);
        let small = |i: i32, j: i32| if i >= 0 && j >= 0 && i < w && j < h { pic.rows[(h - 1 - j) as usize][i as usize] } else { 0 };
        let ink = |i: i32, j: i32| !matches!(small(i, j), 0 | b'.' | b',');
        // the ground a picture has to spare is for frames; without one the board is cut to what is drawn
        let all = || (0..h).flat_map(move |j| (0..w).map(move |i| (i, j)));
        let (x0, y0, x1, y1) = if cut == Cut::Square { (0, 0, w, h) } else { all().filter(|q| ink(q.0, q.1)).fold((w, h, 0, 0), |a, q| (a.0.min(q.0), a.1.min(q.1), a.2.max(q.0 + 1), a.3.max(q.1 + 1))) };
        let at = |i: i32, j: i32| small((i + x0 * big).div_euclid(big), (j + y0 * big).div_euclid(big));
        let drawn = |i: i32, j: i32| ink((i + x0 * big).div_euclid(big), (j + y0 * big).div_euclid(big));
        let (w, h) = ((x1 - x0) * big, (y1 - y0) * big);
        let ground = self.ground(pic);
        let (mx, my) = ((w - 1) as f32 * 0.5, (h - 1) as f32 * 0.5);
        let far = |i: i32, j: i32| (i as f32 - mx).hypot(j as f32 - my);
        let r = (0..h).flat_map(|j| (0..w).map(move |i| (i, j))).filter(|q| drawn(q.0, q.1)).map(|q| far(q.0, q.1)).fold(0.0, f32::max) + 0.75;
        let out = match cut { Cut::Round => 3 * big, Cut::Square => 0, _ => 1 };
        let mut v = vec![];
        for j in -out..h + out {
            for i in -out..w + out {
                let on = drawn(i, j) || match cut {
                    Cut::Square => true,
                    Cut::Soft => !((i < 0 || i >= w) && (j < 0 || j >= h)),
                    Cut::Round => far(i, j) < r,
                    Cut::Close => (-1..=1).any(|a| (-1..=1).any(|b| drawn(i + a, j + b))),
                };
                if on {
                    v.push((i, j, if drawn(i, j) { self.paint(at(i, j)) } else { ground }));
                }
            }
        }
        // counted from its own corner
        let (a, b) = v.iter().fold((99, 99), |q, c| (q.0.min(c.0), q.1.min(c.1)));
        v.iter().map(|c| (c.0 - a, c.1 - b, c.2)).collect()
    }
    fn ground(&self, pic: &Picture) -> Id {
        self.paint(if pic.rows.iter().any(|r| r.contains(&b',')) { b',' } else { b'.' })
    }

    fn sketch(&mut self, name: &str) -> bool {
        pictures().iter().find(|q| q.name == name).is_some_and(|q| self.show(q))
    }
    /// Hang the picture out: in its frame, or if there is no room for that, without.
    fn show(&mut self, pic: &Picture) -> bool {
        let wide = self.sh.wings.iter().map(|g| g.size().0).max().unwrap_or(0);
        if let (CROWN, Some(t)) = (self.sh.st.culture, super::letters::word(self.arch)) {
            // a picture says it better than the word somebody put up there
            if let Some(g) = self.sh.wings.iter().filter(|g| g.size().0 >= super::letters::wide(t) && !self.sh.mask(g.to, (g.x0 + g.x1) / 2, g.z0)).min_by_key(|g| (g.z0, -g.to)).filter(|_| self.wrote()) {
                super::letters::write(self.c, t, (g.x0 + g.x1) / 2, self.sh.ys[g.to as usize] + 3, g.z0 - 1, N, KEEP, Some((2, KEEP)));
            }
        }
        (self.sh.storeys() >= 5 && wide >= pic.w * 2 + 5 && self.fit(pic, self.hand.cut, false, 2)) || self.fit(pic, self.hand.cut, false, 1) || self.fit(pic, Cut::Close, true, 1) || self.fit(pic, Cut::Square, true, 1)
    }
    /// Did the Crownlands write a word on this roof (`crown::top`)?
    fn wrote(&self) -> bool {
        self.sh.st.tier >= 2 && matches!(ARCHES[self.arch as usize].cat, Cat::Play | Cat::Table | Cat::Works) || self.arch == DEPARTMENT
    }
    fn fit(&mut self, pic: &Picture, cut: Cut, bare: bool, big: i32) -> bool {
        let cells = self.board(pic, cut, big);
        let (w, h) = cells.iter().fold((0, 0), |q, c| (q.0.max(c.0 + 1), q.1.max(c.1 + 1)));
        let (side, foot, head) = if bare { (0, 0, 0) } else { (if matches!(self.hand.cut, Cut::Square | Cut::Round) { 1 } else { 0 }, self.hand.foot, self.hand.head) };
        let Some(Spot { x, y, z, wall }) = self.place(w + side * 2, h + foot + head) else { return false };
        let b = Board { x0: x + side, x1: x + side + w - 1, y0: y + foot, y1: y + foot + h - 1, z };
        // whatever of the roof was there gives way
        for k in y..y + h + foot + head {
            for q in x..x + w + side * 2 {
                for a in 0..z {
                    if !wall {
                        self.c.put(q, k, a, KEEP);
                    }
                }
                for a in z + 1..=z + 2 {
                    if self.glass(q, k, a) && !self.within(q, k, a) {
                        self.c.put(q, k, a, self.sh.st.gable);
                    }
                }
            }
        }
        let ground = self.ground(pic);
        let turns = TURN.contains(&pic.name);
        let (mx, my) = ((b.x0 + b.x1 + 1) as f32 * 0.5, (b.y0 + b.y1 + 1) as f32 * 0.5);
        let mut wheel = vec![];
        for (i, j, m) in cells {
            // (read from the street, so from high x to low)
            let (q, k) = (b.x1 - i, b.y0 + j);
            if turns && m != ground {
                wheel.push(([(q - mx.floor() as i32) as i16, (k - my.floor() as i32) as i16, 0], st(m, 0)));
            }
            self.c.put(q, k, z, st(if turns { ground } else { m }, 0));
        }
        if turns {
            self.mover((mx, my, z as f32 - 0.5), Motion::Spin { axis: 2, rate: 0.05 }, wheel);
        }
        self.held = wall;
        self.sign = Some(b);
        if !bare {
            (self.hand.frame)(self, b);
        } else {
            for q in [b.x0 + 1, b.x1 - 1] {
                self.leg(q, b.y1, z + 1, st(STEEL_DARK, shape::POST));
                self.brace(q, b.y1, z + 1, st(STEEL_DARK, shape::POST));
            }
        }
        true
    }
}

/// Between two posts, under a small roof of its own.
fn painted(d: &mut Dresser, b: Board) {
    let (s, x) = (&d.sh.st, (b.x0 - 1, b.x1 + 1));
    let (post, roof) = (if s.tier == 0 { DEAD_LOG } else { DARK_LOG }, if fast()[s.roof as usize].kind == Kind::Glass { ROOF_WOOD } else { s.roof });
    for q in [x.0, x.1] {
        for y in b.y0 - 1..=b.y1 + 1 {
            d.c.put(q, y, b.z, post);
        }
        d.leg(q, b.y0 - 2, b.z, post);
        d.brace(q, b.y1 - 1, b.z, st(post, shape::POST));
    }
    d.row((b.x0, b.x1), b.y0 - 1, b.z, DARK_OAK);
    d.row((x.0 - 1, x.1 + 1), b.y1 + 1, b.z - 1, st(roof, shape::STAIR + S as u16));
    d.row((x.0 - 1, x.1 + 1), b.y1 + 1, b.z, roof);
    d.row((x.0 - 1, x.1 + 1), b.y1 + 1, b.z + 1, st(roof, shape::STAIR + N as u16));
    d.row((x.0 - 1, x.1 + 1), b.y1 + 2, b.z, st(roof, shape::SLAB));
    for q in [x.0, x.1] {
        d.c.put(q, b.y1, b.z - 1, st(LANTERN, 1));
    }
}
/// Pilasters, a cornice, and a curved pediment with something gilt on it.
fn carved(d: &mut Dresser, b: Board) {
    let x = (b.x0 - 1, b.x1 + 1);
    let (stone, gold) = (STONE_TRIM, d.paint(b'y'));
    for q in [x.0, x.1] {
        for y in b.y0..=b.y1 {
            d.c.put(q, y, b.z, FRIEZE_GOLD);
        }
        d.leg(q, b.y0 - 2, b.z, stone);
        d.c.put(q, b.y1 + 2, b.z, st(gold, shape::POST));
        d.c.put(q, b.y1 + 3, b.z, st(gold, shape::THIN));
    }
    d.row(x, b.y0 - 1, b.z, stone);
    d.row(x, b.y0 - 1, b.z - 1, st(stone, shape::STAIR_TOP + S as u16));
    d.row(x, b.y1 + 1, b.z, stone);
    d.row(x, b.y1 + 1, b.z - 1, st(stone, shape::STAIR_TOP + S as u16));
    for q in [x.0, x.1] {
        d.c.put(q, b.y1, b.z - 1, st(LANTERN, 1));
    }
    let n = b.x1 - b.x0;
    for (k, i) in [(2, 1), (3, n / 3)] {
        for q in b.x0 + i..=b.x1 - i {
            let v = if q == b.x0 + i { st(stone, shape::STAIR + E as u16) } else if q == b.x1 - i { st(stone, shape::STAIR + W as u16) } else { stone };
            d.c.put(q, b.y1 + k, b.z, v);
        }
    }
    let mid = (b.x0 + b.x1) / 2;
    for q in mid..=mid + (n % 2) {
        d.c.put(q, b.y1 + 2, b.z, gold);
        d.c.put(q, b.y1 + 4, b.z, st(gold, shape::SLAB));
    }
    for (i, q) in (b.x0..=b.x1).enumerate() {
        if i % 3 == 1 {
            d.brace(q, b.y0 + 1, b.z, stone);
        }
    }
}
/// The board, a plate behind it, and legs.
fn boxed(d: &mut Dresser, b: Board) {
    let i = (b.x1 - b.x0) / 4;
    for q in [b.x0 + i, b.x1 - i] {
        d.leg(q, b.y0 - 1, b.z, st(STEEL_DARK, shape::POST));
        d.brace(q, b.y0 + 3, b.z, st(STEEL_DARK, shape::POST));
    }
    for y in b.y0..=b.y1 {
        for q in b.x0..=b.x1 {
            if !d.open(q, y, b.z) {
                d.c.soft(q, y, b.z + 1, st(STEEL_DARK, shape::PLATE + N as u16));
            }
        }
    }
}
/// Scaffolding, and a light bar along the foot of it.
fn tubed(d: &mut Dresser, b: Board) {
    let bar = [NEON_BAR_PINK, NEON_BAR_CYAN, NEON_BAR_VIOLET, NEON_BAR_AMBER, NEON_BAR_GREEN][d.r.below(5)];
    for q in b.x0..=b.x1 {
        if (q - b.x0) % 3 == 0 || q == b.x1 {
            for y in b.y0 - 1..=b.y1 {
                d.c.soft(q, y, b.z + 1, st(STEEL_DARK, shape::POST));
            }
            d.leg(q, b.y0 - 2, b.z + 1, st(STEEL_DARK, shape::POST));
            d.brace(q, b.y0 + 2, b.z + 1, st(STEEL_DARK, shape::POST));
        }
        d.c.soft(q, (b.y0 + b.y1) / 2, b.z + 1, st(STEEL_DARK, shape::BEAM_X));
        d.c.put(q, b.y0 - 1, b.z, bar);
    }
}
/// On two spiked posts, with a crest over it.
fn pierced(d: &mut Dresser, b: Board) {
    let iron = st(STEEL_DARK, shape::POST);
    for q in [b.x0 + 1, b.x1 - 1] {
        for y in b.y0..=b.y1 + 1 {
            d.c.soft(q, y, b.z + 1, iron);
        }
        d.leg(q, b.y0 - 1, b.z + 1, iron);
        d.brace(q, b.y1 - 1, b.z + 1, iron);
        d.c.soft(q, b.y1 + 2, b.z + 1, st(STEEL_DARK, shape::THIN));
    }
    for q in b.x0..=b.x1 {
        // (iron curls wherever the top of the plate leaves it room)
        if let Some(y) = (b.y0..=b.y1).rev().find(|y| !matches!(d.c.get(q, *y, b.z), KEEP | AIR)) {
            d.c.put(q, y + 1, b.z, st(WROUGHT, shape::PANE));
        }
    }
    let mid = (b.x0 + b.x1) / 2;
    if let Some(y) = peak(d.c, mid, b.z) {
        d.c.put(mid, y + 1, b.z, st(STEEL_DARK, shape::THIN));
    }
}
/// Two posts and a crossbeam that turns up at the ends.
fn hung(d: &mut Dresser, b: Board) {
    let x = (b.x0 - 1, b.x1 + 1);
    let s = &d.sh.st;
    let (post, cap, tip) = (if s.tier >= 2 { RED_LACQUER } else { DARK_OAK }, if s.tier >= 2 { LACQUER_BLACK } else { s.roof }, if s.tier >= 3 { GILT } else { s.roof });
    for q in [x.0, x.1] {
        for y in b.y0 - 1..=b.y1 + 1 {
            d.c.put(q, y, b.z, post);
        }
        d.leg(q, b.y0 - 2, b.z, post);
        d.brace(q, b.y1 - 1, b.z, st(post, shape::POST));
        d.c.put(q, b.y1, b.z - 1, st(PAPER_LANTERN, 1));
    }
    d.row((x.0 - 1, x.1 + 1), b.y1 + 1, b.z, cap);
    d.row((x.0 - 1, x.1 + 1), b.y1 + 2, b.z, st(s.roof, shape::SLAB));
    d.row(x, b.y1 + 1, b.z - 1, st(s.roof, shape::STAIR + S as u16));
    d.c.put(x.0 - 1, b.y1 + 2, b.z, st(tip, shape::STAIR + W as u16));
    d.c.put(x.1 + 1, b.y1 + 2, b.z, st(tip, shape::STAIR + E as u16));
    // the hem moves about, or would
    for q in b.x0..=b.x1 {
        if (q - b.x0) % 2 == 0 {
            let v = d.c.get(q, b.y0, b.z);
            d.c.put(q, b.y0 - 1, b.z, st(id(v), shape::SLAB_TOP));
        }
    }
}
/// A brass ring with rivets in it, gauges, and the pipe that keeps it warm.
fn riveted(d: &mut Dresser, b: Board) {
    let on = |d: &Dresser, q: i32, y: i32| q >= b.x0 && q <= b.x1 && y >= b.y0 && y <= b.y1 && !matches!(d.c.get(q, y, b.z), KEEP | AIR);
    let rim: Vec<(i32, i32)> = (b.y0 - 1..=b.y1 + 1).flat_map(|y| (b.x0 - 1..=b.x1 + 1).map(move |q| (q, y))).filter(|(q, y)| !on(d, *q, *y) && DIR.iter().any(|(a, k)| on(d, q + a, y + k))).collect();
    for (q, y) in rim {
        d.c.put(q, y, b.z, if q == (b.x0 + b.x1) / 2 && y > b.y1 { GAUGES } else { BRASS });
    }
    for q in [b.x0, b.x1] {
        let y = (b.y0 + b.y1) / 2;
        d.c.soft(q, y, b.z + 1, PIPES_BRASS);
        d.leg(q, y - 1, b.z + 1, st(PIPES_BRASS, shape::POST));
        d.brace(q, y + 1, b.z, st(PIPES_BRASS, shape::POST));
    }
    let q = (b.x0 + b.x1) / 2;
    for y in b.y0..=b.y1 + 2 {
        d.c.soft(q, y, b.z + 1, st(PIPES_BRASS, shape::POST));
    }
    d.c.mark(MarkKind::Smoke, q, b.y1 + 3, b.z + 1, 0);
    d.lamp(q, b.y1 + 2, b.z, st(PIPES_BRASS, shape::BEAM_Z));
}
/// Nailed to two poles, with a rope between them and a lantern on one.
fn planked(d: &mut Dresser, b: Board) {
    for q in [b.x0 + 1, b.x1 - 1] {
        for y in b.y0..=b.y1 + 1 {
            d.c.soft(q, y, b.z + 1, st(DRIFTWOOD, shape::POST));
        }
        d.leg(q, b.y0 - 1, b.z + 1, st(DRIFTWOOD, shape::POST));
        d.brace(q, b.y1 - 1, b.z + 1, st(DRIFTWOOD, shape::POST));
    }
    for q in b.x0 + 2..b.x1 - 1 {
        d.c.soft(q, b.y1 + 1, b.z + 1, st(ROPE_BALE, shape::BEAM_X));
    }
    d.c.soft(b.x1 - 1, b.y1 + 2, b.z + 1, LANTERN);
}
/// A border of rosettes, and steps along the top.
fn glazed(d: &mut Dresser, b: Board) {
    let x = (b.x0 - 1, b.x1 + 1);
    let rim = if d.sh.st.tier >= 2 { GLAZE_ROSETTE } else { TILE_TERRACOTTA };
    for q in [x.0, x.1] {
        for y in b.y0 - 1..=b.y1 + 1 {
            d.c.put(q, y, b.z, rim);
        }
        d.leg(q, b.y0 - 2, b.z, SANDSTONE_BRICK);
    }
    d.row((b.x0, b.x1), b.y0 - 1, b.z, rim);
    d.row((b.x0, b.x1), b.y1 + 1, b.z, rim);
    for q in x.0..=x.1 {
        d.c.put(q, b.y1 + 2, b.z, if (q - x.0) % 2 == 0 { SANDSTONE_BRICK } else { st(SANDSTONE_BRICK, shape::SLAB) });
        for y in b.y0 - 1..=b.y1 + 1 {
            d.c.put(q, y, b.z + 1, SANDSTONE_BRICK);
        }
        d.leg(q, b.y0 - 2, b.z + 1, SANDSTONE_BRICK);
    }
    for q in [x.0, x.1] {
        d.lamp(q, b.y1 + 1, b.z, st(BRASS, shape::BEAM_Z));
    }
    if d.held {
        return;
    }
    for (n, high) in [(1, (b.y1 - b.y0) * 2 / 3), (2, (b.y1 - b.y0) / 3)] {
        for q in [x.0 - n, x.1 + n] {
            if peak(d.c, q, b.z).is_some_and(|p| p >= b.y0 - 4 && p < b.y0) {
                for y in (b.y0 - 3..b.y0 + high).filter(|y| *y > 0) {
                    d.c.soft(q, y, b.z, SANDSTONE_BRICK);
                }
                d.c.put(q, b.y0 + high, b.z, rim);
                d.c.put(q, b.y0 + high + 1, b.z, st(SANDSTONE_BRICK, shape::SLAB));
            }
        }
    }
}

// ---------------------------------------------------------------- what else gives a place away

impl Dresser<'_> {
    /// A window, or a hole one looks in by.
    fn pane(&self, x: i32, y: i32, z: i32) -> bool {
        let v = self.c.get(x, y, z);
        self.within(x, y, z) && !full_opaque(v) && fast()[id(v) as usize].kind != Kind::Door
    }
    /// May something stand here, outside: in the plot, in nobody's way, and in nobody's light?
    fn may(&self, x: i32, y: i32, z: i32, solid: bool) -> bool {
        let wide = if matches!(self.sh.front, Front::Bay | Front::Open) { 2 } else { 1 };
        let (px, py, pz) = self.door;
        self.c.inside(x, y, z)
            && self.open(x, y, z)
            && !self.within(x, y, z)
            && !((x - px).abs() <= wide && z <= pz && y < py + 3)
            && !self.sh.doors.iter().any(|&(a, b, dir)| {
                let (dx, dz) = DIR[dir];
                let (out, side) = ((x - a) * dx + (z - b) * dz, ((x - a) * dz + (z - b) * dx).abs());
                (1..=3).contains(&out) && side <= wide && y < py + 3
            })
            && !(solid && DIR.iter().any(|(a, b)| (1..3).map(|k| (x + a * k, z + b * k)).take_while(|q| !self.c.is_solid(q.0, y, q.1)).any(|q| self.pane(q.0, y, q.1))))
    }
    fn hang(&mut self, x: i32, y: i32, z: i32, v: State) -> bool {
        let ok = self.may(x, y, z, full_opaque(v));
        if ok {
            self.c.put(x, y, z, v);
        }
        ok
    }
    /// Every pane in the outer walls below storey `n`, and the side it looks to.
    fn panes(&self, n: i32) -> Vec<(i32, i32, i32, usize)> {
        let mut v = vec![];
        for f in 0..n.min(self.sh.storeys()) {
            for z in 0..self.c.d {
                for x in 0..self.c.w {
                    for dir in (0..4).filter(|k| self.sh.mask(f, x, z) && !self.sh.attached[*k] && !self.sh.mask(f, x + DIR[*k].0, z + DIR[*k].1)) {
                        v.extend((self.sh.ys[f as usize] + 1..self.sh.ys[f as usize + 1]).filter(|y| self.glass(x, *y, z)).map(|y| (x, y, z, dir)));
                    }
                }
            }
        }
        v
    }
    /// Somewhere on the roof for a thing that reaches so far from its middle, high up and clear of the sign: the middle of it,
    /// and the highest of what it would stand on.
    fn perch(&self, reach: i32) -> Option<(i32, i32, i32)> {
        let has = |f: &str| ARCHES[self.arch as usize].feat.contains(f);
        let mid = self.sh.wings[0];
        let mut best: Option<(f32, (i32, i32, i32))> = None;
        for g in &self.sh.wings {
            for z in g.z0 + reach..=g.z1 - reach {
                for x in g.x0 + reach..=g.x1 - reach {
                    let cells = || (z - reach..=z + reach).flat_map(move |k| (x - reach..=x + reach).map(move |q| (q, k)));
                    // (nor close under the windows of a higher part)
                    let room = reach + 2;
                    if cells().any(|(q, k)| !g.covers(q, k)) || (z - room..=z + room).any(|k| (x - room..=x + room).any(|q| self.sh.mask(g.to, q, k))) {
                        continue;
                    }
                    let near = |a: i32, b: i32, far: i32| (x - a).abs() <= reach + far && (z - b).abs() <= reach + far;
                    if has("bell") && near((mid.x0 + mid.x1) / 2, (mid.z0 + mid.z1) / 2, 2) || self.c.marks.iter().any(|m| m.kind == MarkKind::Smoke && near(m.at.0, m.at.2, 0)) || self.sign.is_some_and(|b| x + reach >= b.x0 - 2 && x - reach <= b.x1 + 2 && z - reach < b.z + 6) {
                        continue;
                    }
                    let (lo, hi) = cells().filter_map(|(q, k)| peak(self.c, q, k)).fold((999, 0), |a, p| (a.0.min(p), a.1.max(p)));
                    let s = hi as f32 - (hi - lo) as f32 * 0.8 - z as f32 * 0.15 + (x - self.door.0).abs() as f32 * 0.02;
                    if best.is_none_or(|q| s > q.0) {
                        best = Some((s, (x, hi, z)));
                    }
                }
            }
        }
        best.map(|q| q.1)
    }
    /// Straight down to the roof from here.
    fn stand(&mut self, x: i32, y: i32, z: i32, v: State) {
        for k in (1..=y).rev() {
            if !self.open(x, k, z) {
                seat(self.c, x, z);
                break;
            }
            self.c.put(x, k, z, v);
        }
    }
    fn old(&self) -> bool {
        !matches!(self.sh.st.culture, METRO | KURO)
    }
    /// The wall beside the door, at the height of somebody's eyes, and how far one may go along it either way.
    fn front(&self) -> (i32, i32, i32) {
        (self.sh.wings.iter().map(|g| g.x0).min().unwrap_or(0), self.sh.wings.iter().map(|g| g.x1).max().unwrap_or(0), self.door.2)
    }
    fn mover(&mut self, at: (f32, f32, f32), motion: Motion, b: Vec<([i16; 3], State)>) {
        self.c.movers.push(Mover { at: [at.0, at.1, at.2], motion, b, props: vec![], works: false });
    }
}

/// Iron over the windows people could climb out of.
fn bars(d: &mut Dresser) {
    iron(d, 1);
}
/// A hole in the wall for every cell, too high to see out of.
fn slits(d: &mut Dresser) {
    for f in 0..d.sh.storeys() {
        let top = d.sh.ys[f as usize + 1] - 2;
        for z in 0..d.c.d {
            for x in 0..d.c.w {
                for dir in (0..4).filter(|k| d.sh.mask(f, x, z) && !d.sh.attached[*k] && !d.sh.mask(f, x + DIR[*k].0, z + DIR[*k].1)) {
                    let (a, b) = DIR[dir];
                    // there is a room behind the wall, and nothing in front of it but perhaps a skin of better stone
                    let bare = |d: &Dresser, y: i32| d.c.is_solid(x, y, z) && d.sh.mask(f, x - a, z - b) && !d.c.is_solid(x - a, y, z - b) && !d.c.is_solid(x + a * 2, y, z + b * 2);
                    if (if dir % 2 == 0 { x } else { z }) % 3 != 1 || !bare(d, top) || !bare(d, top - 1) || (x - d.door.0).abs() < 2 {
                        continue;
                    }
                    for y in [top - 1, top] {
                        let skin = d.c.is_solid(x + a, y, z + b);
                        d.c.put(x, y, z, if skin { AIR } else { st(BARS, shape::PANE) });
                        if skin {
                            d.c.put(x + a, y, z + b, st(BARS, shape::PANE));
                        }
                        // (and the lining goes from round it)
                        if !d.open(x - a, y, z - b) && passable(d.c.get(x - a, y, z - b)) {
                            d.c.put(x - a, y, z - b, AIR);
                        }
                    }
                }
            }
        }
    }
}
fn iron(d: &mut Dresser, n: i32) {
    for (x, y, z, dir) in d.panes(n) {
        let (a, b) = (x + DIR[dir].0, z + DIR[dir].1);
        let v = d.c.get(a, y, b);
        if d.c.inside(a, y, b) && (matches!(v, KEEP | AIR) || matches!(meta(v) & 31, 22..=25) && fast()[id(v) as usize].kind == Kind::Mat) {
            d.c.put(a, y, b, st(BARS, shape::PANE));
        }
    }
}
/// A small tower on the roof with a blue lamp in it, for whoever has the night; in the newer towns, only the lamp.
fn lookout(d: &mut Dresser) {
    let Some((x, y, z)) = d.perch(1) else { return };
    let s = d.sh.st.clone();
    if !d.old() {
        for k in 1..=5 {
            d.c.put(x, y + k, z, st(STEEL_DARK, if k < 4 { shape::FENCE } else { shape::POST }));
        }
        d.c.put(x, y + 6, z, st(POLICE_LAMP, shape::SLAB));
        d.mover((x as f32 + 0.5, y as f32 + 7.5, z as f32 + 0.5), Motion::Spin { axis: 1, rate: 0.8 }, vec![([-1, 0, 0], st(POLICE_LAMP, 0)), ([0, 0, 0], st(STEEL_DARK, shape::POST)), ([1, 0, 0], st(POLICE_LAMP, 0))]);
        return;
    }
    let (post, floor) = (st(s.frame, shape::POST), if fast()[s.floor_up as usize].kind == Kind::Mat { s.floor_up } else { SPRUCE });
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        d.stand(x + a, y + 2, z + b, post);
        for k in 4..=6 {
            d.c.put(x + a, y + k, z + b, post);
        }
    }
    for b in -1..=1 {
        for a in -1..=1 {
            d.c.put(x + a, y + 3, z + b, floor);
            if (a == 0) != (b == 0) {
                d.c.put(x + a, y + 4, z + b, s.fence);
            }
        }
    }
    d.c.put(x, y + 6, z, st(POLICE_LAMP, 0));
    let tip = if s.tier >= 3 { GILT } else { STEEL_DARK };
    d.c.turn(x as f32, y + 7, z as f32, 4, 0.0, |k| 2.5 * (1.0 - k / 4.6), s.roof, Some(st(tip, shape::THIN)));
}
/// A cage beside the door, where the street can see who is in it.
fn cage(d: &mut Dresser) {
    let (x0, x1, z) = d.front();
    if z < 2 || !d.old() && d.r.chance(0.7) {
        return;
    }
    let iron = if d.sh.st.culture == OSSU { BRASS } else { RUST_PLATE };
    let mut at: Vec<i32> = (x0..=x1 - 2).filter(|x| (*x..x + 3).all(|q| (z - 2..=z).all(|k| (1..5).all(|y| d.may(q, y, k, false)) && d.c.get(q, 0, k) == KEEP))).collect();
    at.sort_by_key(|x| (x + 1 - d.door.0).abs());
    let Some(x) = at.first().copied() else { return };
    for k in z - 2..=z {
        for q in x..x + 3 {
            let (edge, corner) = (q != x + 1 || k != z - 1, q != x + 1 && k != z - 1);
            d.c.put(q, 0, k, d.sh.st.base);
            for y in 1..=3 {
                d.c.put(q, y, k, if corner { st(iron, shape::POST) } else if edge { st(BARS, shape::PANE) } else { AIR });
            }
            d.c.put(q, 4, k, st(GRATE, shape::SLAB));
        }
    }
    let (c, t) = (d.sh.st.culture, d.sh.st.tier);
    d.c.put(x + 1, 1, z - 1, st(HAY, shape::CARPET));
    if d.r.chance(0.4) {
        d.c.prop(p::BONE_PILE, x as f32 + 1.5, 1.0, z as f32 - 0.5, 0.0, c, t, 7);
    }
}
/// A cross on a mast, two ways round so that it can be read from any side, and lit from inside: one sees it from the hills.
fn mast(d: &mut Dresser) {
    let s = d.sh.st.clone();
    let r = if s.tier == 0 { 3 } else { 4 };
    // over the front if the roof there will have it, or wherever it will
    let front = d.place(r * 2 + 1, r * 2 + 4).filter(|p| !p.wall).map(|p| (p.x + r, p.z + r)).filter(|q| d.sh.mask(0, q.0, q.1)).and_then(|(x, z)| (z - r..=z + r).filter_map(|k| peak(d.c, x, k)).max().map(|y| (x, y, z)));
    let Some((x, y, z)) = front.or_else(|| d.perch(3)).or_else(|| d.perch(1)) else {
        // no roof for it: then flat, like everybody else's
        d.sketch("cross");
        return;
    };
    let (rim, core) = (if s.culture == GRAU { STEEL_DARK } else { d.paint(b'g') }, if matches!(s.culture, METRO | KURO) || s.tier >= 3 { LAMP } else { LAMP_WARM });
    let c = y + 3 + r;
    for (a, b) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        d.stand(x + a, c - r - 1, z + b, st(s.trim_solid(), shape::POST));
    }
    d.stand(x, c - r - 1, z, s.trim_solid());
    for j in -r..=r {
        for i in -r..=r {
            if i.abs() <= 1 || j.abs() <= 1 {
                let v = st(if i == 0 || j == 0 { core } else { rim }, 0);
                d.c.put(x + i, c + j, z, v);
                d.c.put(x, c + j, z + i, v);
            }
        }
    }
    d.c.put(x, c + r + 1, z, st(rim, shape::POST));
}
/// A roof on posts from the door to the edge of the plot, for those who are carried in, and a slope to push them up.
fn litter(d: &mut Dresser) {
    let (px, py, pz) = d.door;
    let s = d.sh.st.clone();
    let (post, edge) = (if d.old() { s.frame } else { STEEL }, if s.culture == GRAU { STEEL_DARK } else { d.paint(b'g') });
    // (some fronts have a roof there already)
    let over = |d: &Dresser, y: i32| (1..=pz - 2).all(|z| (px - 3..=px + 2).all(|x| d.open(x, y, z) && !d.within(x, y, z)));
    let Some(roof) = (py + 4..py + 7).find(|y| pz >= 3 && over(d, *y)) else { return };
    for z in 1..=pz - 2 {
        for x in px - 3..=px + 2 {
            let rim = z == 1 || x == px - 3 || x == px + 2;
            if d.open(x, roof, z) && !d.within(x, roof, z) {
                d.c.put(x, roof, z, st(if rim { edge } else { s.trim_solid() }, if rim { shape::CUBE } else { shape::SLAB }));
                if (x + z) % 3 == 0 && !rim {
                    d.c.put(x, roof - 1, z, st(LAMP, shape::CEIL));
                }
            }
        }
    }
    for x in [px - 3, px + 2] {
        d.stand(x, roof - 1, 1, st(post, shape::POST));
    }
    // the slope runs along the wall, from the landing down
    for dir in [1, -1] {
        let from = if dir > 0 { px + 2 } else { px - 3 };
        let n = (py - 1) * 2;
        let cells: Vec<(i32, i32, i32)> = (0..n).flat_map(|i| (pz - 1..=pz).map(move |z| (from + i * dir, i, z))).collect();
        if n > 0 && cells.iter().all(|(x, i, z)| d.c.inside(*x, 1, *z) && !d.within(*x, 1, *z) && (1..=py + 1).all(|y| d.open(*x, y, *z) || y > (n - i + 1) / 2 && !full_opaque(d.c.get(*x, y, *z)))) {
            for (x, i, z) in cells {
                let half = n - i; // so many half blocks high
                for y in 1..=half / 2 {
                    d.c.put(x, y, z, s.base);
                }
                if half % 2 == 1 {
                    d.c.put(x, half / 2 + 1, z, st(s.base, shape::SLAB));
                }
            }
            break;
        }
    }
}
/// Hoses hung up to dry from the top of the tower, or from a mast if there is no tower.
fn hoses(d: &mut Dresser) {
    let n = d.sh.storeys();
    let tower = d.sh.wings.iter().filter(|g| g.to == n && g.size().0 <= 9 && d.sh.wings.len() > 1).min_by_key(|g| g.size().0).copied();
    let (hose, brass) = (st(SAILCLOTH, shape::POST), st(BRASS, shape::THIN));
    if let Some(g) = tower {
        let top = d.sh.ys[n as usize];
        let mut hung = 0;
        for x in g.x0..=g.x1 {
            let z = g.z0 - 1;
            let long = (d.sh.ys[1] + 1..top).rev().take_while(|y| d.may(x, *y, z, true)).count() as i32;
            if long < 4 || hung % 2 == 1 {
                hung = 0;
                continue;
            }
            hung += 1;
            let long = long.min(d.r.int(6, 10));
            for k in 1..=long {
                d.c.put(x, top - k, z, if k == long { brass } else { hose });
            }
            d.c.put(x, top, z, st(IRON, shape::BEAM_Z));
        }
        return;
    }
    let Some((x, y, z)) = d.perch(1) else { return };
    for k in 1..=9 {
        d.c.put(x, y + k, z, st(d.sh.st.frame, shape::POST));
    }
    for (i, a) in [-2, -1, 1, 2].into_iter().enumerate() {
        d.c.put(x + a, y + 9, z, st(d.sh.st.frame, shape::BEAM_X));
        let long = 4 + (i as i32 * 5) % 3;
        for k in 1..=long {
            if d.open(x + a, y + 9 - k, z) {
                d.c.put(x + a, y + 9 - k, z, if k == long { brass } else { hose });
            }
        }
    }
}
/// The tall doors of a place something is brought out of, folded back against the wall on either hand.
fn leaves(d: &mut Dresser, m: Id, rail: Id) {
    let (px, py, z) = d.door;
    for x in (px - 5..=px - 3).chain(px + 3..=px + 5) {
        // (they swallow the lamp that was there, and give it back over the lintel)
        if let Some(y) = (py..py + 4).find(|y| d.c.get(x, *y, z) != KEEP && fast()[id(d.c.get(x, *y, z)) as usize].kind == Kind::Lantern) {
            let lamp = d.c.get(x, y, z);
            d.c.put(x, y, z, AIR);
            d.hang(x, py + 4, z, lamp);
        }
        for y in py..py + 4 {
            d.hang(x, y, z, st(if y == py || y == py + 3 { rail } else { m }, shape::PANEL + S as u16));
        }
    }
}
fn red_doors(d: &mut Dresser) {
    let m = if d.old() { BATTEN_RED } else { CLAD_RED };
    leaves(d, m, m);
}
fn barn_doors(d: &mut Dresser) {
    let (m, rail) = if d.sh.st.tier >= 1 { (BATTEN_RED, SIDING_WHITE) } else { (BATTEN_DARK, GREY_WOOD) };
    leaves(d, m, rail);
}
fn great_doors(d: &mut Dresser) {
    let m = match d.sh.st.culture { METRO | KURO => ROLLER, DEEP => RIVETED, OSSU => TEAK, GRAU => BATTEN_TAR, YUKI => BATTEN_DARK, _ => SHUTTER_GREEN };
    leaves(d, m, m);
}
/// The steel ring of a strongroom, as high as the porch: one goes in through the lock.
fn vault(d: &mut Dresser) {
    let (px, py, pz) = d.door;
    let (steel, bolt) = match d.sh.st.culture { CROWN | OSSU => (BLACK_MARBLE, GILT), YUKI => (LACQUER_BLACK, GILT), GRAU => (STEEL_DARK, BRASS), HEARTH | SALT => (IRON, BRASS), DEEP => (RIVETED, BRASS), _ => (STEEL, BRASS) };
    let (cx, cy) = (px as f32, py as f32 + 1.6);
    let ring: Vec<(i32, i32, bool)> = (1..=py + 7)
        .flat_map(|y| (px - 6..=px + 6).map(move |x| (x, y)))
        .filter_map(|(x, y)| {
            let (a, k) = (x as f32 - cx, y as f32 - cy);
            // (eight bolts, thick as an arm)
            let turn = k.atan2(a) / std::f32::consts::TAU * 8.0;
            (3.3..4.7).contains(&a.hypot(k)).then_some((x, y, a.hypot(k) > 3.7 && (turn - turn.round()).abs() < 0.17))
        })
        .collect();
    // as near the door as there is room for all of it, or for all but a little
    let Some(z) = (0..=pz - 2).rev().find(|z| ring.iter().filter(|q| !d.open(q.0, q.1, *z) || d.within(q.0, q.1, *z)).count() * 12 < ring.len()) else { return };
    for (x, y, thick) in ring {
        if d.open(x, y, z) {
            d.c.put(x, y, z, if thick { bolt } else { steel });
            if thick {
                d.hang(x, y, z - 1, st(bolt, shape::PANEL + S as u16));
            }
        }
    }
}
/// Lamps all round the sign, at every other place: something is on tonight. (In Grauholt the sign is a lamp already.)
fn bulbs(d: &mut Dresser) {
    let Some(b) = d.sign.filter(|_| d.sh.st.culture != GRAU) else { return };
    let beyond = |x: i32, y: i32| x < b.x0 - 1 || x > b.x1 + 1 || y < b.y0 - 1 || y > b.y1 + 1;
    for y in b.y0 - 1..=b.y1 + 1 {
        for x in b.x0 - 1..=b.x1 + 1 {
            if (x + y) % 2 == 0 && d.c.is_solid(x, y, b.z) && [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(a, k)| beyond(x + a, y + k) || d.open(x + a, y + k, b.z)) {
                d.c.put(x, y, b.z, LAMP_WARM);
            }
        }
    }
}
/// A shelf of books each as tall as a child, along the edge of the roof on either side of the sign.
fn spines(d: &mut Dresser) {
    let cloth = [DAMASK_RED, DAMASK_GREEN, DAMASK_BLUE, DAMASK_GOLD, SIDING_BLACK, GLAZED_OXBLOOD, TEAK];
    for (x, z) in d.ledge() {
        let Some(y) = seat(d.c, x, z) else { continue };
        let (h, m) = (d.r.int(2, 4), cloth[d.r.below(cloth.len())]);
        for k in 0..h {
            d.c.put(x, y + k, z, st(if k == h - 2 { if d.sh.st.tier >= 2 { GILT } else { BRASS } } else { m }, 0));
        }
        d.c.put(x, y + h, z, st(PLASTER_WHITE, shape::CARPET));
    }
}
impl Dresser<'_> {
    /// The edge of the roof over the street, on both sides of the sign.
    fn ledge(&self) -> Vec<(i32, i32)> {
        let Some(s) = self.sign else { return vec![] };
        let mut v = vec![];
        for b in self.brows().iter().filter(|b| (b.z - s.z).abs() <= 2 && b.x0 <= s.x1 && b.x1 >= s.x0) {
            let top = self.sh.ys[b.f as usize];
            for x in b.x0..=b.x1 {
                if (x < s.x0 - 1 || x > s.x1 + 1) && !v.iter().any(|q: &(i32, i32)| q.0 == x) && self.sh.mask(b.f - 1, x, b.z) && peak(self.c, x, b.z).is_some_and(|p| p <= top + 3) {
                    v.push((x, b.z));
                }
            }
        }
        v
    }
}
/// A house for the pigeons that take the letters where nobody else will.
fn loft(d: &mut Dresser) {
    let Some((x, y, z)) = d.perch(1) else { return };
    let s = d.sh.st.clone();
    let wood = if d.old() { SIDING_WHITE } else { CLAD_WHITE };
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        d.stand(x + a, y + 1, z + b, st(s.frame, shape::POST));
    }
    for b in -1..=1i32 {
        for a in -1..=1i32 {
            for k in 2..=4 {
                let hole = k == 3 && (a == 0) != (b == 0);
                d.c.put(x + a, y + k, z + b, if hole { st(SIDING_BLACK, 0) } else { st(wood, 0) });
            }
        }
    }
    for (a, b) in DIR {
        d.c.put(x + a * 2, y + 2, z + b * 2, st(s.frame, shape::SLAB_TOP));
    }
    d.c.turn(x as f32, y + 5, z as f32, 3, 0.0, |k| 2.5 * (1.0 - k / 3.4), s.roof, Some(st(BRASS, shape::THIN)));
}
/// Hot air has to go somewhere.
fn steam(d: &mut Dresser) {
    for _ in 0..2 {
        let Some((x, y, z)) = d.perch(1) else { return };
        let m = if d.old() { COPPER } else { STEEL };
        for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            d.stand(x + a, y + 1, z + b, m);
            d.c.put(x + a, y + 2, z + b, st(m, shape::SLAB));
        }
        d.c.put(x, y + 2, z, st(PIPES, shape::POST));
        d.c.put(x, y + 3, z, st(PIPES, shape::POST));
        d.c.mark(MarkKind::Smoke, x, y + 4, z, 0);
    }
}
/// An arm over the street with a chain on it, and something going up.
fn hoist(d: &mut Dresser) {
    let (x0, x1, _) = d.front();
    let n = d.sh.storeys();
    let top = d.sh.ys[n as usize] - 1;
    let mut best = None;
    for x in x0 + 1..x1 {
        let Some(z) = d.face(x, top).filter(|z| *z >= 3) else { continue };
        let low = d.door.1 + 4;
        if top - low >= 3 && (x - d.door.0).abs() > 2 && (low..=top).all(|y| (1..=3).all(|k| d.may(x, y, z - k, true))) && best.is_none_or(|b: (i32, i32, i32)| (x - d.door.0).abs() < (b.0 - d.door.0).abs()) {
            best = Some((x, low, z));
        }
    }
    let Some((x, low, z)) = best else { return };
    let beam = if d.old() { DARK_OAK } else { STEEL_DARK };
    for k in 1..=3 {
        d.c.put(x, top, z - k, st(beam, shape::BEAM_Z));
    }
    d.c.put(x, top - 1, z - 1, st(beam, shape::STAIR_TOP + S as u16));
    for y in low + 1..top {
        d.c.put(x, y, z - 2, CHAIN);
    }
    d.mover((x as f32 + 0.5, low as f32 + 0.5, z as f32 - 1.5), Motion::Slide { axis: 1, far: (top - low - 2) as f32, every: 38.0, rest: 0.15, late: 0.0 }, vec![([0, 0, 0], st(CRATE, 0))]);
}
/// The striped pole, as tall as a storey: going round, if there is room for a stout one.
fn pole(d: &mut Dresser) {
    let (x0, x1, _) = d.front();
    let (low, high) = (d.door.1 + 3, d.sh.ys[d.sh.storeys() as usize] - 1);
    let ink = [d.paint(b'r'), d.paint(b'w'), d.paint(b'b'), d.paint(b'w')];
    for (x, w) in [(x0, 2), (x1 - 1, 2), (x0, 1), (x1, 1)] {
        let Some(z) = d.face(x, low + 1).map(|z| z - 1).filter(|z| *z >= w - 1) else { continue };
        // as much of the wall as nothing else has a use for
        let clear = |y: i32| (x..x + w).all(|q| (z - w + 1..=z).all(|k| d.may(q, y, k, true)));
        let Some(from) = (low..high).find(|y| (*y..y + 5).all(&clear)) else { continue };
        let to = (from..=high).take_while(|y| clear(*y)).last().unwrap_or(from).min(from + 8);
        for q in x..x + w {
            for k in z - w + 1..=z {
                for y in [from, to] {
                    d.c.put(q, y, k, st(BRASS, 0));
                }
            }
        }
        if w == 1 {
            for y in from + 1..to {
                d.c.put(x, y, z, st(ink[y as usize % 4], 0));
            }
            return;
        }
        let b = (from + 1..to).flat_map(|y| [(-1, -1), (0, -1), (0, 0), (-1, 0)].into_iter().enumerate().map(move |(i, (q, k))| ([q, (y - from - 1) as i16, k], st(ink[(i as i32 + y) as usize % 4], 0)))).collect();
        d.mover((x as f32 + 1.0, from as f32 + 1.0, z as f32), Motion::Spin { axis: 1, rate: 0.22 }, b);
        return;
    }
}
/// Copper, with a neck: the still, which is too big for the house.
fn still(d: &mut Dresser) {
    let Some((x, y, z)) = d.perch(2) else { return };
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        d.stand(x + a, y, z + b, st(d.sh.st.frame, shape::POST));
    }
    d.c.turn(x as f32, y + 1, z as f32, 5, 1.0, |k| (2.5f32.powi(2) - (k - 1.6).max(0.0).powi(2) * 0.55).max(0.3).sqrt(), COPPER, None);
    for k in 5..=7 {
        d.c.put(x, y + k, z, st(COPPER, if k == 7 { shape::CUBE } else { shape::POST }));
    }
    d.c.put(x + 1, y + 7, z, st(COPPER, shape::BEAM_X));
    d.c.put(x + 2, y + 7, z, st(COPPER, shape::BEAM_X));
    for k in 3..=7 {
        if d.open(x + 3, y + k, z) {
            d.c.put(x + 3, y + k, z, st(COPPER, shape::POST));
        }
    }
    d.c.mark(MarkKind::Smoke, x, y + 8, z, 0);
}
/// The top of a kiln, standing out of the roof like a bottle.
fn kiln(d: &mut Dresser) {
    let Some((x, y, z)) = d.perch(2) else { return };
    let m = match d.sh.st.culture { OSSU => SANDSTONE_BRICK, YUKI => ADOBE, METRO | KURO => DARK_BRICK, GRAU | DEEP => DARK_BRICK, _ => RED_BRICK };
    let low = (z - 2..=z + 2).flat_map(|k| (x - 2..=x + 2).map(move |q| (q, k))).filter_map(|(q, k)| peak(d.c, q, k)).min().unwrap_or(y);
    let h = (y - low + 7).max(7);
    d.c.turn(x as f32, low + 1, z as f32, h, 1.0, move |k| { let t = k / h as f32; if t < 0.72 { 2.5 - t * t * 2.2 } else { 1.3 } }, m, None);
    d.c.put(x, low + h, z, st(EMBER, 0));
    d.c.mark(MarkKind::Smoke, x, low + h + 1, z, 0);
}
/// Things hung on a frame up where the wind is.
fn sheets(d: &mut Dresser, of: &[Id], n: i32) {
    let Some((x, y, z)) = d.perch(3).or_else(|| d.perch(2)) else { return };
    let post = st(d.sh.st.frame, shape::POST);
    for (row, k) in [z - 1, z + 1].into_iter().enumerate() {
        for a in [-3, 3] {
            d.stand(x + a, y + 5, k, post);
        }
        for a in -2..=2 {
            d.c.put(x + a, y + 5, k, st(d.sh.st.frame, shape::BEAM_X));
            let m = of[((a + 2) / 2 + row as i32 * 2) as usize % of.len()];
            let long = n + (a + 2) / 2 % 2;
            for q in 0..long {
                if d.open(x + a, y + 4 - q, k) && (a + 2) % 3 != 2 {
                    d.c.put(x + a, y + 4 - q, k, st(m, shape::PLATE + N as u16));
                }
            }
        }
    }
}
fn dyed(d: &mut Dresser) {
    sheets(d, &[PLASTER_RED, PLASTER_BLUE, PLASTER_YELLOW, PLASTER_TEAL, PLASTER_PINK], 3);
}
fn towels(d: &mut Dresser) {
    sheets(d, &[PLASTER_WHITE, AWNING_INDIGO, PLASTER_WHITE], 2);
}
fn papers(d: &mut Dresser) {
    sheets(d, &[PLASTER_CREAM, PLASTER_WHITE], 2);
}
fn hides(d: &mut Dresser) {
    // one in a dozen is not from any animal they keep
    let odd = d.r.chance(0.08);
    sheets(d, &[TEAK, SPRUCE, if odd { BIO_HIDE } else { OAK }, DARK_OAK], 3);
}
/// Two boxes for two people with nothing to do but look straight ahead.
fn sentries(d: &mut Dresser) {
    let (px, _, pz) = d.door;
    let (a, b) = match d.sh.st.culture { METRO | KURO => (HAZARD, CLAD_BLACK), GRAU => (BATTEN_TAR, IRON), DEEP => (HAZARD, RIVETED), _ => (d.paint(b'r'), d.paint(b'w')) };
    let z = (pz - 3).max(1);
    for x in [px + 4, px - 4] {
        let cells = || (z..z + 2).flat_map(move |k| (x - 1..=x + 1).map(move |q| (q, k)));
        if z + 1 > pz || !cells().all(|(q, k)| (1..5).all(|y| d.may(q, y, k, true)) && d.c.get(q, 0, k) == KEEP) {
            continue;
        }
        for (q, k) in cells() {
            let inside = q == x && k == z;
            for y in 1..=3 {
                d.c.put(q, y, k, if inside { AIR } else { st(if (y + q + k) % 2 == 0 { a } else { b }, 0) });
            }
            d.c.put(q, 0, k, d.sh.st.base);
            d.c.put(q, 4, k, st(d.sh.st.roof, shape::STAIR + if k == z { S as u16 } else { N as u16 }));
        }
        d.c.put(x, 3, z, st(LANTERN, 1));
    }
}
/// Somebody was found under the hill with ribs like that, and one goes in between them.
fn ribs(d: &mut Dresser) {
    let (px, py, pz) = d.door;
    for z in (0..=pz - 2).step_by(2) {
        let (r, high) = (4.3 + (pz - z) as f32 * 0.1, py as f32 + 4.8);
        let mut last: Option<(i32, i32)> = None;
        for i in 0..=60 {
            let t = i as f32 / 60.0 * std::f32::consts::PI;
            let (x, y) = ((px as f32 - 0.5 + t.cos() * r).round() as i32, (t.sin() * high).round() as i32 + 1);
            // thin where it stands and thick where it bends, and never a gap in it
            let joint = last.filter(|q| q.0 != x && q.1 != y).map(|q| (if t < 1.57 { q.0 } else { x }, y.max(q.1)));
            for q in joint.into_iter().chain([(x, y)]) {
                if d.open(q.0, q.1, z) && !d.within(q.0, q.1, z) {
                    d.c.put(q.0, q.1, z, st(BIO_BONE, if (q.1 as f32) < high * 0.62 { shape::POST } else { shape::CUBE }));
                }
            }
            last = Some((x, y));
        }
    }
}
/// A row of lamps under the first eave: somebody is up.
fn lamps(d: &mut Dresser) {
    let (x0, x1, _) = d.front();
    let lamp = match d.sh.st.culture { YUKI | KURO => st(PAPER_LANTERN, 1), METRO => st(LAMP_WARM, shape::POST), _ => st(LANTERN, 1) };
    for x in (x0..=x1).step_by(2) {
        // the highest free place that has something over it to hang from
        let low = d.door.1 + 2;
        let Some(z) = d.face(x, low).map(|z| z - 1) else { continue };
        if let Some(y) = (low..low + 5).find(|y| d.may(x, *y, z, false) && !d.open(x, y + 1, z)) {
            d.c.put(x, y, z, lamp);
        }
    }
}
/// A long roof of striped cloth from the door to the street, over a carpet.
fn canopy(d: &mut Dresser) {
    let (px, py, pz) = d.door;
    if pz < 3 {
        return;
    }
    let (cloth, brass) = (if d.old() { AWNING_RED } else { d.paint(b'k') }, if d.sh.st.tier >= 3 { GILT } else { BRASS });
    for z in 0..=pz - 1 {
        for x in px - 2..=px + 1 {
            let edge = x == px - 2 || x == px + 1;
            let y = py + 3 + if edge { 0 } else { 1 };
            if d.open(x, y, z) && !d.within(x, y, z) {
                d.c.put(x, y, z, if edge { st(cloth, shape::STAIR + if x < px { E as u16 } else { W as u16 }) } else { st(cloth, shape::SLAB) });
            }
            if !edge && d.open(x, 1, z) {
                d.c.put(x, 1, z, st(CARPET_RED, shape::CARPET));
            }
        }
    }
    for x in [px - 2, px + 1] {
        d.stand(x, py + 2, 0, st(brass, shape::POST));
    }
}
/// Long cloths down the front, wherever there is wall for them.
fn drapes(d: &mut Dresser) {
    let (x0, x1, _) = d.front();
    let top = d.sh.ys[d.sh.storeys() as usize] - 1;
    let low = d.door.1 + 4;
    let m = [DAMASK_RED, DAMASK_BLUE, DAMASK_GREEN][d.r.below(3)];
    let mut last = -9;
    for x in x0..=x1 {
        let Some(z) = d.face(x, top).filter(|z| *z >= 1) else { continue };
        let long = (low..=top).rev().take_while(|y| d.face(x, *y) == Some(z) && d.c.is_solid(x, *y, z) && d.may(x, *y, z - 1, true)).count() as i32;
        if long < 4 || x - last < 3 {
            continue;
        }
        last = x;
        d.c.put(x, top, z - 1, st(d.paint(b'y'), shape::BEAM_X));
        for k in 1..long.min(8) {
            d.c.put(x, top - k, z - 1, st(m, shape::PLATE + S as u16));
        }
        d.c.put(x, top - long.min(8) + 1, z - 1, st(d.paint(b'y'), shape::PLATE + S as u16));
    }
}
/// The end of a telescope, looking out of the roof at something.
fn telescope(d: &mut Dresser) {
    let g = d.sh.wings[0];
    let (x, z) = ((g.x0 + g.x1) / 2, (g.z0 + g.z1) / 2);
    let Some(top) = peak(d.c, x, z) else { return };
    let y0 = top - (g.size().0 / 3).max(3);
    for i in 0..g.size().0 / 2 + 4 {
        let (y, k) = (y0 + i * 2 / 3, z - i);
        for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            d.c.put(x + a, y + b, k, st(if i % 4 == 3 { GILT } else { BRASS }, 0));
        }
    }
}
/// A fire in an iron basket, on top of everything.
fn beacon(d: &mut Dresser) {
    let g = d.sh.wings[0];
    let (x, z) = ((g.x0 + g.x1) / 2, (g.z0 + g.z1) / 2);
    let Some(y) = seat(d.c, x, z) else { return };
    for k in 0..4 {
        d.c.put(x, y + k, z, st(IRON, shape::POST));
    }
    for (a, b) in DIR {
        d.c.put(x + a, y + 3, z + b, st(WROUGHT, shape::PANE));
    }
    d.c.put(x, y + 3, z, st(EMBER, 0));
    d.c.put(x, y + 4, z, FIRE);
}
/// Iron cages over the street, with what is left in them.
fn gibbets(d: &mut Dresser) {
    let (x0, x1, _) = d.front();
    let (c, t) = (d.sh.st.culture, d.sh.st.tier);
    let y = d.door.1 + 4;
    for x in [x0 + 2, x1 - 2] {
        let Some(z) = d.face(x, y).filter(|z| *z >= 3) else { continue };
        if !(y - 1..=y + 3).all(|k| (1..=2).all(|q| (x - 1..=x + 1).all(|a| d.may(a, k, z - q, true)))) {
            continue;
        }
        for q in 1..=2 {
            d.c.put(x, y + 3, z - q, st(STEEL_DARK, shape::BEAM_Z));
        }
        d.c.put(x, y + 2, z - 2, CHAIN);
        d.c.put(x, y - 1, z - 2, st(GRATE, shape::SLAB_TOP));
        d.c.prop(p::CAGE, x as f32 + 0.5, y as f32, z as f32 - 1.5, 0.0, c, t, 3);
        d.c.prop(p::BONE_PILE, x as f32 + 0.5, y as f32, z as f32 - 1.5, 0.0, c, t, x as u32);
    }
}

/// The picture of a common kind in its people's frame, wherever somebody who draws a front by hand wants it: the middle of the
/// foot of the frame, read from the street, `big` blocks to a square; or without the frame, cut to its outline. It hangs there:
/// whatever holds it up is there already. Says how wide and how high it came out, frame and all.
pub fn hang(c: &mut Canvas, look: &Style, kind: u16, (x, y, z): (i32, i32, i32), big: i32, framed: bool, r: &mut Rng) -> (i32, i32) {
    let (Some(hand), Some(pic)) = (HANDS.get(look.culture as usize), SHOWS.iter().find(|q| q.0 == kind).and_then(|q| pictures().iter().find(|p| p.name == q.1))) else { return (0, 0) };
    let sh = Shell::new(look.clone(), vec![Wing::new(0, 0, c.w - 1, c.d - 1, 1, Roof::None)], vec![0, 5], Front::Open);
    let mut d = Dresser { c, sh: &sh, r: r.clone(), hand, arch: kind, door: (x, 1, 0), held: true, sign: None };
    let cells = d.board(pic, if framed { hand.cut } else { Cut::Close }, big);
    let (w, h) = cells.iter().fold((0, 0), |q, c| (q.0.max(c.0 + 1), q.1.max(c.1 + 1)));
    let (side, foot, head) = if framed { (matches!(hand.cut, Cut::Square | Cut::Round) as i32, hand.foot, hand.head) } else { (0, 0, 0) };
    let x0 = x - (w - 1) / 2;
    let b = Board { x0, x1: x0 + w - 1, y0: y + foot, y1: y + foot + h - 1, z };
    for (i, j, m) in cells {
        d.c.put(b.x1 - i, b.y0 + j, z, st(m, 0));
    }
    if framed {
        (hand.frame)(&mut d, b);
    }
    (w + side * 2, h + foot + head)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ::plan::{build, Order, Plan};
    use std::cell::{Cell, RefCell};

    thread_local! {
        static SEEN: RefCell<Vec<(u16, u8, bool)>> = const { RefCell::new(vec![]) };
        /// Build without any badges, to see what they changed.
        pub static BARE: Cell<bool> = const { Cell::new(false) };
    }
    pub fn note(arch: u16, culture: u8, shown: bool) {
        SEEN.with(|s| s.borrow_mut().push((arch, culture, shown)));
    }

    #[test]
    fn the_sheet_and_the_table_agree() {
        let all = pictures();
        for (a, name, _) in SHOWS {
            assert!(name.is_empty() || all.iter().any(|q| q.name == *name), "{} shows a {name}, and there is no such picture", ARCHES[*a as usize].name);
        }
        for q in all {
            assert!(q.name == "cross" || SHOWS.iter().any(|s| s.1 == q.name), "nobody shows the {}", q.name);
            assert!((3..=11).contains(&q.w) && (4..=9).contains(&q.rows.len()), "{} is {} by {}", q.name, q.w, q.rows.len());
            let grounds = [b'.', b','].iter().filter(|g| q.rows.iter().any(|r| r.contains(g))).count();
            assert!(grounds <= 1 && q.rows.iter().all(|r| r.len() as i32 == q.w && r.iter().all(|k| INKS.as_bytes().contains(k))), "{} is badly drawn", q.name);
        }
        // whoever keeps a counter or a bench for strangers says so
        for (a, k) in ARCHES.iter().enumerate().take(PLAIN) {
            let speaks = matches!(k.cat, Cat::Shop | Cat::Table | Cat::Civic | Cat::Craft) && !k.mass.contains(&Mass::Special);
            assert!(!speaks || SHOWS.iter().any(|s| s.0 == a as u16), "one cannot tell a {} from across the street", k.name);
        }
    }

    /// Every kind for every people that builds it, alone and in a row: it wears its picture, and nobody is the worse for it.
    #[test]
    fn everybody_can_tell_a_baker_from_a_bank() {
        SEEN.with(|s| s.borrow_mut().clear());
        for (a, _, _) in SHOWS {
            let k = &ARCHES[*a as usize];
            for c in (0..9u8).filter(|c| builds(*c, *a)) {
                for s in 0..3u64 {
                    let tier = k.tier.0 + ((s * 2 + c as u64) % (k.tier.1 - k.tier.0 + 1) as u64) as u8;
                    let o = Order { arch: *a, culture: c, tier, seed: 40 + s * 7 + *a as u64, attached: [false, s == 1, false, s >= 1], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 };
                    let worn = build(&o);
                    BARE.set(true);
                    let bare = build(&o);
                    BARE.set(false);
                    light_and_way(&bare, &worn);
                }
            }
        }
        let seen: Vec<_> = SEEN.with(|s| s.borrow().iter().filter(|q| SHOWS.iter().any(|w| w.0 == q.0 && !w.1.is_empty())).copied().collect());
        let part = |f: &dyn Fn(&&(u16, u8, bool)) -> bool| { let v: Vec<_> = seen.iter().filter(f).collect(); v.iter().filter(|q| q.2).count() as f32 / v.len().max(1) as f32 };
        eprintln!("{} buildings, {:.0}% wear their picture", seen.len(), part(&|_| true) * 100.0);
        assert!(part(&|_| true) > 0.95);
        for c in 0..9 {
            assert!(part(&|q| q.1 == c) > 0.9, "{} hardly shows anything", PEOPLES[c as usize]);
        }
        for (a, _, _) in SHOWS.iter().filter(|q| !q.1.is_empty()) {
            assert!(part(&|q| q.0 == *a) > 0.6, "hardly any {} shows what it is", ARCHES[*a as usize].name);
        }
    }

    /// Nothing solid has come to stand before a door, or before a window with a room behind it.
    fn light_and_way(bare: &Plan, worn: &Plan) {
        let (a, b, name) = (&bare.c, &worn.c, ARCHES[bare.order.arch as usize].name);
        for r in &a.rooms {
            for (x, z) in (r.z0 - 1..=r.z1 + 1).flat_map(|z| (r.x0 - 1..=r.x1 + 1).map(move |x| (x, z))) {
                for y in r.y..r.y + 3 {
                    let v = a.get(x, y, z);
                    let (window, door) = (v != KEEP && fast()[id(v) as usize].kind == Kind::Glass, v != KEEP && fast()[id(v) as usize].kind == Kind::Door);
                    for (dx, dz) in DIR.iter().filter(|_| window || door) {
                        let p = (x + dx, y, z + dz);
                        // (outside, in the open, before there was a badge)
                        if a.get(p.0, p.1, p.2) == KEEP && a.inside(p.0, p.1, p.2) && !a.rooms.iter().any(|q| p.0 >= q.x0 && p.0 <= q.x1 && p.2 >= q.z0 && p.2 <= q.z1 && y >= q.y && y < q.y + 4) {
                            let now = b.get(p.0, p.1, p.2);
                            assert!(now == KEEP || !full_opaque(now), "{:?}: a {name} has a {} at {p:?}, before a {}", bare.order, BLOCKS[id(now) as usize].name, if door { "door" } else { "window" });
                        }
                    }
                }
            }
        }
    }
}
