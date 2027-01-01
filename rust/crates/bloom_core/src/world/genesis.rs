//! What whoever makes a world may settle before it is made.
//!
//! Every setting here is a number with a range, a name and a sentence, one line to each (`knobs!`), and the menu is
//! drawn from that table: whoever adds a line has added a dial. What a dial does stands where it is read, as
//! `map.set.<name>`, and nowhere else. In the middle of its range a dial changes nothing, to the last digit: that is
//! what keeps every world that was begun before there were any dials on the ground it stands on (`Genesis::before`).
//!
//! They are kept with a world, on its card, because the ground is made afresh out of them each time it is opened.

use serde::{Deserialize, Serialize};

/// The least and the most a world can measure from edge to edge, metres.
pub const LEAST: u32 = 4_000;
pub const MOST: u32 = 48_000;

/// How the land lies in the sea.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shape {
    /// Some lobes that have grown together: what there always was.
    #[default]
    Continent,
    /// One land from edge to edge, with seas in it.
    Great,
    /// Two, with a strait between them.
    Twins,
    /// Land round about a sea.
    Ring,
    /// Islands.
    Isles,
    /// A long country bent like a horn.
    Horn,
    /// Something that was dropped: deep inlets, high coasts.
    Shards,
}
impl Shape {
    pub const ALL: [(Shape, &'static str, &'static str); 7] = [
        (Shape::Continent, "Continent", "a few lands that have grown together"),
        (Shape::Great, "One land", "from edge to edge, with seas in it"),
        (Shape::Twins, "Two lands", "and a strait between them"),
        (Shape::Ring, "Ring", "land round about a sea"),
        (Shape::Isles, "Islands", "a great many, and the sea between them"),
        (Shape::Horn, "Horn", "one long country, bent round a gulf"),
        (Shape::Shards, "Shards", "as if it had been dropped: inlets and cliffs"),
    ];
    pub fn of(k: usize) -> Shape {
        Shape::ALL.get(k).map_or(Shape::Continent, |s| s.0)
    }
}

/// The pages of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Land,
    Sky,
    Peoples,
    Towns,
    History,
    Afterwards,
}
impl Page {
    pub const ALL: [(Page, &'static str, &'static str, &'static str); 6] = [
        (Page::Land, "Land", "globe", "How large it is, how it lies in the sea, and what water has made of it."),
        (Page::Sky, "Sky and soil", "cloud", "How warm, how wet, what grows on it, and what has got into the ground."),
        (Page::Peoples, "Peoples", "people", "Who was set down here, and how many of them there are by now."),
        (Page::Towns, "Towns", "tower", "How large they have grown, how close they stand, and what they are built for."),
        (Page::History, "History", "book", "How long it has been going on, and how hard it was."),
        (Page::Afterwards, "From now on", "clock", "What it will be like to live in."),
    ];
}

/// How the value of a dial is written beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// so many times as much as usual
    Times,
    /// from one thing to its opposite, nothing in the middle
    Lean,
    /// a share of all there is
    Share,
    /// so many
    Count,
    /// so many years
    Years,
}

pub struct Knob {
    pub key: &'static str,
    pub page: Page,
    pub name: &'static str,
    pub about: &'static str,
    /// the words at either end of it
    pub ends: (&'static str, &'static str),
    pub lo: f32,
    pub hi: f32,
    pub step: f32,
    pub usual: f32,
    pub how: How,
}

