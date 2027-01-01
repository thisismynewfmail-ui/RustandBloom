//! How large a house is, and what there is in it if it is that large.
//!
//! The tables in `arch` are as old as the game, and the houses in them as small as somebody could bear. Nobody builds like that now: a baker has room to
//! bake, a watch house has a room to bring people to and another to ask them in, and a family has a door to shut behind each of them. So
//! a kind of place has a size here and its rooms, below and above; a small plot gets the old ones.

use crate::civ::arch::*;
use crate::civ::style::*;

/// So many times as wide and as deep as in the old table.
fn grown(a: u16) -> (f32, f32) {
    match a {
        SHACK => (1.1, 1.1),
        COTTAGE => (1.35, 1.45),
        ROW_HOUSE => (1.15, 1.45),
        TOWNHOUSE => (1.3, 1.45),
        FARMHOUSE | VILLA | LONGHOUSE | LODGING | LOFT => (1.35, 1.45),
        CAPSULE | TENEMENT => (1.45, 1.45),
        MANSION | APARTMENTS | SKYSCRAPER => (1.55, 1.55),
        PALACE => (1.9, 1.9),
        DEPARTMENT | MARKET_HALL | HOTEL | THEATRE | MUSEUM | FACTORY | FOUNDRY | WAREHOUSE | ACADEMY | HOSPITAL | PRISON | MONASTERY => (1.75, 1.75),
        WELLHOUSE | TOILETS | MONUMENT | TRAM_STOP | COOP | SMOKEHOUSE => (1.0, 1.0),
        _ => match ARCHES[a as usize].cat {
            Cat::Home => (1.35, 1.4),
            Cat::Shop | Cat::Table => (1.45, 1.55),
            Cat::Civic | Cat::Faith | Cat::Play => (1.65, 1.65),
            Cat::Craft | Cat::Works => (1.55, 1.55),
            Cat::Farm => (1.4, 1.4),
            _ => (1.0, 1.0),
        },
    }
}
/// The widths and the depths a house of some kind may have.
pub fn ground(a: u16) -> ((i32, i32), (i32, i32)) {
    let q = &ARCHES[a as usize];
    if q.own.is_some() {
        return (q.w, q.d);
    }
    let k = grown(a);
    let f = |v: (i32, i32), k: f32| ((v.0 as f32 * (1.0 + (k - 1.0) * 0.8)).round() as i32, (v.1 as f32 * k).round() as i32);
    (f(q.w, k.0), f(q.d, k.1))
}
/// And how many storeys.
pub fn storeys(a: u16) -> (i32, i32) {
    let (lo, hi) = ARCHES[a as usize].floors;
    match a {
        SKYSCRAPER => (20, 46),
        APARTMENTS => (5, 11),
        TENEMENT => (4, 7),
        CAPSULE => (7, 17),
        HOTEL => (5, 14),
        DEPARTMENT | HOSPITAL => (4, 8),
        _ if ARCHES[a as usize].own.is_some() || ARCHES[a as usize].mass[0] == Mass::Special => (lo, hi),
        _ => match ARCHES[a as usize].cat { Cat::Civic if hi > 1 => (lo.max(2), hi + 1), Cat::Shop | Cat::Table if hi > 1 => (lo, hi + 1), _ => (lo, hi) },
    }
}

const FLAT: &str = "split:living/5,kitchen/4,bedroom/5,bath/2,bedroom/4";
const UP: &str = "hall:hall;bedroom+bath+bedroom+nursery+study";
const OFFICES: &str = "hall:hall;office+offices+office+study";

