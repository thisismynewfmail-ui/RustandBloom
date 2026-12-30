//! The seven roads up the right wall of a great works, and what is made on them. A road is a workshop: from three to six boxes, each a storey higher than the last and a column nearer to the street. Whoever is to be made into
//! something goes up it on a table for two, a box at every stroke, and then once along the proving floor.
//!
//! What a thing is, what it costs and what it can do is no matter here: this is only how it goes through the house. Its `id` is a word that is saved and never changes.

/// A box on a road, by the station that stands in it, and what people there call the bay.
#[derive(Clone, Copy, Debug)]
pub struct Bay {
    pub station: &'static str,
    pub name: &'static str,
}
#[derive(Clone, Copy, Debug)]
pub struct Road {
    pub id: &'static str,
    pub name: &'static str,
    /// what is written over its boxes, in Meridian and in Kurogane
    pub sign: [&'static str; 2],
    /// from the fires to the street
    pub boxes: &'static [Bay],
}
const fn bay(station: &'static str, name: &'static str) -> Bay {
    Bay { station, name }
}
pub const ROADS: &[Road] = &[
    Road { id: "road1", name: "the Kennels", sign: ["KENNELS", "BEAST"], boxes: &[bay("husk.a", "Backs"), bay("last.a", "Flanks"), bay("last.d", "Blanks"), bay("fitting", "The Fitting Room"), bay("clasp.a", "Lids"), bay("saddler.a", "Baskets")] },
    Road { id: "road2", name: "the Plate Room", sign: ["PLATE ROOM", "PLATE"], boxes: &[bay("clasp.b", "Handles"), bay("husk.b", "Plates"), bay("last.b", "The Lasts"), bay("crossing.a", "Eyes Behind"), bay("saddler.b", "Seams"), bay("rasp.c", "Gloss")] },
    Road { id: "road3", name: "the Parlour", sign: ["PARLOUR", "HOUSE"], boxes: &[bay("husk.c", "Shoulders"), bay("last.c", "Little Roofs"), bay("clasp.c", "Bolts"), bay("graft.a", "The Pots"), bay("parlour", "The Show House")] },
    Road { id: "road4", name: "the Mews", sign: ["MEWS", "WHEEL"], boxes: &[bay("husk.d", "Spines"), bay("clasp.d", "Folded Hands"), bay("harp", "The Harp"), bay("saddler.c", "Saddles")] },
    Road { id: "road5", name: "the Proof House", sign: ["PROOF HOUSE", "EDGE"], boxes: &[bay("clasp.e", "Grips"), bay("rasp.a", "Triggers"), bay("crossing.b", "Sights"), bay("rasp.d", "The Governor"), bay("saddler.e", "Oil and Cell")] },
    Road { id: "road6", name: "the Lamp Room", sign: ["LAMP ROOM", "LAMP"], boxes: &[bay("clasp.f", "Shelter"), bay("crossing.c", "The Crossing"), bay("saddler.d", "Cases"), bay("rasp.e", "Glass")] },
    Road { id: "road7", name: "the Glovers", sign: ["GLOVES AND STICKS", "HAND"], boxes: &[bay("clasp.g", "Handshake"), bay("rasp.b", "The File"), bay("clasp.h", "Thimbles")] },
];

/// Where somebody is in a thing afterwards, as far as the house has to know it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Within {
    /// nobody: a limb or a plate of hers, and she looks on until she is not asked any more
    Nobody,
    /// her own head is on it: whoever comes back out of it goes over the Edge once more
    Head,
    /// she is in the brass, and her head is empty from then on: whoever comes back out of it is told into another
    Brass,
}
/// Something that is made there.
#[derive(Clone, Copy, Debug)]
pub struct Made {
    pub id: &'static str,
    /// 1 to 7
    pub road: u8,
    pub within: Within,
    /// what is asked of each box of its road (`Choice::id`); empty: the table stands there for the stroke, the machine looks at it, and nothing is done
    pub stops: &'static [&'static str],
    /// and on the proving floor: of which make, and what
    pub floor: &'static [(&'static str, &'static str)],
    /// so many tables of it an hour on the house's own account, and so many of it on a table
    pub hourly: f32,
    pub things: u8,
    /// only of somebody who is all there: never of a head that comes off the river, or of one that comes round again
    pub whole: bool,
}
use Within::*;
/// (`clasp`, `husk` and the others: what is written here has to be an option of the machine that stands there. A test asks.)
pub const MADE: &[Made] = &[
    Made { id: "hound", road: 1, within: Head, stops: &["back", "flank", "blank", "hers", "cuff", ""], floor: &[("round", "walk"), ("graver", "ask")], hourly: 4.0, things: 1, whole: false },
    Made { id: "burden", road: 1, within: Head, stops: &["back", "flank", "blank", "ordered", "bolt", "baskets"], floor: &[("round", "load"), ("graver", "ask")], hourly: 3.0, things: 1, whole: false },
    Made { id: "scout", road: 1, within: Head, stops: &["back", "flank", "blank", "ordered", "", "net"], floor: &[("round", "fly"), ("graver", "ask")], hourly: 2.0, things: 1, whole: false },
    Made { id: "orderly", road: 1, within: Head, stops: &["back", "flank", "blank", "hers", "bolt", "bag"], floor: &[("round", "walk"), ("graver", "ask")], hourly: 2.0, things: 1, whole: true },
    Made { id: "post", road: 1, within: Head, stops: &["back", "flank", "blank", "ordered", "", "bag"], floor: &[("round", "walk"), ("graver", "ask")], hourly: 1.0, things: 1, whole: false },
    Made { id: "shellback", road: 2, within: Nobody, stops: &["", "all", "suit", "", "straps", "gloss"], floor: &[("proof", "plate")], hourly: 8.0, things: 1, whole: false },
    Made { id: "brolly", road: 2, within: Nobody, stops: &["open", "", "", "", "canopy", "foot"], floor: &[("proof", "stair")], hourly: 7.0, things: 1, whole: false },
    Made { id: "hindsight", road: 2, within: Brass, stops: &["", "caps", "helm", "both", "cap", "gloss"], floor: &[("proof", "dark"), ("graver", "ask")], hourly: 3.0, things: 1, whole: false },
    Made { id: "doorward", road: 3, within: Head, stops: &["caps", "arc", "open", "pot", "step"], floor: &[("graver", "ask")], hourly: 4.0, things: 1, whole: false },
    Made { id: "nightwatch", road: 3, within: Head, stops: &["caps", "arc", "bolt", "pot", "garden"], floor: &[("graver", "ask")], hourly: 3.0, things: 1, whole: false },
    Made { id: "journeyman", road: 3, within: Head, stops: &["caps", "arc", "open", "pot", "bench"], floor: &[("graver", "ask")], hourly: 2.0, things: 1, whole: false },
    Made { id: "wireless", road: 3, within: Head, stops: &["caps", "arc", "bolt", "pot", "shelf"], floor: &[("graver", "ask")], hourly: 3.0, things: 1, whole: false },
    Made { id: "roadster", road: 4, within: Head, stops: &["caps", "fold", "wheel", "saddle"], floor: &[("round", "ride"), ("graver", "ask")], hourly: 6.0, things: 1, whole: true },
    Made { id: "backbone", road: 4, within: Nobody, stops: &["spine", "", "lash", "grip"], floor: &[("proof", "strike")], hourly: 8.0, things: 1, whole: false },
    Made { id: "sidearm", road: 5, within: Brass, stops: &["grip", "trigger", "one", "governor", "straps"], floor: &[("proof", "picture"), ("graver", "ask")], hourly: 6.0, things: 1, whole: true },
    Made { id: "longeye", road: 5, within: Brass, stops: &["open", "trigger", "one", "governor", "straps"], floor: &[("proof", "far"), ("graver", "ask")], hourly: 2.0, things: 1, whole: true },
    Made { id: "helve", road: 5, within: Nobody, stops: &["blade", "edge", "", "", "grip"], floor: &[("proof", "strike")], hourly: 8.0, things: 1, whole: false },
    Made { id: "lantern", road: 6, within: Brass, stops: &["shelter", "both", "straps", "gloss"], floor: &[("proof", "dark"), ("graver", "ask")], hourly: 5.0, things: 1, whole: false },
    Made { id: "lodestar", road: 6, within: Brass, stops: &["", "oil", "straps", "gloss"], floor: &[("proof", "names"), ("graver", "ask")], hourly: 3.0, things: 1, whole: false },
    Made { id: "valuer", road: 6, within: Brass, stops: &["", "one", "straps", "gloss"], floor: &[("graver", "ask")], hourly: 2.0, things: 1, whole: false },
    Made { id: "latchkey", road: 7, within: Nobody, stops: &["open", "bit", "cuff"], floor: &[("proof", "locks")], hourly: 7.0, things: 2, whole: false },
    Made { id: "stitch", road: 7, within: Nobody, stops: &["", "point", "pinch"], floor: &[], hourly: 5.0, things: 2, whole: false },
    Made { id: "stick", road: 7, within: Nobody, stops: &["open", "foot", "cuff"], floor: &[("proof", "stair")], hourly: 6.0, things: 2, whole: false },
];
impl Made {
    pub fn by_id(id: &str) -> Option<&'static Made> {
        MADE.iter().find(|m| m.id == id)
    }
    /// Its number in the list, counted from 1: as the machines of the right wall are told it ([`crate::station::Job::kind`]).
    pub fn kind(&self) -> u8 {
        MADE.iter().position(|m| m.id == self.id).map_or(0, |i| i as u8 + 1)
    }
    /// It stands or goes on legs or wheels of its own, and is too large for a door: it waits for whoever has ordered it on a stand in the window.
    pub fn is_large(&self) -> bool {
        self.road == 1 || self.road == 3 || self.id == "roadster"
    }
    pub fn awake(&self) -> bool {
        self.within != Nobody
    }
    /// At which box of its road limbs come on to the table that are nobody's any more: at the first machine with a flap behind it that shakes hands, if there is anything for it to do. (And with the Glovers always: whatever is made there is
    /// made of a hand, and that has to lie on the table from the beginning.)
    pub fn hands(&self) -> Option<&'static str> {
        const FLAPS: [&str; 5] = ["clasp.b", "clasp.c", "clasp.e", "clasp.f", "clasp.g"];
        road(self.road)?.boxes.iter().zip(self.stops).find(|(b, o)| FLAPS.contains(&b.station) && (!o.is_empty() || self.road == 7)).map(|(b, _)| b.station)
    }
}
/// The road with that number, 1 to 7.
pub fn road(n: u8) -> Option<&'static Road> {
    ROADS.get((n as usize).wrapping_sub(1))
}
/// On which road a station stands, and at which stop of it; none, if on none.
pub fn stop_of(station: &str) -> Option<(u8, u8)> {
    ROADS.iter().enumerate().find_map(|(r, q)| q.boxes.iter().position(|b| b.station == station).map(|k| (r as u8 + 1, k as u8)))
}