macro_rules! knobs {
    ($($page:ident { $($id:ident $how:ident $lo:literal $usual:literal $hi:literal $step:literal $name:literal ($a:literal $b:literal) $about:literal;)* })*) => {
        /// What a world is made with.
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(default)]
        pub struct Genesis {
            /// metres from edge to edge
            pub size: u32,
            pub shape: Shape,
            /// which of the nine were planted here, one bit each
            pub peoples: u16,
            /// how towns are laid out and houses drawn: nought as before there was a choice (`civ::scheme`)
            pub plans: u8,
            $($(#[doc = $about] pub $id: f32,)*)*
        }
        pub const KNOBS: &[Knob] = &[$($(Knob { key: stringify!($id), page: Page::$page, name: $name, about: $about, ends: ($a, $b), lo: $lo, hi: $hi, step: $step, usual: $usual, how: How::$how },)*)*];
        impl Default for Genesis {
            fn default() -> Genesis {
                Genesis { size: 32_000, shape: Shape::Continent, peoples: 0b1_1111_1111, plans: 1, $($($id: $usual,)*)* }
            }
        }
        impl Genesis {
            pub fn get(&self, key: &str) -> Option<f32> {
                match key { $($(stringify!($id) => Some(self.$id),)*)* _ => None }
            }
            /// Turn a dial, as far as it goes.
            pub fn turn(&mut self, key: &str, v: f32) -> bool {
                let Some(k) = KNOBS.iter().find(|k| k.key == key) else { return false };
                if !v.is_finite() {
                    return false;
                }
                let v = v.clamp(k.lo, k.hi);
                match key { $($(stringify!($id) => self.$id = v,)*)* _ => return false }
                true
            }
        }
    };
}

knobs! {
    Land {
        land Times 0.4 1.0 1.7 0.05 "How much land" ("mostly sea" "hardly any") "What share of it stands out of the water.";
        coast Times 0.2 1.0 2.5 0.05 "Coastline" ("smooth" "ragged") "How far the sea reaches in, and how many heads and bays that makes.";
        isles Times 0.0 1.0 4.0 0.1 "Islands" ("none" "everywhere") "Out where nothing else is.";
        peaks Times 0.0 1.0 2.2 0.05 "Mountains" ("none" "walls of them") "How hard the plates lean on one another.";
        hills Times 0.0 1.0 2.5 0.05 "Hills" ("flat" "rolling") "What the land does between the mountains.";
        worn Times 0.2 1.0 2.5 0.05 "How old the land is" ("raw" "worn down") "For how long water has run over it: young land is sheer, old land has valleys.";
        rivers Times 0.0 1.0 3.0 0.05 "Rivers" ("none" "everywhere") "How little rain it takes to make one.";
        lakes Times 0.0 1.0 3.0 0.05 "Lakes" ("none" "a lake country") "Basins that ice has scooped out.";
        fires Times 0.0 1.0 5.0 0.25 "Burning mountains" ("none" "many") "Mountains that are still being made.";
        caves Times 0.0 1.0 2.0 0.05 "Caves" ("solid rock" "hollow") "How much of what is under one's feet is not there.";
        ores Times 0.2 1.0 3.0 0.05 "Ore" ("poor" "rich") "Coal, iron, silver, and the rest of it.";
        wonders Times 0.0 1.0 2.4 0.05 "Landmarks" ("none" "one over every hill") "Arches, giants, great trees, springs, falls.";
    }
    Sky {
        heat Lean -1.0 0.0 1.0 0.05 "Warmth" ("a long winter" "a long summer") "The whole of it colder, or hotter.";
        span Times 0.0 1.0 1.4 0.05 "North and south" ("all alike" "ice to desert") "How much colder it is at the one end than at the other.";
        rain Lean -1.0 0.0 1.0 0.05 "Rain" ("dry" "drowned") "How much of it is desert, and how much is jungle.";
        woods Times 0.0 1.0 2.0 0.05 "Woods" ("bare" "overgrown") "How thick the trees stand.";
        beasts Times 0.0 1.0 3.0 0.05 "Beasts" ("none" "herds") "How many animals the land feeds.";
        blight Times 0.0 1.0 5.0 0.1 "The Blight" ("clean" "spreading") "How much of the ground is not ground any more.";
    }
    Peoples {
        places Times 0.15 1.0 2.0 0.05 "Places" ("hardly any" "shoulder to shoulder") "How many towns, villages and hamlets there are.";
        crowd Times 0.5 1.0 1.8 0.05 "People" ("half empty" "crowded") "How many live in each.";
        wealth Lean -1.0 0.0 1.0 0.05 "Money" ("poor" "rich") "What they have to build with, and what hangs on their walls.";
        mixing Times 0.0 1.0 3.0 0.1 "Living among others" ("each to their own" "everybody everywhere") "How many of them settled in somebody else's city.";
        strangers Times 0.0 1.0 3.0 0.1 "Explorers" ("nobody leaves" "half the village is out") "How many in each place cannot leave a hill alone.";
    }
    Towns {
        cities Times 0.5 1.0 1.6 0.05 "Size of the cities" ("small" "vast") "How much ground a capital takes, and what follows after it.";
        dense Times 0.0 1.0 2.0 0.05 "How close they build" ("with a garden each" "wall to wall") "Whether streets have walls, or hedges.";
        height Times 0.5 1.0 1.8 0.05 "How high they build" ("low" "towers") "What a people does when it runs out of ground.";
        marvels Times 0.0 1.0 3.0 0.1 "Great works" ("none" "in every town") "Cathedrals, arcologies, things that took three generations.";
        water Times 0.0 1.0 2.0 0.1 "Canals and moats" ("dry" "everywhere") "Water brought in among the houses on purpose.";
        walls Times 0.0 1.0 2.0 0.1 "Walls" ("open" "every village") "Who feels the need of one.";
        fields Times 0.0 1.0 2.5 0.05 "Fields" ("none" "to the horizon") "How far the ploughed land goes on behind the last house.";
        grafts Times 0.0 1.0 3.0 0.1 "What has grown in" ("only iron" "it breathes") "How far the other machinery has got into the walls of ordinary houses.";
    }
    History {
        years Years 120.0 612.0 2400.0 12.0 "How long ago" ("a few generations" "two thousand years") "Years since they were set down here.";
        strife Times 0.0 1.0 4.0 0.1 "War" ("none" "always") "How often somebody thinks it is worth it.";
        harvest Times 0.0 1.0 4.0 0.1 "The Harvest" ("never" "every few years") "How often a town is simply empty one morning.";
        luck Lean -1.0 0.0 1.0 0.05 "Luck" ("plagues and floods" "good years") "What else happened to them.";
        ruins Times 0.0 1.0 4.0 0.1 "Ruins" ("none" "under everything") "How much is left of what fell silent.";
        lost Count 0.0 7.0 20.0 1.0 "Lost cities" ("" "") "Of whoever was here before anybody. Nobody knows where they are.";
        husbandry Times 0.0 1.0 3.0 0.1 "The Husbandry" ("unseen" "over every hill") "How many works its machines keep.";
        wilds Times 0.0 1.0 3.0 0.1 "Lonely places" ("none" "many") "Shrines, mines, camps, lights, towers, far from anyone.";
        roads Times 0.0 1.0 2.0 0.1 "Roads" ("none" "everywhere") "How well the places are joined.";
    }
    Afterwards {
        pace Times 0.1 1.0 4.0 0.1 "How fast they build" ("slowly" "overnight") "What a crew gets done in a day, once the story has begun.";
        plenty Times 0.2 1.0 3.0 0.05 "What the land gives" ("want" "plenty") "How much there is to be had for whoever goes out and looks.";
        peril Times 0.0 1.0 3.0 0.1 "Danger on the road" ("safe" "deadly") "What becomes of people who travel.";
        nests Times 0.0 1.0 3.0 0.25 "Nests" ("none" "many") "How many have come down out of sight of a town.";
    }
}

/// The nine who may be planted here, each in a line.
pub const WHO: [&str; 9] = [
    "Greens, lanes and timber frames. Something under the market cross keeps time.",
    "Boulevards, domes, avenues drawn with a ruler. Everybody is counted.",
    "Glass, concrete, elevated rails. The city breathes out at night.",
    "Alleys under alleys. Rain, neon, and wires that are warm to the hand.",
    "Walled hills, black spires, one candle in every window.",
    "Cedar, snow, lanterns. The gates lead one on and on.",
    "They live in the wall of the pit, and the pit goes on.",
    "Harbours on stilts and the ribs of ships. They have a great many hooks.",
    "Mud brick, blue glaze, a mountain they built by hand for whoever is inside it.",
];

/// Somebody's idea of a world.
pub struct Preset {
    pub name: &'static str,
    pub about: &'static str,
    /// its picture (`world::emblem`)
    pub sign: &'static str,
    pub set: fn(&mut Genesis),
}
pub const PRESETS: &[Preset] = &[
    Preset { name: "As it was planted", about: "Nine peoples, one continent, six centuries.", sign: "spring", set: |_| {} },
    Preset { name: "A handful of earth", about: "Four kilometres, and all nine of them on it.", sign: "seedling", set: |g| {
        (g.size, g.places, g.cities, g.wilds, g.roads) = (4_000, 1.4, 0.75, 1.4, 1.6);
        (g.blight, g.land, g.lost) = (0.7, 1.15, 1.0);
    } },
    Preset { name: "The long way round", about: "Forty-eight kilometres. Nobody has seen all of it.", sign: "atlas", set: |g| {
        (g.size, g.shape, g.cities, g.wilds, g.lost) = (48_000, Shape::Great, 1.15, 1.4, 14.0);
    } },
    Preset { name: "Salt and smoke", about: "Islands. One goes by boat, or one stays.", sign: "water", set: |g| {
        (g.shape, g.isles, g.coast, g.land, g.rain, g.water) = (Shape::Isles, 2.6, 1.7, 0.95, 0.25, 1.6);
    } },
    Preset { name: "The metropolis", about: "Few cities, and each of them without end.", sign: "girder", set: |g| {
        (g.cities, g.crowd, g.dense, g.height, g.places, g.wealth) = (1.6, 1.6, 1.8, 1.6, 0.55, 0.25);
        (g.grafts, g.marvels, g.roads, g.hills, g.peaks) = (1.5, 2.0, 1.6, 0.6, 0.7);
    } },
    Preset { name: "The orchard", about: "It has been tended for a long time, and it is nearly ripe.", sign: "anatomy", set: |g| {
        (g.blight, g.husbandry, g.harvest, g.ruins, g.grafts, g.nests) = (4.0, 3.0, 3.2, 2.4, 3.0, 2.5);
        (g.years, g.luck, g.peril) = (1200.0, -0.5, 1.8);
    } },
    Preset { name: "The long winter", about: "The snow does not go any more. Everybody lives closer together.", sign: "snowing", set: |g| {
        (g.heat, g.rain, g.plenty, g.woods, g.dense, g.places) = (-0.8, 0.1, 0.55, 0.8, 1.5, 0.8);
    } },
    Preset { name: "The burnt country", about: "Sand, salt, and mountains with a fire in them.", sign: "hot", set: |g| {
        (g.heat, g.rain, g.fires, g.rivers, g.plenty, g.walls) = (0.75, -0.8, 3.5, 0.6, 0.6, 1.4);
    } },
    Preset { name: "Old bones", about: "Two thousand years of it, one town on top of another.", sign: "tome", set: |g| {
        (g.years, g.ruins, g.lost, g.strife, g.walls, g.worn) = (2100.0, 3.2, 16.0, 1.4, 1.6, 1.8);
    } },
    Preset { name: "Everybody's war", about: "Nobody remembers the boundary stone it began with.", sign: "foes", set: |g| {
        (g.strife, g.walls, g.luck, g.roads, g.wealth, g.peril) = (3.6, 2.0, -0.3, 0.7, -0.3, 2.2);
    } },
    Preset { name: "Market day", about: "Good roads, good years, and somebody new in every street.", sign: "coin", set: |g| {
        (g.strife, g.luck, g.roads, g.wealth, g.mixing, g.harvest) = (0.2, 0.7, 2.0, 0.5, 2.2, 0.4);
        (g.fields, g.blight) = (1.6, 0.5);
    } },
    Preset { name: "Hardly anybody", about: "A great deal of weather, and a light a long way off.", sign: "wild", set: |g| {
        (g.places, g.crowd, g.wilds, g.beasts, g.woods, g.roads) = (0.2, 0.75, 2.2, 1.8, 1.4, 0.5);
    } },
    Preset { name: "Broken coast", about: "Cliffs, inlets, castles on top of both.", sign: "windy", set: |g| {
        (g.shape, g.coast, g.peaks, g.worn, g.hills, g.walls) = (Shape::Shards, 2.2, 1.5, 0.5, 1.3, 1.5);
    } },
];

impl Genesis {
    /// What every world was made with before one could choose.
    pub fn before() -> Genesis {
        Genesis { size: 32_768, plans: 0, ..Genesis::default() }
    }
    /// From words like `size=8000 shape=isles preset=orchard peaks=1.5`, for whoever makes a world from a command line.
    /// Words that mean nothing here are somebody else's.
    pub fn said<'a>(words: impl Iterator<Item = &'a str>) -> Genesis {
        let mut g = Genesis::default();
        for (k, v) in words.filter_map(|w| w.trim_start_matches('-').split_once('=')) {
            let like = |name: &str| name.to_lowercase().replace(' ', "").contains(&v.to_lowercase().replace([' ', '_'], ""));
            match k {
                "before" => g = Genesis::before(),
                "preset" => {
                    if let Some(p) = v.parse::<usize>().ok().and_then(|i| PRESETS.get(i)).or_else(|| PRESETS.iter().find(|p| like(p.name))) {
                        g = Genesis::default();
                        (p.set)(&mut g);
                    }
                }
                "size" => g.size = v.parse().unwrap_or(g.size),
                "shape" => g.shape = Shape::ALL.iter().find(|s| like(s.1) || like(&format!("{:?}", s.0))).map_or_else(|| Shape::of(v.parse().unwrap_or(0)), |s| s.0),
                "peoples" => g.peoples = v.parse().unwrap_or(g.peoples),
                "plans" => g.plans = v.parse().unwrap_or(g.plans),
                _ => {
                    if let Ok(v) = v.parse() {
                        g.turn(k, v);
                    }
                }
            }
        }
        g.sane()
    }
    /// Whatever somebody has written into a file by hand, put right.
    pub fn sane(mut self) -> Genesis {
        self.size = self.size.clamp(LEAST, MOST);
        self.peoples &= 0b1_1111_1111;
        if self.peoples == 0 {
            self.peoples = 0b1_1111_1111;
        }
        for k in KNOBS {
            let v = self.get(k.key).unwrap_or(k.usual);
            self.turn(k.key, if v.is_finite() { v } else { k.usual });
        }
        self
    }
    /// Cells of the map to a side: as many as it takes, and a round number of them for whoever counts in sixteens.
    pub fn side(&self) -> i32 {
        ((self.size as f32 / super::map::CELL / 16.0).ceil() as i32 * 16).max(128)
    }
    /// How large it is beside the world there always was: of a side, and of the whole.
    pub fn breadth(&self) -> f32 {
        self.size as f32 / 32_768.0
    }
    pub fn area(&self) -> f32 {
        self.breadth() * self.breadth()
    }
    pub fn has(&self, people: u8) -> bool {
        people > 8 || self.peoples >> people & 1 == 1
    }
    /// What is different about it from the usual, in a few words, for the card of a saved world.
    pub fn text(&self) -> String {
        let mut v = vec![format!("{:.0} km", self.size as f32 / 1000.0)];
        if self.shape != Shape::Continent {
            v.push(Shape::ALL.iter().find(|s| s.0 == self.shape).map_or("", |s| s.1).to_lowercase());
        }
        let n = self.peoples.count_ones();
        if n < 9 {
            v.push(if n == 1 { "one people".into() } else { format!("{n} peoples") });
        }
        let turned = KNOBS.iter().filter(|k| self.get(k.key).is_some_and(|v| (v - k.usual).abs() > 1e-4)).count();
        if turned > 0 {
            v.push(format!("{turned} thing{} set otherwise", if turned == 1 { "" } else { "s" }));
        }
        v.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dial_turns_and_stops() {
        let mut g = Genesis::default();
        for k in KNOBS {
            assert!(k.lo <= k.usual && k.usual <= k.hi && k.step > 0.0, "{}", k.key);
            assert_eq!(g.get(k.key), Some(k.usual), "{}", k.key);
            assert!(g.turn(k.key, 1e9) && g.get(k.key) == Some(k.hi), "{}", k.key);
            assert!(g.turn(k.key, -1e9) && g.get(k.key) == Some(k.lo), "{}", k.key);
            assert!(!g.turn(k.key, f32::NAN) && g.get(k.key) == Some(k.lo));
            assert!(Page::ALL.iter().any(|p| p.0 == k.page));
        }
        assert!(!g.turn("moon", 1.0) && g.get("moon").is_none());
    }

    /// A card written by hand, an old one and one from a later game all open.
    #[test]
    fn a_card_from_anywhere() {
        let g: Genesis = serde_json::from_str("{}").expect("nothing said");
        assert_eq!(g, Genesis::default());
        let g: Genesis = serde_json::from_str(r#"{"size": 900000, "peoples": 0, "peaks": 77.0, "what comes later": 3}"#).expect("odd things said");
        let g = g.sane();
        assert_eq!((g.size, g.peoples, g.peaks), (MOST, 0b1_1111_1111, 2.2));
        for p in PRESETS {
            let mut g = Genesis::default();
            (p.set)(&mut g);
            assert_eq!(g.clone().sane(), g, "{} is not to be had", p.name);
            let back: Genesis = serde_json::from_str(&serde_json::to_string(&g).expect("text")).expect("read");
            assert_eq!(back, g);
        }
        // (the two that stand for the ground of old worlds)
        assert_eq!(Genesis::before().side(), super::super::map::USUAL);
        assert!(Genesis::before().breadth() == 1.0 && Genesis::before().area() == 1.0);
        for s in (LEAST..=MOST).step_by(1000) {
            let g = Genesis { size: s, ..Genesis::default() };
            assert!(g.side() % 16 == 0 && g.side() as f32 * super::super::map::CELL >= s as f32);
        }
    }
}