/// What there is in such a house, below and above, if it is large enough for that. `inner`: how many square metres there are on a floor.
pub fn rooms(a: u16, tier: u8, inner: i32) -> Option<(&'static str, &'static str)> {
    // (what has to fit in, at least)
    let v: (i32, &str, &str) = match a {
        COTTAGE => (70, "split:hall/2,living/6,kitchen/4,bedroom/4,bedroom/4", "split:bedroom/4,garret/3"),
        FARMHOUSE => (80, "split:living/6,kitchen/6,store/3,hall/2,bath/2", "hall:hall;bedroom+nursery+bedroom+store"),
        ROW_HOUSE => (62, "split:living/5,dining/3,kitchen/4,store/2", "split:bedroom/5,nursery/4,bath/2,bedroom/4"),
        TOWNHOUSE => (76, "split:hall/3,living/6,dining/4,kitchen/4,study/3", UP),
        VILLA => (110, "split:hall/4,living/7,dining/5,kitchen/5,study/4,lounge/4,bath/2", "hall:hall;bedroom+bath+bedroom+nursery+study+bedroom"),
        MANSION => (170, "split:lobby/7,living/7,dining/6,kitchen/5,study/4,gallery/6,lounge/5,servants/3", "hall:hall;bedroom+bath+bedroom+study+bedroom+nursery+lounge"),
        PALACE => (400, "split:throne/10,guild/6,dining/8,kitchen/6,gallery/8,study/5,lobby/6,armoury/4,library/6", "hall:hall;bedroom+bath+study+bedroom+lounge+library+bedroom+gallery"),
        LODGING => (90, "split:dining/6,kitchen/4,living/4,hall/3", "hall:hall;garret+garret+bath+garret"),
        LONGHOUSE => (90, "split:dining/6,dorm/7,kitchen/4,store/3", ""),
        LOFT => (80, "split:gallery/6,store/3,toilets/1", "split:studio/7,living/4,bath/2,bedroom/3"),
        // ---- shops
        BAKERY => (96, "split:bakery/6,cafe/4,bakehouse/6,store/3", FLAT),
        BUTCHER => (80, "split:butcher/6,coldroom/5,smokehouse/3,store/2", FLAT),
        GROCER => (84, "split:grocer/7,store/4,coldroom/3,office/2", FLAT),
        GENERAL => (100, "split:general/8,store/4,office/2,workshop/3", FLAT),
        TAILOR => (84, "split:tailor/6,sewing/6,store/3", FLAT),
        COBBLER => (80, "split:cobbler/6,workshop/4,store/3", FLAT),
        JEWELLER => (74, "split:jeweller/6,workshop/4,strongroom/2,office/2", FLAT),
        BOOKSHOP => (84, "split:books/8,bindery/4,study/3", FLAT),
        FLORIST => (70, "split:florist/6,greenhouse/5,store/2", FLAT),
        BARBER => (66, "split:barber/7,bath/3,store/2", FLAT),
        PHARMACY => (80, "split:apothecary/6,lab/5,store/3,office/2", FLAT),
        TOYSHOP => (74, "split:toys/7,joinery/5,store/2", FLAT),
        FURNITURE => (120, "split:furniture/8,joinery/5,store/3,office/2", "split:furniture/7,living/4,kitchen/3,bedroom/4,bath/2"),
        TOOLSHOP => (84, "split:tools/7,workshop/5,store/3", FLAT),
        ARMS => (84, "split:arms/7,armoury/5,workshop/3,office/2", FLAT),
        PAWN => (74, "split:pawn/7,strongroom/3,store/4,office/2", FLAT),
        MART => (100, "split:mart/9,store/4,coldroom/3", FLAT),
        ELECTRONICS => (90, "split:electronics/8,workshop/5,store/3", "split:electronics/7,office/3,store/3"),
        DEPARTMENT => (400, "split:department/9,perfumer/6,cafe/6,jeweller/4,tailor/5,store/4", "split:department/8,furniture/7,toys/5,tailor/6,restaurant/5"),
        // ---- food and drink
        CAFE => (100, "split:cafe/9,scullery/4,bakehouse/3", FLAT),
        TAVERN => (120, "split:tavern/10,scullery/4,cellar/4,lounge/4", "hall:hall;guestroom+bath+guestroom"),
        INN => (150, "split:lobby/5,tavern/9,scullery/4,dining/5,store/2", "hall:hall;guestroom+guestroom+bath+guestroom"),
        HOTEL => (400, "split:lobby/8,restaurant/9,scullery/5,cafe/5,lounge/6,office/2", "hall:hall;guestroom+bath+guestroom"),
        RESTAURANT => (120, "split:restaurant/10,scullery/5,coldroom/2,lounge/3", FLAT),
        NOODLES => (64, "split:noodle/8,scullery/3", FLAT),
        TEAHOUSE => (90, "split:tearoom/7,tearoom/6,scullery/3", "split:tearoom/7,lounge/5,living/4"),
        // ---- night
        CLUB => (170, "split:club/11,lounge/5,backstage/3,scullery/2", "split:lounge/7,office/3,club/6,toilets/1"),
        CASINO => (190, "split:casino/11,strongroom/3,lounge/5,restaurant/5,office/2", "split:casino/8,office/3,lounge/5"),
        THEATRE => (360, "split:lobby/4,auditorium/12,backstage/5", "one:lounge"),
        MUSIC_HALL => (190, "split:concert/10,lounge/4,backstage/3", "split:lounge/6,office/3"),
        ARCADE => (130, "split:arcade/10,workshop/3", "one:arcade"),
        BATHHOUSE => (190, "split:lobby/4,bathhall/9,changing/4,bathhall/6,boiler/3", "split:lounge/6,tearoom/5,changing/3"),
        GYM => (180, "split:gym/10,changing/4,bathhall/4", "split:gym/8,office/2"),
        // ---- civic
        TOWN_HALL => (220, "split:lobby/6,council/10,offices/6,office/3,library/4", OFFICES),
        WATCH_HOUSE => (160, "split:police/7,cells/6,interrogation/3,armoury/4,office/3", "hall:hall;barracks+office+messhall+interrogation"),
        PRISON => (380, "split:police/5,cells/11,armoury/3,messhall/6,interrogation/3,ward/4", "hall:hall;cells"),
        COURTHOUSE => (260, "split:lobby/4,court/10,offices/5,cells/3,library/4", "split:court/8,offices/5,office/3,study/3"),
        LIBRARY => (240, "split:lobby/3,library/11,study/4,books/4", "split:library/9,study/4,study/4"),
        ACADEMY => (600, "split:lobby/5,lecture/9,library/9,lab/7,cafe/4,lecture/6", "hall:hall;classroom+lab+office+classroom"),
        HOSPITAL => (280, "split:reception/6,surgery/5,ward/9,apothecary/4,surgery/4,lab/3", "hall:hall;ward+surgery+ward+office"),
        CLINIC => (120, "split:reception/5,ward/7,surgery/5,apothecary/3", FLAT),
        POST_OFFICE => (120, "split:post/7,sorting/7,office/3,store/2", "hall:hall;office+signal+office"),
        BANK => (180, "split:bankhall/9,strongroom/5,office/3,office/3", OFFICES),
        MUSEUM => (380, "split:lobby/4,gallery/8,museum/8,gallery/6,store/3", "split:gallery/8,museum/7,gallery/6,study/3"),
        GUILDHALL => (220, "split:guild/10,offices/5,kitchen/3,cellar/3", "hall:hall;office+guestroom+study"),
        FIRE_STATION => (180, "split:enginebay/10,workshop/4,store/3,messhall/4", "split:barracks/8,living/4,kitchen/3,bath/3,gym/4"),
        BARRACKS => (240, "split:armoury/5,barracks/9,messhall/7,office/3,bathhall/4", "hall:hall;barracks+barracks+office"),
        PRESS_HOUSE => (140, "split:press/9,papermill/4,offices/5,store/3", OFFICES),
        ORPHANAGE => (170, "split:dining/6,kitchen/4,classroom/6,office/2,bath/3", "hall:hall;dorm+bath+dorm"),
        EMBASSY => (170, "split:lobby/6,council/7,dining/5,study/4,kitchen/3", "hall:hall;office+guestroom+study+lounge"),
        LABORATORY => (190, "split:lab/8,lab/6,offices/5,coldroom/3", "hall:hall;lab+office+lab"),
        // ---- faith
        TEMPLE => (360, "split:temple/12,study/4,shrine/3", "split:study/6,monkcell/3"),
        MONASTERY => (600, "split:chapel/9,library/7,dining/7,kitchen/5,apothecary/4,cellar/4", "hall:hall;monkcell+monkcell+study"),
        // ---- making things
        SMITHY => (100, "split:smithy/9,workshop/4,store/3", FLAT),
        JOINERY => (130, "split:joinery/9,workshop/4,store/4", FLAT),
        POTTERY => (100, "split:pottery/7,kilnroom/6,store/3", FLAT),
        WEAVER => (140, "split:weaving/10,sewing/4,store/4", "split:weaving/8,living/3,bedroom/3"),
        TANNERY => (120, "split:tannery/10,cobbler/3,store/3", ""),
        FACTORY => (500, "split:factory/12,workshop/5,offices/4,warehouse/6,messhall/3", "split:factory/10,offices/4"),
        FOUNDRY => (400, "split:foundry/12,workshop/4,warehouse/5,office/2", ""),
        WAREHOUSE => (360, "split:warehouse/12,office/2,warehouse/8", "one:warehouse"),
        GLASSWORKS => (140, "split:glassworks/9,kilnroom/4,store/3", FLAT),
        BINDERY => (130, "split:papermill/7,bindery/6,store/3", FLAT),
        SOAPWORKS => (110, "split:chandlery/8,store/3,workshop/3", FLAT),
        BOATYARD => (230, "one:boatshop", ""),
        GENERATOR => (260, "split:boiler/11,control/4,workshop/4", ""),
        GARAGE => (150, "split:garage/10,workshop/5,office/3", FLAT),
        // ---- the land
        DAIRY => (110, "split:dairy/8,coldroom/4,store/3", FLAT),
        WINERY => (160, "split:winery/8,cellar/8,tavern/4", FLAT),
        BREWERY => (200, "split:brewhouse/10,cellar/6,store/4,tavern/4", "one:store"),
        FISHERY => (140, "split:fishery/9,coldroom/4,store/3", ""),
        WATERMILL => (110, "split:millroom/8,store/5,office/2", FLAT),
        _ => return None,
    };
    let _ = tier;
    (inner >= v.0).then_some((v.1, v.2))
}

/// How high a people builds beside the others, where there is no more ground to be had.
pub fn lofty(people: u8) -> f32 {
    match people { METRO | KURO => 1.5, CROWN | GRAU => 1.15, YUKI | HEARTH => 0.85, _ => 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is written down here is a room that somebody can furnish.
    #[test]
    fn every_room_is_one_there_is() {
        for a in 0..PLAIN as u16 {
            let Some((g, u)) = rooms(a, 2, 9999) else { continue };
            for plan in [g, u].into_iter().filter(|p| !p.is_empty()) {
                let (how, rest) = plan.split_once(':').expect("a way to divide it");
                assert!(matches!(how, "split" | "hall" | "one"), "{plan}");
                for r in rest.split([',', ';', '+']) {
                    let n = r.split('/').next().unwrap_or(r);
                    assert!(ROOMS.iter().any(|q| q.0 == n), "{}: nobody knows what a {n} is", ARCHES[a as usize].name);
                }
            }
            let ((w0, w1), (d0, d1)) = ground(a);
            assert!(w0 >= ARCHES[a as usize].w.0 && w1 >= ARCHES[a as usize].w.1 && d0 <= d1, "{}", ARCHES[a as usize].name);
        }
    }
}
