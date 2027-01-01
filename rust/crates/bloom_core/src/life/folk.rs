//! Everyone alive on the first morning, and how they came to be who they are.
//!
//! Families come first: elder couples from the founding stock, their grown children
//! paired off across the town, grandchildren crossed from both. Then every bench in
//! every building finds the pair of hands that suits it best.

use super::item::{self, *};
use super::person::{Id, *};
use crate::body::hair::HairStyle;
use crate::body::wardrobe::{self, Slot};
use crate::civ::arch::{self, Cat, *};
use crate::civ::history::Kind;
use crate::civ::land::Land;
use crate::civ::names;
use crate::civ::style::{CROWN, DEEP, GRAU, HEARTH, KURO, METRO, OSSU, SALT, YUKI};
use crate::civ::town::{SpotKind, Town};
use crate::genome::{Genome, Population, Temper, HUMAN};
use crate::rng::{hash, Rng};
use crate::time::{Clock, DAY};
use crate::world::block::{self, *};
use crate::world::props;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

pub const CULTURE_TAG: [&str; 10] = ["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu", "stock"];

/// A building as a going concern: whose it is, who works there, what is on the shelves.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Firm {
    pub name: String,
    pub owner: Id,
    pub staff: Vec<Id>,
    /// each profession block answers to exactly one person
    pub benches: Vec<(u16, Id)>,
    pub stock: Bag,
    pub coins: f32,
    pub open: (f32, f32),
    /// what trade it follows, when it has one
    pub trade: u16,
    /// taken in and paid out since midnight
    pub took: f32,
    pub paid: f32,
    /// what a day has lately left over
    #[serde(default)]
    pub earn: f32,
    /// how many have been in since the doors opened
    #[serde(default)]
    pub calls: u32,
    /// how good the benches are: 0 plain .. 3 a master's
    #[serde(default)]
    pub grade: u8,
    /// who else has money in it, and how large a part
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shares: Vec<(Id, f32)>,
    /// how many weapons it has ever had in: no two of them are the same one (`armoury`)
    #[serde(default, skip_serializing_if = "is_none")]
    pub had: u32,
    /// shut in the middle of the day, from and until
    #[serde(default)]
    pub noon: (f32, f32),
    /// the day of the week on which it does not open; 7 for none (`hours`)
    #[serde(default = "super::hours::never")]
    pub rest: u8,
    /// when somebody who works there last left off
    #[serde(default)]
    pub tended: f64,
    /// who kept it when somebody was asked for its name (`llm::signs`); nobody, for what the grammar called it
    #[serde(default)]
    pub named: Id,
    /// what stands under the name in small letters, when somebody has thought of something
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub says: String,
    /// and what it was called before, for as long as that stands anywhere in writing
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub once: String,
}
fn is_none(n: &u32) -> bool {
    *n == 0
}
impl Default for Firm {
    fn default() -> Firm {
        Firm {
            name: String::new(), owner: 0, staff: vec![], benches: vec![], stock: Bag::default(), coins: 0.0, open: (0.0, 0.0), trade: 0, took: 0.0, paid: 0.0, earn: 0.0, calls: 0, grade: 0, shares: vec![],
            had: 0, noon: (0.0, 0.0), rest: super::hours::NEVER, tended: 0.0, named: 0, says: String::new(), once: String::new(),
        }
    }
}
impl Firm {
    /// Do its hours take in this one, on a day when it opens?
    pub fn is_open(&self, hour: f32) -> bool {
        let (a, b) = self.open;
        ((hour >= a && hour < b) || hour + 24.0 < b) && !(hour >= self.noon.0 && hour < self.noon.1)
    }
}

pub type Lots = FxHashMap<(u16, u16), Firm>;

/// Allele frequencies that make each people look like themselves.
fn stock(culture: u8, seed: u64) -> Population {
    let bias: &[(&'static str, u8, f32)] = match culture {
        HEARTH => &[("MC1R", 1, 2.6), ("MC1R", 2, 2.2), ("BNC2", 1, 1.6), ("OCA2", 1, 1.8), ("KITLG", 1, 1.3)],
        CROWN => &[("KITLG", 1, 1.6), ("HERC2", 1, 1.4), ("SLC24A4", 1, 1.4), ("FOXE1", 1, 1.5)],
        KURO => &[("KITLG", 1, 0.1), ("HERC2", 1, 0.15), ("EDAR", 1, 3.0), ("PRDM16", 1, 1.8), ("TYRP1", 1, 0.3), ("MC1R", 1, 0.0), ("MC1R", 2, 0.0)],
        GRAU => &[("HERC2", 1, 1.9), ("SLC45A2", 0, 0.3), ("SLC24A5", 0, 0.2), ("KITLG", 1, 0.7), ("RUNX2", 1, 1.6)],
        YUKI => &[("KITLG", 1, 0.2), ("HERC2", 1, 0.4), ("EDAR", 1, 2.6), ("SLC45A2", 0, 0.2), ("SLC24A5", 0, 0.1), ("PRDM16", 1, 2.0), ("MC1R", 1, 0.2), ("MC1R", 2, 0.2)],
        DEEP => &[("ACTN3", 1, 1.7), ("LCORL", 0, 1.5), ("HMGA2", 0, 1.5), ("IRF4", 1, 1.8), ("COL1A1", 1, 0.4)],
        SALT => &[("KITLG", 1, 2.2), ("SLC24A5", 0, 1.8), ("DRD4", 1, 1.6), ("BNC2", 1, 1.5)],
        OSSU => &[("SLC24A5", 0, 5.0), ("SLC45A2", 0, 2.2), ("TCHH", 0, 1.6), ("KRT71", 1, 1.7), ("KITLG", 1, 0.2), ("HERC2", 1, 0.3), ("MC1R", 1, 0.1), ("MC1R", 2, 0.1)],
        _ => &[],
    };
    // (and of what was looked for later, `genome::LATER`: none of this changes anybody's eyes or hair, for it is thrown with other dice. Whoever ploughs is sturdy; the great families of the
    // Crownlands and the people of the river carry their heads high, and those who live underground carry them between their shoulders; there is iron in a chin from Grauholt)
    let late: &[(&'static str, u8, f32)] = match culture {
        HEARTH => &[("IGF1R", 2, 1.5), ("GRB14", 1, 1.4), ("PPARG", 1, 1.3)],
        CROWN => &[("HOXA4", 1, 1.9), ("IGF1R", 0, 1.4), ("DCHS2", 1, 1.3), ("SUPT3H", 1, 1.3)],
        KURO => &[("IGF1R", 0, 2.0), ("GRB14", 0, 1.4), ("MSX1", 0, 1.6), ("GSC", 0, 1.4)],
        GRAU => &[("DCHS2", 1, 1.9), ("GSC", 1, 1.6), ("PPARG", 0, 1.3), ("SUPT3H", 0, 1.3)],
        YUKI => &[("MSX1", 0, 1.7), ("DCHS2", 0, 1.5), ("SUPT3H", 1, 1.4), ("HOXA4", 0, 1.2)],
        DEEP => &[("HOXA4", 0, 2.6), ("IGF1R", 2, 2.0), ("GSC", 1, 1.6), ("GRB14", 1, 1.6)],
        SALT => &[("PPARG", 1, 1.6), ("DCHS2", 1, 1.5), ("MSX1", 1, 1.5)],
        OSSU => &[("HOXA4", 1, 2.8), ("IGF1R", 0, 1.6), ("PPARG", 1, 1.5), ("MSX1", 1, 1.5)],
        _ => &[],
    };
    Population { seed: hash(seed, &[culture as i64, 77]), drift: 0.12, bias: bias.iter().chain(late).copied().collect() }
}

pub fn founder(culture: u8, male: bool, seed: u64, r: &mut Rng) -> Genome {
    Genome::founder(&HUMAN, &stock(culture, seed), male, r)
}

/// Temperament in the words a neighbour would use.
pub fn persona(t: &Temper, r: &mut Rng) -> Vec<String> {
    let mut v: Vec<(f32, &str)> = vec![];
    for (x, hi, lo) in [
        (t.extra, "outgoing", "shy"),
        (t.agree, "kind", "blunt"),
        (t.consc, "diligent", "careless"),
        (t.neuro, "anxious", "steady"),
        (t.novelty, "adventurous", "homebody"),
        (t.aggro, "hot-tempered", "gentle"),
        (t.empathy, "caring", "cold"),
        (t.self_control, "disciplined", "impulsive"),
        (t.open, "curious", "practical"),
        (t.bond, "loyal", "restless"),
        (t.passion, "romantic", "reserved"),
        (t.learn, "clever", "plain-spoken"),
    ] {
        v.push((x.abs(), if x > 0.0 { hi } else { lo }));
    }
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out: Vec<String> = v.iter().take(4).filter(|x| x.0 > 0.45).map(|x| x.1.to_string()).collect();
    out.push(if t.chrono > 0.62 { "night owl" } else if t.chrono < 0.25 { "early bird" } else { "daydreamer" }.into());
    // what they are like in a room full of people, when that is what one notices first
    let sour = -t.extra + 0.5 * t.neuro - 0.3 * t.agree;
    if t.extra > 1.15 {
        out.push("life of the party".into());
    } else if t.extra < -1.1 {
        out.push(if r.chance(0.3) { "goth" } else { "loner" }.into());
    } else if sour > 0.95 {
        out.push(if r.chance(0.4) { "goth" } else { "gloomy" }.into());
    }
    out.push(r.pick(&["bookish", "sporty", "musical", "devout", "sceptical", "vain", "thrifty", "generous", "gossip", "tidy", "messy", "superstitious", "joker", "preppy", "tomboyish", "dreamy", "stubborn", "greedy", "honest", "sly", "brave", "squeamish"]).to_string());
    out
}

/// What someone reaches for in the wardrobe, by trade and by nature.
pub fn style_tags(p: &Person, wealth: f32, adult: bool, on_duty: bool) -> Vec<(&'static str, f32)> {
    let mut v: Vec<(&'static str, f32)> = vec![(CULTURE_TAG[(p.culture as usize).min(9)], 1.0)];
    let trade: &[&str] = match p.role {
        Role::Smith => &["smith", "maker"],
        Role::Baker => &["baker", "cook"],
        Role::Cook => &["cook"],
        Role::Butcher | Role::Dairy | Role::Tanner | Role::Chandler => &["butcher", "maker"],
        Role::Keeper | Role::Barista | Role::Trader => &["shop"],
        Role::Barkeep | Role::Waiter => &["tavern"],
        Role::Weaver | Role::Tailor | Role::Potter | Role::Glazier | Role::Carpenter | Role::Printer => &["maker"],
        Role::Medic | Role::Nurse | Role::Apothecary | Role::Barber => &["medic"],
        Role::Scientist => &["scholar", "tech"],
        Role::Teacher | Role::Scholar | Role::Librarian | Role::Scribe | Role::Child => &["scholar"],
        Role::Clerk | Role::Courier | Role::Reporter => &["office"],
        Role::Banker | Role::Judge => &["banker", "office"],
        Role::Mayor => &["leader", "office"],
        Role::Ruler => &["leader", "noble"],
        Role::Guard | Role::Captain => &["guard", "police"],
        // (their own clothes are their own)
        Role::Firefighter if on_duty => &["fire"],
        Role::Soldier | Role::Gladiator => &["soldier"],
        Role::Priest | Role::Monk | Role::Gravedigger => &["priest", "shrine"],
        Role::Minstrel | Role::Actor | Role::Painter | Role::Jeweller => &["artist", "musician"],
        Role::Dancer | Role::Dealer => &["night", "extra"],
        Role::Servant | Role::Porter | Role::Caretaker => &["servant"],
        Role::Farmer | Role::Herder | Role::Gardener | Role::Beekeeper | Role::Miller | Role::Brewer => &["farmer"],
        Role::Miner => &["miner"],
        Role::Mason | Role::Builder | Role::Labourer | Role::Woodcutter | Role::Shipwright => &["builder", "maker"],
        Role::Engineer | Role::Mechanic => &["maker", "tech"],
        Role::Explorer | Role::Wanderer => &["explorer"],
        Role::Hunter => &["hunter", "explorer"],
        Role::Trainer => &["sport"],
        Role::Beggar => &["beggar", "poor"],
        Role::Raider => &["thug", "outcast"],
        Role::Fisher | Role::Sailor => &["salt"],
        Role::Stock | Role::Cuckoo | Role::None | Role::Firefighter => &[],
    };
    let lead = matches!(p.role, Role::Ruler | Role::Mayor);
    for t in trade {
        v.push((t, if lead { 3.0 } else if on_duty { 1.7 } else { 0.15 }));
    }
    if on_duty {
        return v;
    }
    for (tag, wear) in [("outgoing", "extra"), ("sporty", "sport"), ("preppy", "preppy"), ("romantic", "soft"), ("gentle", "soft"), ("kind", "soft"), ("night owl", "night"), ("goth", "night"), ("hot-tempered", "thug"), ("adventurous", "explorer"), ("bookish", "scholar"), ("vain", "rich"), ("tomboyish", "maker"), ("musical", "musician"), ("clever", "scholar")] {
        if p.has_tag(tag) && (adult || !matches!(wear, "extra" | "night" | "thug")) {
            v.push((wear, 0.7));
        }
    }
    if wealth > 0.7 { v.push(("rich", 1.0)) }
    if wealth < 0.2 { v.push(("poor", 1.0)) }
    if !adult { v.push(("young", 0.8)) }
    v
}

/// The tag of what the watch of each people wears, and nobody else.
pub const WATCH_TAG: [&str; 9] = ["watch0", "watch1", "watch2", "watch3", "watch4", "watch5", "watch6", "watch7", "watch8"];
/// Soldiers wear what armour there is, and the hat of that people's watch.
const LEVY_TAG: [&str; 9] = ["levy0", "levy1", "levy2", "levy3", "levy4", "levy5", "levy6", "levy7", "levy8"];

/// Is theirs work one has clothes of its own for? (In a city that was never empty there is no such work: whatever one does there,
/// one does it in the same clothes.)
pub fn has_work_clothes(p: &Person) -> bool {
    !p.elder && matches!(
        p.role,
        Role::Smith | Role::Baker | Role::Cook | Role::Butcher | Role::Medic | Role::Nurse | Role::Guard | Role::Captain | Role::Soldier | Role::Miner | Role::Priest | Role::Monk
            | Role::Scientist | Role::Servant | Role::Firefighter | Role::Barkeep | Role::Waiter | Role::Mason | Role::Builder | Role::Mechanic | Role::Gladiator | Role::Banker | Role::Clerk
    )
}
/// What somebody puts on to go to work, which their employer sees to; `of` is the people whose town it is, for the watch
/// wears what that town's watch wears, wherever they were born.
pub fn work_clothes(p: &Person, of: u8, cold: f32, r: &mut Rng) -> Vec<wardrobe::Garment> {
    if !has_work_clothes(p) {
        return vec![];
    }
    let w = [0.08, 0.3, 0.52, 0.76, 1.0][p.class() as usize];
    let mut tags = style_tags(p, w, true, true);
    match p.role {
        Role::Guard | Role::Captain => tags.push((WATCH_TAG[(of as usize).min(8)], 2.0)),
        Role::Soldier => tags.push((LEVY_TAG[(of as usize).min(8)], 2.0)),
        _ => {}
    }
    let lead = matches!(p.role, Role::Banker);
    let o = wardrobe::dress(p.male, true, &tags, w.max(0.45), if lead { 0.9 } else { 0.4 }, cold * 0.5, r);
    o.items.into_iter().filter(|g| matches!(g.slot(), Slot::OuterTop | Slot::OuterBottom | Slot::Hat | Slot::Jacket | Slot::Hands | Slot::Waist)).collect()
}

/// Give someone clothes fit for their purse, their work and the weather.
pub fn clothe(p: &mut Person, of: u8, clock: &Clock, cold: f32, r: &mut Rng) {
    if p.made() {
        super::made::clothe(p, of, cold, r);
        return;
    }
    let adult = p.adult(clock);
    let w = [0.08, 0.3, 0.52, 0.76, 1.0][p.class() as usize];
    let lead = matches!(p.role, Role::Ruler | Role::Mayor | Role::Judge | Role::Banker);
    if p.elder {
        p.wear = wardrobe::elder(p.male, adult, &p.family, if lead { 0.95 } else { 0.25 + 0.5 * w }, cold, r);
        return;
    }
    let formal = if lead { 0.95 } else { (0.25 + 0.4 * w + r.normal(0.0, 0.12)).clamp(0.05, 0.9) };
    p.wear = wardrobe::dress(p.male, adult, &style_tags(p, w, adult, false), w, formal, cold, r);
    // (a fire coat and a helmet go with the work, and hang where that is done. What they have on instead is thrown with dice
    // of their own: nobody who is dressed after them is to look any different for it)
    let lent: Vec<Slot> = p.wear.items.iter().filter(|g| g.def().private()).map(|g| g.slot()).collect();
    if !lent.is_empty() {
        let tags: Vec<_> = style_tags(p, w, adult, false).into_iter().filter(|t| t.0 != "fire").collect();
        let own = wardrobe::dress(p.male, adult, &tags, w, formal, cold, &mut Rng::new(crate::rng::hash(p.born.to_bits(), &[0xF1_2E])));
        p.wear.items.retain(|g| !g.def().private());
        for g in own.items.into_iter().filter(|g| lent.contains(&g.slot())) {
            let _ = p.wear.put(g);
        }
    }
    (p.garb, p.trunk) = Default::default();
    if adult {
        p.closet = work_clothes(p, of, cold, r);
        p.suited = Some(p.role);
    }
}

/// Which trade a bench belongs to, given the building it stands in.
pub fn role_at(bench: block::Id, a: u16) -> Role {
    let a = arch::kin(a);
    match bench {
        ST_WORKBENCH => match a {
            JOINERY | FURNITURE | TOYSHOP | LOFT => Role::Carpenter,
            SMITHY | TOOLSHOP | FOUNDRY => Role::Smith,
            TANNERY | COBBLER => Role::Tanner,
            MASON => Role::Mason,
            BOATYARD | MEGA_HULK => Role::Shipwright,
            FACTORY => Role::Labourer,
            GARAGE | ELECTRONICS | ANDROID_FACTORY | RECYCLER => Role::Mechanic,
            SAWMILL => Role::Woodcutter,
            GLASSWORKS => Role::Glazier,
            BINDERY | BOOKSHOP => Role::Printer,
            MINE_HEAD | MEGA_PIT => Role::Engineer,
            _ => Role::None,
        },
        ST_FORGE | ST_ANVIL => Role::Smith,
        ST_OVEN => Role::Baker,
        ST_STOVE => Role::Cook,
        ST_BUTCHER => if a == FISHERY { Role::Fisher } else { Role::Butcher },
        ST_COUNTER | ST_REGISTER | ST_STALL => match a { CASINO => Role::Dealer, BANK => Role::Banker, STATION | POST_OFFICE => Role::Clerk, _ => Role::Keeper },
        ST_ESPRESSO => Role::Barista,
        ST_TAP => Role::Barkeep,
        ST_LOOM => Role::Weaver,
        ST_SEWING => if a == FACTORY { Role::Labourer } else { Role::Tailor },
        ST_WHEEL => Role::Potter,
        ST_KILN => if a == GLASSWORKS { Role::Glazier } else { Role::Potter },
        ST_SAW => if a == SAWMILL { Role::Woodcutter } else { Role::Carpenter },
        ST_TANNER => Role::Tanner,
        ST_BREWER => if a == SOAPWORKS { Role::Chandler } else { Role::Brewer },
        ST_CHEESE => Role::Dairy,
        ST_MILL => Role::Miller,
        ST_APOTHECARY => Role::Apothecary,
        ST_SURGERY => Role::Medic,
        ST_DESK => if a == LIBRARY { Role::Librarian } else { Role::Clerk },
        ST_TERMINAL | ST_GENERATOR => Role::Engineer,
        ST_LECTERN => match a { SCHOOL | ORPHANAGE => Role::Teacher, ACADEMY => Role::Scholar, LIBRARY => Role::Librarian, _ => Role::Priest },
        ST_ALTAR => Role::Priest,
        ST_GUARD => Role::Guard,
        ST_VAULT => Role::Banker,
        ST_PRESS => Role::Printer,
        ST_JEWELER => Role::Jeweller,
        ST_BARBER => Role::Barber,
        ST_STAGE => if a == THEATRE { Role::Actor } else { Role::Minstrel },
        ST_LAB => Role::Scientist,
        ST_BEEHIVE => Role::Beekeeper,
        ST_COOP | ST_TROUGH => Role::Herder,
        ST_COMPOST => Role::Gardener,
        _ => Role::None,
    }
}

/// People a place needs besides those with benches.
fn staff_of(a: u16) -> Vec<Role> {
    let mut v = vec![];
    for t in ARCHES[a as usize].staff.split(',').filter(|t| !t.is_empty()) {
        let (n, k) = t.split_once('*').map_or((t, 1), |(n, k)| (n, k.parse().unwrap_or(1)));
        let role = match n {
            "farmhand" => Role::Farmer, "caretaker" | "attendant" | "keeper" => Role::Caretaker, "servant" => Role::Servant, "guard" => Role::Guard, "ruler" => Role::Ruler,
            "landlord" | "seller" => Role::Keeper, "painter" => Role::Painter, "waiter" | "hostess" => Role::Waiter, "minstrel" | "choir" => Role::Minstrel, "porter" | "usher" => Role::Porter,
            "cook" => Role::Cook, "dancer" => Role::Dancer, "dealer" => Role::Dealer, "actor" => Role::Actor, "trainer" => Role::Trainer, "gladiator" => Role::Gladiator,
            "gardener" => Role::Gardener, "mayor" => Role::Mayor, "clerk" | "envoy" | "stationmaster" => Role::Clerk, "captain" | "warden" => Role::Captain, "judge" => Role::Judge,
            "librarian" => Role::Librarian, "scribe" => Role::Scribe, "teacher" => Role::Teacher, "scholar" | "curator" => Role::Scholar, "medic" => Role::Medic, "nurse" | "matron" => Role::Nurse,
            "courier" => Role::Courier, "banker" => Role::Banker, "guildmaster" => Role::Trader, "firefighter" => Role::Firefighter, "soldier" => Role::Soldier, "reporter" => Role::Reporter,
            "priest" => Role::Priest, "acolyte" | "monk" => Role::Monk, "gravedigger" => Role::Gravedigger, "woodcutter" => Role::Woodcutter, "weaver" => Role::Weaver, "tanner" => Role::Tanner,
            "labourer" => Role::Labourer, "foreman" | "engineer" => Role::Engineer, "smelter" => Role::Smith, "mason" => Role::Mason, "shipwright" => Role::Shipwright, "groom" | "herder" => Role::Herder,
            "miller" => Role::Miller, "beekeeper" => Role::Beekeeper, "vintner" | "brewer" => Role::Brewer, "fisher" => Role::Fisher, "mechanic" => Role::Mechanic, "miner" => Role::Miner,
            "sailor" => Role::Sailor, "wanderer" => Role::Wanderer,
            "apprentice" => match arch::kin(a) { SMITHY => Role::Smith, JOINERY => Role::Carpenter, POTTERY => Role::Potter, GLASSWORKS => Role::Glazier, _ => Role::Chandler },
            _ => Role::Labourer,
        };
        for _ in 0..k {
            v.push(role);
        }
    }
    v
}

/// What stands on the shelves of each trade, by name.
pub fn wares(a: u16) -> &'static [(&'static str, u16)] {
    match arch::kin(a) {
        BAKERY => &[("loaf of bread", 14), ("pie", 5), ("cake", 3), ("pastry", 10), ("flour", 20)],
        BUTCHER => &[("cut of meat", 14), ("hanging ham", 4), ("salt", 8), ("bone", 6)],
        GROCER => &[("apple", 20), ("carrot", 18), ("tomato", 16), ("ear of maize", 12), ("egg", 16), ("milk", 10), ("wheel of cheese", 5), ("sugar", 8), ("honey", 4), ("preserve jar", 6)],
        GENERAL => &[("rope", 6), ("torch", 24), ("lantern", 6), ("bucket", 3), ("travel ration", 10), ("candle", 10), ("bandage", 8), ("wheat seed", 16), ("carrot seed", 12), ("flint and steel", 3), ("soap", 6), ("map", 1), ("compass", 1), ("needle and thread", 2), ("fishing rod", 2)],
        TAILOR | WEAVER => &[("cloth", 24), ("thread", 30), ("dye", 8), ("needle and thread", 3)],
        COBBLER | TANNERY => &[("leather", 14), ("raw hide", 8), ("parchment", 6)],
        JEWELLER => &[("ruby", 2), ("sapphire", 2), ("gold ingot", 2), ("silver ingot", 4), ("compass", 2), ("goblet of wine", 3), ("wall clock", 2)],
        BOOKSHOP | BINDERY | LIBRARY => &[("book", 14), ("paper", 30), ("ink", 8), ("map", 2), ("letter", 6), ("parchment", 6)],
        FLORIST | GREENHOUSE => &[("flower seed", 14), ("cut flower", 10), ("vase of flowers", 6), ("potted plant", 4), ("bonsai", 2), ("healing herbs", 12), ("tomato seed", 10), ("maize seed", 10)],
        BARBER | SOAPWORKS => &[("soap", 14), ("candle", 14), ("beeswax", 8), ("antiseptic", 2)],
        PHARMACY | CLINIC | HOSPITAL => &[("bandage", 20), ("painkillers", 12), ("antiseptic", 8), ("burn salve", 5), ("antibiotics", 5), ("healing herbs", 14), ("antidote", 3), ("suture kit", 4), ("splint", 6), ("tourniquet", 4), ("morphine", 2), ("bag of blood", 2)],
        TOYSHOP => &[("wooden toy", 12), ("chess set", 3), ("drum", 2)],
        FURNITURE | JOINERY => &[("chair", 4), ("stool", 4), ("table", 2), ("side table", 2), ("oak planks", 40), ("nails", 60)],
        TOOLSHOP | SMITHY => &[("axe", 3), ("pickaxe", 3), ("shovel", 3), ("hoe", 2), ("hammer", 2), ("saw", 2), ("nails", 80), ("iron ingot", 12), ("coal", 24)],
        // (weapons are not wares like others, of which there are so many: see `armoury`)
        ARMS => &[("arrow", 40), ("cartridge", 60), ("heavy cartridge", 30), ("shotgun shell", 24), ("powder and shot", 12), ("gunpowder", 10), ("gun oil", 5)],
        BARRACKS | WATCH_HOUSE | PRISON => &[("handcuffs", 6), ("bandage", 10), ("travel ration", 12), ("gun oil", 2)],
        PAWN => &[("guitar", 1), ("radio", 1), ("trophy", 1), ("painting", 1), ("compass", 1), ("lockpick", 3), ("wall clock", 1), ("telephone", 1)],
        MART => &[("travel ration", 14), ("bottle", 12), ("bowl of noodles", 10), ("painkillers", 6), ("newspaper", 8), ("power cell", 6), ("soap", 5)],
        ELECTRONICS => &[("handset", 3), ("radio", 3), ("computer", 2), ("power cell", 14), ("circuit board", 6), ("wire", 20), ("television", 2), ("telephone", 3)],
        DEPARTMENT => &[("cloth", 12), ("vase of flowers", 4), ("table lamp", 4), ("mirror", 3), ("wall clock", 3), ("soap", 8), ("wooden toy", 5)],
        MARKET_HALL => &[("apple", 24), ("carrot", 20), ("grain", 40), ("egg", 20), ("fish", 12), ("cut of meat", 8), ("honey", 6), ("cloth", 10), ("rope", 4), ("healing herbs", 10), ("raw hide", 6)],
        CAFE => &[("mug of coffee", 20), ("pastry", 10), ("cake", 4), ("cup of tea", 12), ("hot meal", 6), ("sugar", 10)],
        TAVERN | INN | MEGA_HULK => &[("tankard of beer", 30), ("hot meal", 12), ("bottle", 8), ("goblet of wine", 10), ("loaf of bread", 8)],
        HOTEL | RESTAURANT => &[("hot meal", 20), ("goblet of wine", 16), ("cake", 5), ("glass of water", 16)],
        NOODLES | STREETFOOD => &[("bowl of noodles", 24), ("sushi board", 10), ("cup of tea", 14), ("bottle", 8)],
        TEAHOUSE => &[("cup of tea", 24), ("pastry", 10), ("teapot", 3)],
        CLUB | CASINO => &[("bottle", 24), ("goblet of wine", 24), ("stimulant", 2)],
        POTTERY => &[("vase of flowers", 4), ("plate", 14), ("mug of coffee", 6), ("teapot", 3), ("lump of clay", 30)],
        GLASSWORKS => &[("glass", 24), ("paned window", 12), ("glass of water", 10), ("glassware", 4)],
        DAIRY => &[("milk", 18), ("wheel of cheese", 10)],
        WINERY | BREWERY => &[("goblet of wine", 20), ("tankard of beer", 24), ("bottle", 14), ("grain", 20)],
        FISHERY => &[("fish", 26), ("salt", 8)],
        SMOKEHOUSE => &[("hanging ham", 8), ("fish", 8), ("cut of meat", 6)],
        GRANARY | WINDMILL | WATERMILL => &[("grain", 60), ("flour", 40), ("sack of grain", 6)],
        BARN | STABLE | COOP | FIELD | ORCHARD | PASTURE => &[("grain", 24), ("apple", 10), ("egg", 10), ("milk", 6), ("wool", 8), ("raw hide", 3), ("wheat seed", 20), ("hoe", 1), ("sickle", 1)],
        MASON | QUARRY => &[("cobblestone", 60), ("stone brick", 40), ("plaster", 14), ("pickaxe", 2)],
        MINE_HEAD | MEGA_PIT | FOUNDRY => &[("coal", 50), ("iron ingot", 24), ("copper ingot", 12), ("pickaxe", 4), ("gunpowder", 6), ("lantern", 6)],
        SAWMILL => &[("oak planks", 60), ("spruce planks", 40), ("stick", 40), ("axe", 2)],
        WAREHOUSE => &[("cloth", 20), ("iron ingot", 14), ("grain", 40), ("rope", 8), ("glass", 16), ("coal", 30)],
        LABORATORY | ACADEMY => &[("antibiotics", 4), ("circuit board", 3), ("glassware", 4), ("power cell", 6), ("morphine", 2), ("book", 8)],
        FACTORY => &[("cloth", 20), ("gear", 16), ("wire", 16), ("nails", 100), ("spring", 10)],
        BOATYARD | WHARF => &[("rope", 14), ("fish", 14), ("oak planks", 30), ("travel ration", 10)],
        CAMP => &[("travel ration", 6), ("rope", 2), ("bandage", 4), ("cut of meat", 3)],
        APIARY => &[("honey", 10), ("beeswax", 10)],
        GARAGE | GENERATOR => &[("oil", 10), ("gear", 10), ("wire", 12), ("scrap metal", 20)],
        // (and what is sold here by the piece, which is another matter: whoever deals in parts puts them there)
        ANDROID_FACTORY => &[("power cell", 16), ("circuit board", 10), ("wire", 20), ("oil", 12), ("spring", 16), ("gear", 14), ("rubber", 10)],
        RECYCLER => &[("scrap metal", 60), ("wire", 24), ("gear", 18), ("spring", 14), ("circuit board", 4), ("rubber", 14), ("spent cell", 20), ("oil", 4)],
        BANK => &[("gold ingot", 6), ("silver ingot", 10)],
        CHAPEL | CATHEDRAL | TEMPLE | SHRINE | MONASTERY | PAGODA => &[("candle", 16), ("healing herbs", 8), ("loaf of bread", 6), ("book", 3)],
        SCHOOL => &[("book", 10), ("paper", 20), ("ink", 4)],
        TOWN_HALL | COURTHOUSE | GUILDHALL | EMBASSY | POST_OFFICE | PRESS_HOUSE => &[("paper", 20), ("ink", 6), ("letter", 8), ("newspaper", 6)],
        _ => &[],
    }
}

/// Does the place sell to whoever walks in?
pub fn sells(a: u16) -> bool {
    let a = arch::kin(a);
    let d = &ARCHES[a as usize];
    matches!(d.cat, Cat::Shop | Cat::Table) || matches!(a, POTTERY | GLASSWORKS | SOAPWORKS | DAIRY | WINERY | FISHERY | SMITHY | JOINERY | CLUB | CASINO | PHARMACY | BINDERY | CAMP | MEGA_HULK | RECYCLER)
}

/// Which of two or three weapons somebody had used to be a throw of these dice, and what there was to load it with
/// another. They are thrown as they always were, and nobody looks: the same seed is to go on giving the same people.
/// What all of it was worth then: a weapon, and each of what it was fed with, if it was fed.
fn idle_throw(c: u8, role: Role, r: &mut Rng) -> f32 {
    const BLADE: (f32, f32) = (40.0, 0.0);
    const LONG: (f32, f32) = (160.0, 0.8);
    let had: &[(f32, f32)] = match (c, role) {
        (METRO, _) => &[(90.0, 0.8), (65.0, 9.0), (260.0, 0.8)],
        (KURO, _) => &[(65.0, 9.0), (90.0, 0.8), (260.0, 0.8), (70.0, 0.0)],
        (CROWN, _) => &[(80.0, 0.8), BLADE, LONG],
        (DEEP, _) => &[(140.0, 1.2), (30.0, 0.0), LONG],
        (SALT, _) => &[(80.0, 0.8), BLADE, (140.0, 1.2)],
        (YUKI, Role::Hunter | Role::Explorer) => &[(18.0, 0.6), (16.0, 0.0)],
        (YUKI, _) => &[(70.0, 0.0), (18.0, 0.6), (16.0, 0.0)],
        (GRAU, _) => &[BLADE, (16.0, 0.0), (30.0, 0.0), (45.0, 0.6)],
        (HEARTH, Role::Guard | Role::Captain | Role::Soldier) => &[(16.0, 0.0), (2.0, 0.0), (45.0, 0.6)],
        _ => &[(16.0, 0.0), (18.0, 0.6), BLADE],
    };
    let (arm, each) = had[r.below(had.len())];
    arm + if each > 0.0 { each * r.int(12, 36) as f32 } else { 0.0 }
}

/// The same for shops, from when a sword was a ware like any other: so many sorts of them there used to be there, after everything
/// else. The next shop along is to go on having the same loaves and the same coats.
fn idle_wares(a: u16, r: &mut Rng) {
    let n = match arch::kin(a) { TOOLSHOP | SMITHY => 1, ARMS | BARRACKS | WATCH_HOUSE => 3, _ => 0 };
    (0..n).for_each(|_| { r.next_u64(); });
}
/// How much of a thing a shop has in, by the usual. What goes into weapons has dice of its own; and before some of the others those
/// are thrown that used to be for the swords and knives which stood there, so that there is as much soap as there always was.
fn how_much(a: u16, id: u16, lot: u64, r: &mut Rng) -> f32 {
    if matches!(id, ROUND | HEAVY_ROUND | SHELL | POWDER_SHOT | GUN_OIL) {
        return Rng::new(hash(lot, &[id as i64])).range(0.5, 1.3);
    }
    let n = match (arch::kin(a), id) { (GENERAL, RATION) | (PAWN, LOCKPICK) => 1, (BARRACKS | WATCH_HOUSE | PRISON, BANDAGE) => 3, (ARMS, GUNPOWDER) => 6, _ => 0 };
    (0..n).for_each(|_| { r.next_u64(); });
    r.range(0.5, 1.3)
}
/// Somebody who passed for a wanderer is one of those who live off them: dressed for it, used to it, and with something in
/// their hands. (With dice of their own.)
fn turn_out(p: &mut Person, of: u8, clock: &Clock, cold: f32) {
    p.role = Role::Raider;
    let mut r = Rng::new(hash(p.genome.dev, &[0x4A1D]));
    let years = (p.age(clock) - 17.0).clamp(0.0, 45.0);
    p.skills[Skill::Aim as usize] += 0.25;
    p.skills[Skill::Fight as usize] = (p.skills[Skill::Fight as usize] + 0.22 + years * 0.013).clamp(0.15, 0.98) + 0.2;
    p.coins = p.coins.max(p.role.wage() * r.range(0.6, 2.4));
    clothe(p, of, clock, cold, &mut r);
    p.bag.give(BANDAGE, 2);
    super::arms::equip(p, clock);
}

/// Tools and small things a person of this trade carries.
fn pockets(p: &mut Person, r: &mut Rng) {
    if p.role == Role::Stock {
        return;
    }
    if r.chance(0.6) {
        p.bag.give(goods([props::p::BREAD, props::p::APPLE, props::p::CHEESE][r.below(3)]), r.int(1, 2) as u16);
    }
    let tool = match p.role {
        Role::Smith => HAMMER, Role::Carpenter | Role::Shipwright => SAW, Role::Miner | Role::Mason => PICKAXE, Role::Woodcutter => AXE, Role::Farmer => HOE, Role::Gardener => SHEARS,
        Role::Herder => SHEARS, Role::Tailor | Role::Weaver => NEEDLE, Role::Fisher => ROD, Role::Butcher | Role::Cook => CLEAVER, Role::Medic => SCALPEL, Role::Builder => HAMMER,
        Role::Explorer => COMPASS, Role::Gravedigger => SHOVEL, _ => 0,
    };
    match item::class_of(tool) {
        // (somebody ground that edge, and put their name on it)
        Some(c) => {
            p.lore.once = if tool == CLEAVER { 9.0 } else { 8.0 };
            let _ = p.bag.add(super::arms::tool(p, c));
        }
        None if tool != 0 => p.bag.give(tool, 1),
        None => {}
    }
    if matches!(p.role, Role::Medic | Role::Nurse) {
        for (i, n) in [(BANDAGE, 8), (SUTURES, 3), (ANTISEPTIC, 2), (PAINKILLER, 4), (SPLINT, 2)] {
            p.bag.give(i, n);
        }
    }
    if p.role.armed() {
        p.lore.once = idle_throw(p.culture, p.role, r);
        if p.role.law() {
            p.bag.give(CUFFS, 2);
        }
        p.bag.give(BANDAGE, 2);
    }
    if matches!(p.culture, METRO | KURO) && p.role != Role::Child && r.chance(0.8) {
        p.bag.give(HANDSET, 1);
    }
    if matches!(p.role, Role::Explorer | Role::Trader | Role::Courier | Role::Hunter) {
        p.bag.give(RATION, 4);
    }
}

/// Settle the numbers that follow from age, blood and calling.
pub(super) fn flesh_out(p: &mut Person, clock: &Clock, r: &mut Rng) {
    let ph = p.pheno();
    let age = p.age(clock);
    p.tags = persona(&ph.temper, r);
    if age < 18.0 {
        p.tags.retain(|t| t != "romantic" && t != "vain");
    }
    p.hair = HairStyle::random(p.male, age, r);
    p.fat = (0.10 + 0.5 * ph.fat_set + r.normal(0.0, 0.05)).clamp(0.02, 0.9);
    p.muscle = (0.15 + 0.5 * ph.muscle + r.normal(0.0, 0.05)).clamp(0.05, 0.95);
    for s in Skill::ALL {
        p.skills[s as usize] = (0.06 + (age - 6.0).clamp(0.0, 40.0) * 0.004 + r.normal(0.0, 0.05) + ph.temper.learn * 0.03).clamp(0.0, 0.6);
    }
    p.skills[Skill::Talk as usize] += 0.10 * (ph.temper.extra + 1.0).clamp(0.0, 2.0);
    let x = r.f32();
    p.drawn = if x < 0.88 { if p.male { 2 } else { 1 } } else if x < 0.93 { if p.male { 1 } else { 2 } } else { 3 };
    p.dream = r
        .pick(&[
            "to own a place of their own", "to see the sea", "to be remembered", "to find out what happened to the ones who vanished", "to grow old beside someone", "to master their trade",
            "to pay off an old debt", "to raise a family that never goes hungry", "to walk every road on the map", "to be left in peace", "to be somebody in this town", "to learn why the machines count us",
            "to write one true book", "to forgive someone", "to be rich enough not to care", "to keep everyone safe",
        ])
        .to_string();
}

/// A person with nothing decided but blood, name and birthday.
#[allow(clippy::too_many_arguments)]
pub fn newborn(genome: Genome, culture: u8, family: &str, born: f64, town: u16, r: &mut Rng) -> Person {
    let male = genome.male;
    Person {
        id: 0,
        given: names::given(culture, male, r).to_string(),
        family: family.to_string(),
        male,
        culture,
        born,
        died: None,
        cause: String::new(),
        tags: vec![],
        role: Role::None,
        town,
        home: None,
        post: None,
        mother: 0,
        father: 0,
        partner: 0,
        drawn: 0,
        children: vec![],
        expecting: None,
        coins: 0.0,
        skills: [0.0; 16],
        need: Needs::default(),
        mood: Default::default(),
        body: Default::default(),
        bag: Bag::sized(24),
        hand: None,
        wear: Default::default(),
        closet: vec![],
        garb: Default::default(),
        trunk: vec![],
        elder: false,
        soaked: 0.0,
        suited: None,
        ties: vec![],
        memory: vec![],
        habit: vec![],
        hair: HairStyle::default(),
        makeup: 0.0,
        guise: None,
        ink: vec![],
        fat: 0.3,
        muscle: 0.3,
        genome,
        at: [0.0; 3],
        yaw: 0.0,
        doing: Doing::Sleeping,
        wanted: 0.0,
        dream: String::new(),
        journal: vec![],
        plan: vec![],
        favourite: false,
        follows: 0,
        haunts: vec![],
        crowded: 0.0,
        fate: Default::default(),
        word: None,
        read: 0.0,
        squared: 0.0,
        plight: None,
        words: vec![],
        dressed: 0,
        rota: None,
        lore: Default::default(),
        droid: None,
        house: None,
        perch: None,
        gist: None,
        woken: None,
        fast: None,
        cuckoo: None,
        told: None,
        stand: 0.0,
        outlook: None,
        pheno: None,
    }
}

/// Somewhere to live: a lot, and which rooms of it are theirs.
struct Home {
    lot: u16,
    beds: Vec<(u16, u8)>,
    room: u32,
    /// shared sleeping quarters
    bunk: bool,
}

fn homes(t: &Town) -> Vec<Home> {
    let mut v: Vec<Home> = vec![];
    for (li, l) in t.lots.iter().enumerate().filter(|l| l.1.plot == 0) {
        let a = l.arch();
        let mut by: std::collections::BTreeMap<(bool, u16), Home> = Default::default();
        for (si, s) in l.spots.iter().enumerate() {
            let SpotKind::Bed(n) = s.what else { continue };
            if matches!(s.room, "cell" | "ward" | "guestroom" | "furniture" | "department" | "pens") {
                continue;
            }
            let bunk = matches!(s.room, "dorm" | "barracks" | "servants" | "guardpost" | "camp") || a.cat != Cat::Home && a.cat != Cat::Shop && s.room == "garret";
            let unit = if bunk { 999 } else if s.unit >= 64 { s.unit } else if a.cat == Cat::Home { 0 } else { s.unit + 1 };
            let h = by.entry((bunk, unit)).or_insert(Home { lot: li as u16, beds: vec![], room: 0, bunk });
            h.beds.push((si as u16, n));
            h.room += n as u32;
        }
        v.extend(by.into_values());
    }
    v
}

struct Drafts {
    p: Vec<Person>,
}
impl Drafts {
    /// Kin know each other for good or ill.
    fn kin(&mut self, a: usize, b: usize, ab: Kin, ba: Kin, r: &mut Rng) {
        for (x, y, k) in [(a, b, ab), (b, a, ba)] {
            let like = match k { Kin::Spouse => r.normal(0.62, 0.22), Kin::Parent | Kin::Child => r.normal(0.6, 0.25), _ => r.normal(0.42, 0.3) }.clamp(-0.6, 1.0);
            let love = if k == Kin::Spouse { (like * r.range(0.5, 1.1)).clamp(0.0, 1.0) } else { 0.0 };
            // (by local id, which counts from one, like everything else here)
            let id = y as Id + 1;
            if self.p[x].tie(id).is_some() {
                continue;
            }
            self.p[x].ties.push(Tie { who: id, like, trust: (like + 0.2).clamp(-0.5, 1.0), love, fear: 0.0, known: 0.9, debt: 0.0, last: 0.0, kin: k });
        }
    }
}

/// The same, for a place where people have names of their own if it is a city that nobody has found.
#[allow(clippy::too_many_arguments)]
fn person_of(kept: bool, genome: Genome, culture: u8, family: &str, born: f64, town: u16, r: &mut Rng) -> Person {
    let mut p = newborn(genome, culture, family, born, town, r);
    if kept {
        (p.elder, p.given) = (true, names::elder(p.male, r).to_string());
    }
    p
}
/// What a household is called.
fn house_of(kept: bool, culture: u8, r: &mut Rng) -> &'static str {
    if kept { names::elder_house(r) } else { names::family(culture, r) }
}

/// People the town of `t`. Ids are local; the caller shifts them into place.
fn settle_town(land: &Land, ti: usize, clock: &Clock, seed: u64) -> (Vec<Person>, Lots) {
    let t = &land.towns[ti];
    let s = &land.history.places[ti];
    let mut r = Rng::new(hash(seed, &[ti as i64, 0xF01C]));
    let mut lots: Lots = FxHashMap::default();
    let kept = s.kept();
    if (s.ended.is_some() || t.kind == Kind::Ruin) && !kept {
        return (vec![], lots);
    }
    let mut d = Drafts { p: vec![] };
    let year = clock.year_days() as f64 * DAY;
    let born = |age: f32, r: &mut Rng| clock.t - (age as f64 + r.f32() as f64) * year;
    let mixing = (match s.culture { METRO => 0.30, KURO | SALT => 0.16, DEEP => 0.10, _ => 0.05 } * land.map.set.mixing).min(0.85);
    // (in a street that somebody from elsewhere built, people from there live, and a few who like it better than their own)
    let near = |r: &mut Rng, of: u8| -> u8 {
        // (nobody has ever come in)
        if kept { s.culture } else if of != s.culture && of < 9 { if r.chance(0.10) { s.culture } else { of } } else if r.chance(mixing) { r.below(9) as u8 } else { s.culture }
    };

    if t.kind == Kind::Works {
        return (vec![], lots);
    }
    let mut hs = homes(t);
    // (round the houses that are lived in there are others where the rain comes in)
    hs.retain(|h| !kept || t.lots[h.lot as usize].roofed());
    let target = (s.people as usize).max(1);
    // best homes are settled first so the rich have somewhere to be rich in
    // (and strangers do not leave half their own street empty)
    hs.sort_by_key(|h| (h.bunk, t.lots[h.lot as usize].order.culture == s.culture, hash(seed, &[ti as i64, h.lot as i64, h.beds[0].0 as i64])));
    if t.laid() {
        // (a large town has more houses than people by now, and nobody takes one at the far end of it while there is one by the market: the middle is full, and
        // the further out one goes the more often there is nobody at home)
        let mid = ((t.x0 + t.n / 2) as f32, (t.z0 + t.n / 2) as f32);
        let far = |h: &Home| { let l = &t.lots[h.lot as usize].stand; let own = crate::rng::hash01(seed, &[ti as i64, h.lot as i64, 0xFA2]); ((l.x as f32 - mid.0).hypot(l.z as f32 - mid.1) / t.radius.max(1.0) + 0.10) * (0.45 + 1.1 * own) };
        hs.sort_by(|a, b| a.bunk.cmp(&b.bunk).then(far(a).total_cmp(&far(b))));
        let mut room = 0;
        let taken = hs.iter().take_while(|h| { let more = !h.bunk && room < target * 12 / 10; room += (h.room as usize).min(4); more }).count();
        hs[..taken].sort_by_key(|h| (t.lots[h.lot as usize].order.culture == s.culture, hash(seed, &[ti as i64, h.lot as i64, h.beds[0].0 as i64])));
        // and those who have no hearth of their own, before anybody else: the soldiers in a fort, whoever lives in a tent, monks, servants
        use crate::civ::terms::Calling;
        let share = match s.calling { Calling::Garrison => 0.50, Calling::Camp => 0.92, Calling::Pilgrims | Calling::College => 0.16, _ => 0.07 };
        let mut left = (target as f32 * share) as i32;
        let (mut first, mut rest) = (vec![], vec![]);
        for h in hs { if h.bunk && left > 0 { left -= (h.room as i32).min(18); first.push(h); } else { rest.push(h); } }
        first.extend(rest);
        hs = first;
    }
    let family_homes = hs.iter().filter(|h| !h.bunk).count();
    let elders = (if t.laid() { family_homes.min(target / 3) } else { family_homes } as f32 * 0.24).ceil() as usize;
    // grown children who have not yet found a household
    let mut grown: Vec<Person> = vec![];
    let mut parents: Vec<(usize, usize)> = vec![];

    let push = |d: &mut Drafts, mut p: Person, h: &Home, bed: usize| -> usize {
        let b = h.beds[bed.min(h.beds.len() - 1)].0;
        p.home = Some(Post { town: ti as u16, lot: h.lot, spot: b });
        d.p.push(p);
        d.p.len() - 1
    };
    let bed_for = |h: &Home, n: usize| -> usize {
        // the n-th sleeper takes the bed that the running total reaches
        let mut k = 0;
        for (i, b) in h.beds.iter().enumerate() {
            k += b.1 as usize;
            if n < k {
                return i;
            }
        }
        h.beds.len() - 1
    };

    // a few houses stand empty, waiting for somebody with money
    let empty: Vec<u16> = {
        let mut v: Vec<u16> = t.lots.iter().enumerate().filter(|(_, l)| l.plot == 0 && l.arch().cat == Cat::Home && (1..=10).contains(&l.beds()) && staff_of(l.order.arch).is_empty()).map(|(i, _)| i as u16).collect();
        v.sort_by_key(|i| hash(seed, &[ti as i64, *i as i64, 0xE397]));
        let n = if v.len() < 6 { 0 } else { 1 + v.len() / 14 };
        v.truncate(n);
        v
    };
    let mut fams = 0;
    for (hi, h) in hs.iter().enumerate() {
        if d.p.len() >= target {
            break;
        }
        if empty.contains(&h.lot) {
            continue;
        }
        let cap = h.room as usize;
        let of = t.lots[h.lot as usize].order.culture;
        if h.bunk {
            // soldiers, monks, orphans, hands: people without a hearth of their own
            let a = t.lots[h.lot as usize].order.arch;
            let n = cap.min(target - d.p.len()).min(18);
            for k in 0..n {
                let c = near(&mut r, of);
                let male = r.chance(if a == BARRACKS { 0.6 } else { 0.5 });
                let age = if a == ORPHANAGE { r.range(4.0, 16.5) } else { r.range(19.0, 46.0) };
                let g = founder(c, male, seed, &mut r);
                let fam = house_of(kept, c, &mut r);
                let p = person_of(kept, g, c, fam, born(age, &mut r), ti as u16, &mut r);
                push(&mut d, p, h, bed_for(h, k));
            }
            continue;
        }
        let elder = (if t.laid() { fams } else { hi }) < elders;
        fams += 1;
        let c = near(&mut r, of);
        // the couple, or whoever keeps the house
        let mut heads: Vec<usize> = vec![];
        if elder {
            let age = r.range(54.0, 80.0);
            let fam = house_of(kept, c, &mut r).to_string();
            let f = person_of(kept, founder(c, false, seed, &mut r), c, &fam, born(age, &mut r), ti as u16, &mut r);
            let c2 = if r.chance(0.85) { c } else { near(&mut r, of) };
            let m = person_of(kept, founder(c2, true, seed, &mut r), c2, &fam, born((age + r.normal(1.5, 3.0)).max(50.0), &mut r), ti as u16, &mut r);
            let (gf, gm) = (f.genome.clone(), m.genome.clone());
            let fb = push(&mut d, f, h, 0);
            heads.push(fb);
            let widowed = cap < 2 || r.chance((age - 52.0) / 60.0);
            if widowed {
                d.p[fb].memory.push(Memory { when: clock.t - r.range(1.0, 12.0) as f64 * year, act: Deed::Died, by: 0, to: 0, place: ti as u16, feel: -0.9, sure: 1.0, from: 0, note: format!("{}, my husband", m.given) });
            } else {
                heads.push(push(&mut d, m, h, 0));
            }
            // their children, now grown and gone
            for _ in 0..r.int(1, 4) {
                let ca = (age - r.range(19.0, 33.0)).min(48.0);
                if ca < 19.0 {
                    continue;
                }
                let g = Genome::cross(&HUMAN, &gf, &gm, &mut r);
                let mut k = person_of(kept, g, c, &fam, born(ca, &mut r), ti as u16, &mut r);
                k.mother = heads[0] as Id + 1;
                k.father = heads.get(1).map_or(0, |i| *i as Id + 1);
                grown.push(k);
            }
        } else {
            let couple = cap >= 2 && r.chance(if cap >= 3 { 0.86 } else { 0.62 });
            let mut draw = |male: bool, not: Option<(Id, Id)>, about: Option<f32>, r: &mut Rng| -> Person {
                let i = grown.iter().position(|g| g.male == male && (of == s.culture || g.culture == of) && not.is_none_or(|n| n.0 == 0 || g.mother != n.0) && about.is_none_or(|a| (g.age(clock) - a).abs() < 11.0));
                match i {
                    Some(i) if r.chance(0.85) => grown.swap_remove(i),
                    _ => {
                        let c = near(r, of);
                        let age = match about {
                            Some(a) => (a + r.normal(0.0, 3.5)).clamp(19.0, 60.0),
                            None => r.range(20.0, 50.0),
                        };
                        let g = founder(c, male, seed, r);
                        let fam = house_of(kept, c, r);
                        person_of(kept, g, c, fam, born(age, r), ti as u16, r)
                    }
                }
            };
            let first = r.chance(0.5);
            let a = draw(first, None, None, &mut r);
            let (pa, aa) = ((a.mother, a.father), a.age(clock));
            let ia = push(&mut d, a, h, 0);
            heads.push(ia);
            if couple {
                let other = if r.chance(0.94) { !first } else { first };
                let mut b = draw(other, Some(pa), Some(aa), &mut r);
                if r.chance(0.8) {
                    b.family = d.p[ia].family.clone();
                }
                heads.push(push(&mut d, b, h, 0));
            }
        }
        // children still at home
        let mut n = heads.len();
        let pair = (heads.len() == 2 && d.p[heads[0]].male != d.p[heads[1]].male).then(|| if d.p[heads[0]].male { (heads[1], heads[0]) } else { (heads[0], heads[1]) });
        if let Some((mo, fa)) = pair {
            let ma = d.p[mo].age(clock);
            parents.push((mo, fa));
            let want = if elder { 0 } else { r.int(1, 5) as usize };
            for _ in 0..want {
                // the smallest can share a bed
                if n > cap || d.p.len() >= target {
                    break;
                }
                let ca = r.range(0.4, (ma - 19.0).max(0.5)).min(21.0);
                if ma - ca < 18.5 {
                    continue;
                }
                let g = Genome::cross(&HUMAN, &d.p[mo].genome, &d.p[fa].genome, &mut r);
                let (cc, fam) = (d.p[if r.chance(0.5) { mo } else { fa }].culture, d.p[fa].family.clone());
                let mut k = person_of(kept, g, cc, &fam, born(ca, &mut r), ti as u16, &mut r);
                k.mother = mo as Id + 1;
                k.father = fa as Id + 1;
                push(&mut d, k, h, bed_for(h, n));
                n += 1;
            }
        }
        if heads.len() == 2 {
            let (a, b) = (heads[0], heads[1]);
            d.kin(a, b, Kin::Spouse, Kin::Spouse, &mut r);
            d.p[a].partner = b as Id + 1;
            d.p[b].partner = a as Id + 1;
            let when = clock.t - r.range(1.0, 20.0).min(d.p[a].age(clock).min(d.p[b].age(clock)) - 18.0).max(0.3) as f64 * year;
            for (x, y) in [(a, b), (b, a)] {
                d.p[x].memory.push(Memory { when, act: Deed::Wed, by: x as Id + 1, to: y as Id + 1, place: ti as u16, feel: 0.8, sure: 1.0, from: 0, note: String::new() });
            }
        }
        // lodgers fill what is left of a big house
        while n < cap && d.p.len() < target && r.chance(if elder { 0.35 } else { 0.55 }) {
            let c = near(&mut r, of);
            let male = r.chance(0.5);
            let g = founder(c, male, seed, &mut r);
            let fam = house_of(kept, c, &mut r);
            let age = r.range(19.0, 60.0);
            let p = person_of(kept, g, c, fam, born(age, &mut r), ti as u16, &mut r);
            push(&mut d, p, h, bed_for(h, n));
            n += 1;
        }
    }

    // brothers and sisters, none of them called after another
    let mut sibs: FxHashMap<Id, Vec<usize>> = FxHashMap::default();
    for (i, p) in d.p.iter().enumerate() {
        if p.mother > 0 {
            sibs.entry(p.mother).or_default().push(i);
        }
    }
    let mut groups: Vec<Vec<usize>> = sibs.into_values().collect();
    groups.sort();
    for g in &groups {
        for k in 1..g.len() {
            let taken: Vec<String> = g[..k].iter().map(|i| d.p[*i].given.clone()).collect();
            let p = &mut d.p[g[k]];
            p.given = names::unlike(p.culture, p.male, &p.given, &taken);
        }
    }

    // parent and child
    let n = d.p.len();
    for i in 0..n {
        for q in [d.p[i].mother, d.p[i].father] {
            if q > 0 && (q as usize) <= n {
                let q = q as usize - 1;
                d.kin(i, q, Kin::Parent, Kin::Child, &mut r);
                d.p[q].children.push(i as Id + 1);
                if r.chance(0.5) {
                    let (when, name) = (d.p[i].born, d.p[i].given.clone());
                    d.p[q].memory.push(Memory { when, act: Deed::Born, by: q as Id + 1, to: i as Id + 1, place: ti as u16, feel: 0.85, sure: 1.0, from: 0, note: name });
                }
            }
        }
    }
    for g in groups {
        for a in 0..g.len() {
            for b in a + 1..g.len() {
                d.kin(g[a], g[b], Kin::Sibling, Kin::Sibling, &mut r);
            }
        }
    }
    for p in &mut d.p {
        flesh_out(p, clock, &mut r);
        if kept {
            p.dream = r.pick(&["to finish the sweeping", "to be the one who is at the door when somebody comes", "to be told that it is over", "to go once to the outside of the wall, and come straight back", "to hear what it was that one was not to wake", "to keep the lamp in till morning"]).to_string();
        }
    }

    employ(&mut d.p, t, ti as u16, s.culture, clock, &mut lots, land.map.set.strangers, &mut r);
    // not everybody who sits round a fire out there is only passing through. (They pass for it until all the dice are
    // thrown: the same seed is to go on giving the same people)
    let band = s.purpose == "camp" && crate::rng::hash01(s.seed, &[0x4A1D]) < 0.4;
    let preys = |p: &Person| band && p.role == Role::Wanderer && p.adult(clock);

    // money, clothes and pockets follow the work
    let cold = chill(land, s.x, s.z);
    let square = land.street_by(s.x as i32, s.z as i32).unwrap_or_else(|| [s.x as f32 + 0.5, land.level(s.x as f32, s.z as f32), s.z as f32 + 0.5]);
    for i in 0..d.p.len() {
        let tier = d.p[i].home.map_or(1, |h| t.lots[h.lot as usize].order.tier) as f32;
        let p = &mut d.p[i];
        let ph = p.pheno();
        let years = (p.age(clock) - 17.0).clamp(0.0, 45.0);
        p.coins = if p.adult(clock) { (p.role.wage().max(if years > 40.0 { 11.0 } else { 2.0 }) * r.range(0.6, 2.4) * (1.0 + years * 0.06) * (1.0 + 0.35 * ph.temper.consc) * (0.35 + 0.42 * tier)).max(r.range(0.0, 6.0)) } else { r.range(0.0, 3.0) };
        let k = p.role.skill();
        if p.role != Role::None && p.role != Role::Child {
            p.skills[k as usize] = (p.skills[k as usize] + 0.22 + years * 0.013 + ph.temper.learn * 0.05).clamp(0.15, 0.98);
        }
        if p.role.armed() {
            p.skills[Skill::Aim as usize] += 0.25;
            p.skills[Skill::Fight as usize] += 0.2;
        }
        p.makeup = if p.male || !p.adult(clock) { 0.0 } else { (r.f32() * 0.5 + 0.1 * tier + if p.has_tag("vain") { 0.4 } else { 0.0 }).min(1.0) };
        clothe(p, s.culture, clock, cold, &mut r);
        pockets(p, &mut r);
        // and what they would not care to be without: nobody's dice, and most people have nothing of the kind
        if !preys(p) {
            super::arms::equip(p, clock);
            super::armoury::of_the_trade(p, p.post.map_or(0, |w| arch::kin(t.lots[w.lot as usize].order.arch)), clock);
        }
        // some of the young couples already have news
        if !p.male && p.partner != 0 && (19.0..42.0).contains(&p.age(clock)) && r.chance(0.16) {
            let term = DAY * clock.month as f64 * 9.0;
            p.expecting = Some((clock.t + term * r.f32() as f64, p.partner));
        }
        if let Some(h) = p.home {
            p.at = t.lots[h.lot as usize].spots[h.spot as usize].at;
        } else {
            // the streets are home to somebody, too. (No dice: the same seed is to go on
            // giving the same people)
            let (dx, dz) = ((i * 37 % 49) as i32 - 24, (i * 61 % 49) as i32 - 24);
            p.at = land.street_by(square[0] as i32 + dx, square[2] as i32 + dz).unwrap_or(square);
        }
        if r.chance(match p.culture { SALT | KURO => 0.35, METRO | DEEP => 0.18, _ => 0.05 }) && p.adult(clock) {
            use crate::body::build::{Mark, MarkKind};
            p.ink.push(Mark { part: 3 + r.below(2) as u8, x: r.int(0, 9) as i16, y: r.int(2, 14) as i16, kind: MarkKind::Tattoo, size: r.range(1.5, 3.0), heal: 1.0, seed: r.next_u64() as u32 });
        }
    }
    acquaint(&mut d.p, clock, &mut r);
    recall(&mut d.p, land, ti, clock, &mut r);
    d.p.iter_mut().filter(|p| preys(p)).for_each(|p| turn_out(p, s.culture, clock, cold));

    // what each house and shop has in it
    for (li, l) in t.lots.iter().enumerate().filter(|l| l.1.plot == 0) {
        let a = l.order.arch;
        let f = lots.entry((ti as u16, li as u16)).or_default();
        f.trade = arch::kin(a);
        if f.stock.slots.is_empty() {
            f.stock = Bag::sized(if ARCHES[a as usize].cat == Cat::Home { 18 } else { 36 });
        }
        for (n, k) in wares(a) {
            let Some(id) = item::by_name(n) else { continue };
            f.stock.give(id, ((*k as f32 * how_much(a, id, l.order.seed, &mut r)).round() as u16).max(1));
        }
        idle_wares(a, &mut r);
        super::armoury::lay_out(seed, (ti as u16, li as u16), f, l.order.culture, l.order.tier);
        super::bay::lay_out(seed, (ti as u16, li as u16), f, l.order.culture, l.order.tier, t.wealth);
        if matches!(a, TAILOR | COBBLER | DEPARTMENT) {
            for _ in 0..if a == DEPARTMENT { 4 } else { 2 } {
                let rail = if kept { super::trade::elder_rail(cold, &mut r) } else { super::trade::rail(a, l.order.culture, l.order.tier, cold, &mut r) };
                for g in rail {
                    let _ = f.stock.add(Stack::garment(g));
                }
            }
        }
        if ARCHES[a as usize].cat == Cat::Home && f.owner != 0 {
            for n in ["loaf of bread", "apple", "milk", "candle", "soap", "cut of meat", "wheel of cheese"] {
                if r.chance(0.6) {
                    if let Some(id) = item::by_name(n) {
                        f.stock.give(id, r.int(1, 5) as u16);
                    }
                }
            }
        }
        if f.coins == 0.0 && (f.owner != 0 || !f.staff.is_empty()) {
            f.coins = r.range(20.0, 90.0) * (1.0 + l.order.tier as f32);
        }
    }
    if kept {
        lots.retain(|k, _| t.lots[k.1 as usize].roofed());
    }
    (d.p, lots)
}

/// 0 hot .. 1 freezing, from where the place lies.
pub fn chill(land: &Land, x: i32, z: i32) -> f32 {
    let i = land.map.ix(x >> 5, z >> 5);
    (0.75 - land.map.temp[i]).clamp(0.0, 1.0)
}

/// How many of each hundred workers a healthy town puts to a trade.
fn share(r: Role) -> f32 {
    match r {
        Role::Ruler | Role::Mayor => 60.0,
        Role::Farmer => 15.0,
        Role::Keeper => 9.0,
        Role::Labourer | Role::Miner | Role::Guard => 6.0,
        Role::Herder | Role::Smith | Role::Cook | Role::Waiter | Role::Servant => 4.0,
        Role::Baker | Role::Barkeep | Role::Carpenter | Role::Weaver | Role::Soldier | Role::Clerk | Role::Porter | Role::Fisher | Role::Sailor => 3.0,
        Role::Medic | Role::Nurse | Role::Butcher | Role::Teacher | Role::Tailor | Role::Miller | Role::Engineer | Role::Mason | Role::Woodcutter | Role::Priest | Role::Minstrel => 2.0,
        Role::Captain | Role::Judge => 0.8,
        _ => 1.2,
    }
}

/// Somebody is found for this one before any other, and it does not count as one of its trade: the garages have to have theirs as well.
const FIRST: f32 = 1000.0;
/// One opening: what it is, where, and how much the town needs it filled.
struct Opening {
    role: Role,
    lot: u16,
    spot: u16,
    rank: u8,
    at: [f32; 2],
    /// how much sooner than its trade is due: where the lights are they find somebody
    pull: f32,
}

fn employ(people: &mut [Person], t: &Town, ti: u16, culture: u8, clock: &Clock, lots: &mut Lots, strangers: f32, r: &mut Rng) {
    let mut open: Vec<Opening> = vec![];
    for (li, l) in t.lots.iter().enumerate().filter(|l| l.1.plot == 0 && (t.kind != Kind::Ruin || l.1.roofed())) {
        let a = l.order.arch;
        let mid = [(l.stand.x + l.stand.w / 2) as f32, (l.stand.z + l.stand.d / 2) as f32];
        let night = super::hours::merry(a) && t.ward_at(mid[0] as i32, mid[1] as i32).is_some_and(|w| w.kind == crate::civ::ward::Quarter::Night);
        let mut seen: Vec<Role> = vec![];
        let mut rank = 0u8;
        // whoever makes the goods keeps the shop; a clerk behind the till comes later
        let maker = l.spots.iter().any(|s| matches!(s.what, SpotKind::Bench(b) if !matches!(role_at(b, a), Role::None | Role::Keeper)));
        for (si, s) in l.spots.iter().enumerate() {
            let SpotKind::Bench(b) = s.what else { continue };
            // a private kitchen or a farmhouse workbench is nobody's trade
            if l.arch().cat == Cat::Home && a != PALACE {
                continue;
            }
            let role = role_at(b, a);
            if role == Role::None {
                continue;
            }
            // one pair of hands runs a whole small shop; a second bench of the same kind waits for custom
            let again = seen.iter().filter(|x| **x == role).count().min(60) as u8;
            open.push(Opening { role, lot: li as u16, spot: si as u16, rank: if role == Role::Keeper && maker { 2 } else { rank.min(3) } + again * 2 + (arch::kin(a) == SHRINE) as u8 * 3, at: mid, pull: if night { 0.9 } else { 0.0 } });
            seen.push(role);
            rank = rank.saturating_add((role != Role::Keeper || !maker) as u8);
        }
        for (k, role) in staff_of(a).into_iter().enumerate() {
            let rank = if matches!(role, Role::Ruler | Role::Mayor | Role::Priest | Role::Captain | Role::Judge | Role::Medic) { 0 } else { (if rank == 0 { 0 } else { 2 }) + (k as u8).min(4) };
            open.push(Opening { role, lot: li as u16, spot: u16::MAX, rank, at: mid, pull: if night { 0.7 } else { 0.0 } });
        }
        // (there is one house in town in which those who were made are put right, however large the town is: it has as many hands as there are people who send them there.
        // Otherwise whoever brings an arm waits for a week)
        if t.laid() && arch::kin(a) == ANDROID_FACTORY {
            let of_them = |o: &Opening| o.lot == li as u16 && o.role == Role::Mechanic;
            let want = (people.len() / 110).clamp(3, 20);
            for _ in open.iter().filter(|o| of_them(o)).count()..want {
                open.push(Opening { role: Role::Mechanic, lot: li as u16, spot: u16::MAX, rank: 0, at: mid, pull: FIRST });
            }
            open.iter_mut().filter(|o| of_them(o)).take(want).for_each(|o| o.pull = FIRST);
        }
    }
    let mut free: Vec<usize> = (0..people.len()).filter(|i| (18.0..68.0).contains(&people[*i].age(clock))).collect();
    for p in people.iter_mut() {
        if p.age(clock) < 18.0 {
            p.role = Role::Child;
        }
    }
    // some are already spoken for: those who will go and look at the world
    let scouts = match t.kind { Kind::Capital => 10, Kind::Town => 6, Kind::Village => 3, Kind::Hamlet => 1, _ => 0 };
    let scouts = if (strangers - 1.0).abs() < 0.01 { scouts } else { (scouts as f32 * strangers).round() as i32 };
    let mut keen: Vec<(f32, usize)> = free.iter().map(|i| { let p = people[*i].pheno(); (p.temper.novelty + 0.3 * p.temper.open - 0.02 * (people[*i].age(clock) - 25.0).max(0.0), *i) }).collect();
    keen.sort_by(|a, b| b.0.total_cmp(&a.0));
    let crew = match t.kind { Kind::Capital => 12, Kind::Town => 5, Kind::Village => 2, _ => 0 };
    // (and those who build, more of them where there is more to do: `Society::hands` keeps it at that)
    let crew = if t.laid() && crew > 2 { crew.max((2 + people.len() as i32 / 45).min(36)) } else { crew };
    for (k, (_, i)) in keen.iter().take(((scouts + crew) as usize).min(free.len() / 5)).enumerate() {
        people[*i].role = if (k as i32) < scouts { Role::Explorer } else { Role::Builder };
    }
    free.retain(|i| people[*i].role == Role::None);

    // each step fills the place whose trade is furthest behind its due
    let home: Vec<u8> = t.lots.iter().map(|l| l.order.culture).collect();
    let mut filled: FxHashMap<Role, f32> = FxHashMap::default();
    // (where a town has been laid out there is more to do than there are people; and all the same there are always some who have nothing: they are between two things, or
    // nobody would have them, and it is they who go and see when somebody wants a wall built, or an oven carried into an empty house)
    let idle = if t.laid() { ((free.len() as f32 * 0.07).round() as usize).max((free.len() > 12) as usize) } else { 0 };
    while free.len() > idle && !open.is_empty() {
        let due = |o: &Opening| (filled.get(&o.role).copied().unwrap_or(0.0) + 0.5) / share(o.role) + o.rank as f32 * 0.4 - o.pull;
        let Some(k) = (0..open.len()).min_by(|a, b| due(&open[*a]).total_cmp(&due(&open[*b])).then(a.cmp(b))) else { break };
        let o = open.swap_remove(k);
        if o.pull < FIRST { *filled.entry(o.role).or_insert(0.0) += 1.0; }
        let mut best = (f32::MIN, 0usize);
        for (k, i) in free.iter().enumerate() {
            let p = &people[*i];
            let ph = p.pheno.as_ref().expect("made with the person");
            let t = &ph.temper;
            let bent = match o.role.skill() {
                Skill::Talk | Skill::Trade => t.extra + 0.3 * t.agree,
                Skill::Fight | Skill::Aim => t.aggro + t.self_control + ph.muscle,
                Skill::Science => t.open + t.learn,
                Skill::Medicine => t.empathy + t.consc,
                Skill::Art => t.open + t.passion,
                Skill::Faith => t.self_control + t.bond,
                Skill::Metal | Skill::Build | Skill::Farm => ph.muscle + t.consc,
                Skill::Animals => t.empathy - t.aggro,
                _ => t.consc,
            };
            let h = p.home.expect("everyone was given a bed");
            let same = if h.lot == o.lot { 4.0 } else { 0.0 };
            let old = if o.rank == 0 { (p.age(clock) - 20.0) * 0.03 } else { 0.0 };
            let far = (p.at[0] - o.at[0]).hypot(p.at[2] - o.at[1]) / 120.0;
            // a shop of theirs is kept by one of theirs
            let of = home[o.lot as usize];
            let kin = if of == culture { 0.0 } else if p.culture == of { 2.4 } else { -0.8 };
            let s = bent * 0.5 + same + old - far + kin + r.f32() * 0.4;
            if s > best.0 {
                best = (s, k);
            }
        }
        let i = free.swap_remove(best.1);
        people[i].role = o.role;
        people[i].post = Some(Post { town: ti, lot: o.lot, spot: o.spot });
        let f = lots.entry((ti, o.lot)).or_default();
        let id = i as Id + 1;
        f.staff.push(id);
        if o.spot != u16::MAX {
            f.benches.push((o.spot, id));
        }
        if f.owner == 0 {
            f.owner = id;
        }
    }
    // the rest pick up what there is
    for i in free {
        let age = people[i].age(clock);
        people[i].role = if age > 60.0 || r.chance(0.35) { Role::None } else { *r.pick(&[Role::Labourer, Role::Farmer, Role::Hunter, Role::Trader, Role::Wanderer, Role::Beggar, Role::Courier]) };
    }
    // any bench without a hand of its own is the proprietor's; dwellings belong to who lives there
    for (li, l) in t.lots.iter().enumerate().filter(|l| l.1.plot == 0) {
        let a = l.order.arch;
        let key = (ti, li as u16);
        let resident = people.iter().position(|p| p.home.is_some_and(|h| h.lot == li as u16) && p.age(clock) >= 18.0).map(|i| i as Id + 1);
        let f = lots.entry(key).or_default();
        if f.owner == 0 {
            f.owner = resident.unwrap_or(0);
        }
        if f.owner != 0 {
            for (si, s) in l.spots.iter().enumerate() {
                if matches!(s.what, SpotKind::Bench(_)) && !f.benches.iter().any(|b| b.0 == si as u16) {
                    f.benches.push((si as u16, f.owner));
                }
            }
        }
        let lead = f.owner.checked_sub(1).map_or(Role::None, |i| people[i as usize].role);
        let (o, c) = if sells(a) { lead.shift() } else { (8.0, 17.5) };
        f.open = match arch::kin(a) {
            TAVERN | INN | HOTEL => (11.0, 25.5),
            CLUB | CASINO => (19.0, 28.0),
            THEATRE | MUSIC_HALL => (17.0, 24.0),
            MART => (0.0, 24.0),
            CAFE | BAKERY => (7.0, 18.0),
            RESTAURANT | NOODLES | STREETFOOD => (11.0, 23.0),
            HOSPITAL | CLINIC | WATCH_HOUSE | FIRE_STATION | STATION | GATEHOUSE => (0.0, 24.0),
            LIBRARY | MUSEUM => (9.0, 20.0),
            PARK | GRAVEYARD | WELLHOUSE | MONUMENT | PLAYGROUND | TRAM_STOP | FIELD | ORCHARD | PASTURE | CAMP | SHRINE | TOILETS => (0.0, 24.0),
            _ if sells(a) => (o.max(6.0), c.min(20.0)),
            _ => (o, c),
        };
        let mut n = r.fork(&format!("sign {li}"));
        // (lettered as they letter it who built it)
        let culture = l.order.culture;
        let kind = match arch::kin(a) { TAVERN | CLUB | WINERY | BREWERY => "drink", CAFE | RESTAURANT | NOODLES | TEAHOUSE | STREETFOOD => "food", INN | HOTEL | LODGING => "sleep", _ => "shop" };
        let d = &ARCHES[a as usize];
        f.name = if kind != "shop" {
            names::sign(culture, kind, &mut n)
        } else if d.cat == Cat::Shop || d.cat == Cat::Craft {
            match f.owner.checked_sub(1) {
                Some(i) => {
                    let p = &people[i as usize];
                    format!("{}'s {}", p.family, arch::over_the_door(a, culture))
                }
                None => arch::title(a, culture).to_string(),
            }
        } else {
            arch::title(a, culture).to_string()
        };
    }
}

/// Friends, colleagues, neighbours, rivals, sweethearts.
fn acquaint(people: &mut [Person], clock: &Clock, r: &mut Rng) {
    let n = people.len();
    if n < 2 {
        return;
    }
    let pos: Vec<[f32; 2]> = people.iter().map(|p| [p.at[0], p.at[2]]).collect();
    let ages: Vec<f32> = people.iter().map(|p| p.age(clock)).collect();
    let mut by_work: FxHashMap<u16, Vec<usize>> = FxHashMap::default();
    for (i, p) in people.iter().enumerate() {
        if let Some(w) = p.post {
            by_work.entry(w.lot).or_default().push(i);
        }
    }
    let meet = |people: &mut [Person], a: usize, b: usize, warm: f32, known: f32, kin: Kin, r: &mut Rng| {
        if a == b || people[a].tie(b as Id + 1).is_some() {
            return;
        }
        let (pa, pb) = (people[a].pheno(), people[b].pheno());
        // like finds like, and kindness is liked by everyone
        let alike = 1.0 - ((pa.temper.open - pb.temper.open).abs() + (pa.temper.extra - pb.temper.extra).abs() + (pa.temper.agree - pb.temper.agree).abs()) / 6.0;
        for (x, y, other) in [(a, b, &pb), (b, a, &pa)] {
            let like = (warm + 0.35 * (alike - 0.5) + 0.12 * other.temper.agree - 0.08 * other.temper.aggro.max(0.0) + r.normal(0.0, 0.18)).clamp(-0.9, 0.95);
            let k = if kin == Kin::None { if like > 0.42 { Kin::Friend } else if like < -0.35 { Kin::Rival } else { Kin::None } } else { kin };
            people[x].ties.push(Tie { who: y as Id + 1, like, trust: like * 0.6, love: 0.0, fear: 0.0, known, debt: 0.0, last: clock.t - r.range(0.1, 6.0) as f64 * DAY, kin: k });
        }
    };
    let mut crews: Vec<Vec<usize>> = by_work.into_values().collect();
    crews.sort();
    for c in crews {
        for a in 0..c.len() {
            for b in a + 1..c.len().min(a + 6) {
                meet(people, c[a], c[b], 0.12, 0.6, Kin::Colleague, r);
            }
        }
    }
    for i in 0..n {
        let want = 2 + r.below(4);
        for _ in 0..want {
            let mut best = (f32::MAX, i);
            for _ in 0..7 {
                let j = r.below(n);
                if j == i || (ages[i] < 18.0) != (ages[j] < 18.0) {
                    continue;
                }
                let d = (pos[i][0] - pos[j][0]).hypot(pos[i][1] - pos[j][1]) / 60.0 + (ages[i] - ages[j]).abs() / 14.0;
                if d < best.0 {
                    best = (d, j);
                }
            }
            meet(people, i, best.1, 0.18, 0.5, Kin::None, r);
        }
    }
    // the unattached look about them
    for i in 0..n {
        if ages[i] < 19.0 || people[i].partner != 0 || !r.chance(0.35) {
            continue;
        }
        let j = (0..12).map(|_| r.below(n)).find(|j| *j != i && ages[*j] >= 19.0 && people[*j].partner == 0 && (ages[*j] - ages[i]).abs() < 12.0 && drawn_to(&people[i], &people[*j]) && drawn_to(&people[*j], &people[i]) && !akin(&people[i], &people[*j]));
        if let Some(j) = j {
            if people[i].ties.iter().chain(people[j].ties.iter()).any(|t| t.love > 0.4) {
                continue;
            }
            meet(people, i, j, 0.45, 0.7, Kin::Sweetheart, r);
            let mutual = r.chance(0.6);
            for (x, y, on) in [(i, j, true), (j, i, mutual)] {
                if let Some(t) = people[x].ties.iter_mut().find(|t| t.who == y as Id + 1) {
                    t.love = if on { r.range(0.35, 0.8) } else { r.range(0.0, 0.2) };
                    t.kin = if mutual { Kin::Sweetheart } else { Kin::Friend };
                }
            }
        }
    }
}

/// Whether one could fall for the other at all.
pub fn drawn_to(a: &Person, b: &Person) -> bool {
    // (what there may be between somebody and an android is a good deal, and it is not that)
    !a.made() && !b.made() && a.drawn & if b.male { 1 } else { 2 } != 0
}
pub fn akin(a: &Person, b: &Person) -> bool {
    let share = |x: Id, y: Id| x != 0 && x == y;
    a.mother == b.id && b.id != 0 || a.father == b.id && b.id != 0 || b.mother == a.id && a.id != 0 || b.father == a.id && a.id != 0 || share(a.mother, b.mother) || share(a.father, b.father)
}

/// What older people still talk about.
fn recall(people: &mut [Person], land: &Land, ti: usize, clock: &Clock, r: &mut Rng) {
    let here = land.history.about(ti as u16);
    let year = clock.year_days() as f64 * DAY;
    let now = clock.year();
    let folk = land.history.places[ti].culture;
    // (what the rest of the world has been through has not been heard of everywhere)
    let wide: Vec<_> = land.history.events.iter().filter(|e| e.cultures.contains(&folk) && now - e.year < 60 && !land.history.places[ti].kept()).collect();
    for p in people.iter_mut() {
        let age = p.age(clock) as i64;
        for e in here.iter().filter(|e| now - e.year < age - 6).take(2) {
            p.memory.push(Memory { when: clock.t - (now - e.year) as f64 * year, act: Deed::Wonder, by: 0, to: 0, place: ti as u16, feel: -0.3, sure: 1.0, from: 0, note: e.text.clone() });
        }
        if !wide.is_empty() && r.chance(0.5) && age > 14 {
            let e = r.pick(&wide);
            p.memory.push(Memory { when: clock.t - (now - e.year) as f64 * year, act: Deed::Wonder, by: 0, to: 0, place: e.place.unwrap_or(ti as u16), feel: -0.1, sure: if now - e.year < age - 8 { 0.9 } else { 0.4 }, from: 0, note: e.text.clone() });
        }
    }
}

/// The whole world's people. Index is id; 0 is nobody and 1 is whoever plays. Those who were made come after everybody else, for
/// the same seed is to go on giving the same people.
pub fn populate(land: &Land, clock: &Clock, seed: u64, say: &(dyn Fn(&str, f32) + Sync)) -> (Vec<Person>, Lots) {
    let (mut all, mut lots) = born(land, clock, seed, say);
    super::made::populate(land, &mut all, &mut lots, clock, seed);
    // and after them, whoever there is no more of than fits into a lamp
    super::comedown::people_the_places(land, &mut all, &lots, clock, seed);
    super::bay::open_houses(land, &mut all, &mut lots, clock, seed);
    // and last of all those without whom there would be nobody in two of three tills (`comedown::and_more`)
    super::comedown::and_more(land, &mut all, &lots, clock, seed, &[], &[]);
    (all, lots)
}

/// Everybody who had a mother.
pub fn born(land: &Land, clock: &Clock, seed: u64, say: &(dyn Fn(&str, f32) + Sync)) -> (Vec<Person>, Lots) {
    let n = land.towns.len();
    let next = std::sync::atomic::AtomicUsize::new(0);
    type Out = parking_lot::Mutex<Option<(Vec<Person>, Lots)>>;
    let out: Vec<Out> = (0..n).map(|_| parking_lot::Mutex::new(None)).collect();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 12);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= n {
                    return;
                }
                let v = settle_town(land, i, clock, seed);
                if let Some(p) = v.0.first() {
                    if i % 7 == 0 {
                        say(&format!("{} of {} wakes", p.name(), land.history.places[i].name), 0.94 + 0.05 * i as f32 / n as f32);
                    }
                }
                *out[i].lock() = Some(v);
            });
        }
    });
    let mut r = Rng::new(hash(seed, &[0x71E]));
    let mut all: Vec<Person> = Vec::with_capacity(20_000);
    let blank = |r: &mut Rng| {
        let mut p = newborn(founder(HEARTH, false, seed, r), HEARTH, "", 0.0, 0, r);
        p.died = Some(0.0);
        p
    };
    all.push(blank(&mut r));
    let mut you = blank(&mut r);
    you.id = PLAYER;
    all.push(you);
    let mut lots: Lots = FxHashMap::default();
    for o in out {
        let (mut v, l) = o.into_inner().expect("every town was settled");
        // local ids count from one
        let base = all.len() as Id - 1;
        let shift = |i: &mut Id| if *i != 0 { *i += base };
        for (k, p) in v.iter_mut().enumerate() {
            p.id = k as Id + 1 + base;
            for f in [&mut p.mother, &mut p.father, &mut p.partner] {
                shift(f);
            }
            p.children.iter_mut().for_each(shift);
            p.ties.iter_mut().for_each(|t| t.who += base);
            if let Some(e) = &mut p.expecting {
                shift(&mut e.1);
            }
            for m in &mut p.memory {
                shift(&mut m.by);
                shift(&mut m.to);
            }
        }
        for (k, mut f) in l {
            shift(&mut f.owner);
            f.staff.iter_mut().for_each(shift);
            f.benches.iter_mut().for_each(|b| shift(&mut b.1));
            lots.insert(k, f);
        }
        all.extend(v);
    }
    crown(land, &mut all);
    taken(land, &mut all, clock, seed);
    (all, lots)
}

/// Whoever sits in the seat of power bears the name the chronicles use.
fn crown(land: &Land, all: &mut [Person]) {
    for c in 0..9u8 {
        let Some(cap) = land.history.capital(c) else { continue };
        let name = land.history.ruler(c).to_string();
        let Some(p) = all.iter_mut().find(|p| p.town == cap.id && p.role == Role::Ruler) else { continue };
        let (a, b) = name.split_once(' ').unwrap_or((&name, ""));
        let (given, family) = if matches!(c, KURO | YUKI) { (b, a) } else { (a, b) };
        if !given.is_empty() {
            p.given = given.to_string();
            p.family = family.to_string();
        }
        p.coins += 2600.0;
    }
}

/// Those the machines are holding. All of them grown; all of them missed by someone.
fn taken(land: &Land, all: &mut Vec<Person>, clock: &Clock, seed: u64) {
    use crate::body::build::{Mark, MarkKind};
    let year = clock.year_days() as f64 * DAY;
    for (ti, s) in land.history.places.iter().enumerate() {
        if s.kind != Kind::Works || s.ended.is_some() {
            continue;
        }
        let mut r = Rng::new(hash(seed, &[ti as i64, 0x7A6]));
        let mut near: Vec<(i64, u16)> = land.history.living().filter(|q| q.culture < 9 && q.people > 8).map(|q| ((q.x - s.x) as i64 * (q.x - s.x) as i64 + (q.z - s.z) as i64 * (q.z - s.z) as i64, q.id)).collect();
        near.sort();
        near.truncate(4);
        if near.is_empty() {
            continue;
        }
        for _ in 0..if s.purpose == "heart" { 26 } else { r.int(5, 14) } {
            let from = r.pick(&near).1;
            let c = land.history.places[from as usize].culture;
            let folk: Vec<Id> = all.iter().filter(|p| p.town == from && p.id > 1 && p.adult(clock)).map(|p| p.id).collect();
            let Some(kin) = folk.get(r.below(folk.len().max(1))).copied() else { continue };
            let male = r.chance(0.5);
            let fam = all[kin as usize].family.clone();
            let mut p = newborn(founder(c, male, seed, &mut r), c, &fam, clock.t - r.range(20.0, 55.0) as f64 * year, ti as u16, &mut r);
            let id = all.len() as Id;
            p.id = id;
            flesh_out(&mut p, clock, &mut r);
            p.role = Role::Stock;
            p.doing = Doing::Captive;
            p.need = Needs { food: 0.35, water: 0.5, sleep: 0.4, wash: 0.2, company: 0.3, fun: 0.1, comfort: 0.1, safety: 0.05, purpose: 0.1, ..Default::default() };
            p.mood.fear = 0.7;
            p.mood.sadness = 0.5;
            p.fat = (p.fat - 0.15).max(0.03);
            let mut o = wardrobe::dress(male, true, &[("poor", 1.0), (CULTURE_TAG[c as usize], 0.4)], 0.05, 0.1, 0.3, &mut r);
            o.items.retain(|g| matches!(g.slot(), Slot::InnerTop | Slot::InnerBottom | Slot::OuterBottom));
            if let Some(d) = wardrobe::def("paperstock") {
                o.put(wardrobe::Garment::make(d, 4, &mut r));
            }
            p.wear = o;
            p.ink.push(Mark { part: 5, x: 2, y: 1, kind: MarkKind::Barcode, size: 2.0, heal: 1.0, seed: r.next_u64() as u32 });
            let when = clock.t - r.range(2.0, 60.0) as f64 * DAY;
            let k = if r.chance(0.5) { Kin::Sibling } else { Kin::Friend };
            p.ties.push(Tie { who: kin, like: 0.8, trust: 0.8, love: 0.0, fear: 0.0, known: 0.9, debt: 0.0, last: when, kin: k });
            p.memory.push(Memory { when, act: Deed::Machine, by: 0, to: id, place: from, feel: -1.0, sure: 1.0, from: 0, note: "it knew my weight".into() });
            let q = &mut all[kin as usize];
            q.ties.push(Tie { who: id, like: 0.8, trust: 0.7, love: 0.0, fear: 0.0, known: 0.9, debt: 0.0, last: when, kin: k });
            q.memory.push(Memory { when, act: Deed::Vanished, by: 0, to: id, place: from, feel: -0.95, sure: 0.9, from: 0, note: String::new() });
            all.push(p);
        }
    }
}

/// A person's story in a paragraph, from what the world knows of them.
pub fn story(p: &Person, land: &Land, people: &[Person], clock: &Clock) -> String {
    if p.made() {
        return super::made::story(p, land, people, clock);
    }
    let he = if p.male { "He" } else { "She" };
    let place = &land.history.places[p.says_from(people) as usize];
    let mut s = format!("{}, {}, {} in {}.", p.name(), p.age(clock).floor(), p.role.title(), place.name);
    if !p.tags.is_empty() {
        s += &format!(" {he} is {}.", traits(&p.tags));
    }
    let who = |i: Id| people.get(i as usize).filter(|q| q.id > 1).map(|q| q.given.clone());
    if let Some(n) = who(p.partner) {
        s += &format!(" Married to {n}.");
    }
    let (young, grown): (Vec<Id>, Vec<Id>) = p.children.iter().copied().partition(|k| people.get(*k as usize).is_some_and(|q| q.age(clock) < 18.0));
    for (v, word) in [(young, "Raising"), (grown, "Raised")] {
        let v: Vec<String> = v.into_iter().filter_map(who).collect();
        if !v.is_empty() {
            s += &format!(" {word} {}.", list(&v));
        }
    }
    if !p.dream.is_empty() {
        s += &format!(" {he} hopes {}.", p.dream);
    }
    s
}
/// Persona tags as a phrase: "patient, proud and a night owl".
pub fn traits(tags: &[String]) -> String {
    let noun = |t: &String| matches!(t.as_str(), "night owl" | "early bird" | "daydreamer" | "homebody" | "gossip" | "joker" | "gardener" | "maker" | "poet" | "storyteller" | "dreamer");
    let (things, mut words): (Vec<String>, Vec<String>) = tags.iter().cloned().partition(noun);
    words.extend(things.iter().map(|t| format!("{} {t}", if t.starts_with('e') { "an" } else { "a" })));
    list(&words)
}
pub fn list(v: &[String]) -> String {
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::Pheno;
    use crate::civ::history::History;
    use crate::world::map::Map;
    use std::sync::Arc;

    /// Each people has a build and a face of its own. And whatever was looked for later has not changed what they had before: the same dice, the same height, the same hair.
    #[test]
    fn a_people_is_known_by_its_build() {
        let of = |c: u8| -> Vec<Pheno> { (0..240).map(|i| Pheno::of(&founder(c, i % 2 == 0, 5, &mut Rng::new(hash(c as u64, &[i]))))).collect() };
        let mean = |c: u8, f: &dyn Fn(&Pheno) -> f32| { let v = of(c); v.iter().map(f).sum::<f32>() / v.len() as f32 };
        let (neck, chin, thigh) = (|p: &Pheno| p.more.neck, |p: &Pheno| p.more.chin, |p: &Pheno| p.more.thigh);
        assert!(mean(OSSU, &neck) > mean(DEEP, &neck) + 0.6, "{} and {}", mean(OSSU, &neck), mean(DEEP, &neck));
        assert!(mean(GRAU, &chin) > mean(YUKI, &chin) + 0.5, "{} and {}", mean(GRAU, &chin), mean(YUKI, &chin));
        assert!(mean(HEARTH, &thigh) > mean(KURO, &thigh) + 0.4, "{} and {}", mean(HEARTH, &thigh), mean(KURO, &thigh));
        for c in 0..9u8 {
            for i in 0..20 {
                let with = stock(c, 5);
                let without = Population { bias: with.bias.iter().filter(|b| !["IGF1R", "GRB14", "PPARG", "HOXA4", "DCHS2", "SUPT3H", "MSX1", "GSC"].contains(&b.0)).copied().collect(), ..with.clone() };
                let one = |p: &Population| Pheno::of(&Genome::founder(&HUMAN, p, i % 2 == 0, &mut Rng::new(400 + i)));
                let (a, b) = (one(&with), one(&without));
                assert!((a.height, a.curl, a.skin, a.temper.neuro) == (b.height, b.curl, b.skin, b.temper.neuro), "{c}");
            }
        }
    }

    #[test]
    fn a_world_full_of_people() {
        let m = Arc::new(Map::to_try(5));
        let h = History::write(&m);
        let land = Land::settle(m, h, &|_, _| {});
        let clock = Clock::new(crate::civ::history::NOW, 4);
        let missing: Vec<&str> = (0..arch::COUNT as u16).flat_map(wares).map(|w| w.0).filter(|n| item::by_name(n).is_none()).collect();
        assert!(missing.is_empty(), "no such things: {missing:?}");
        let t = std::time::Instant::now();
        let (v, lots) = populate(&land, &clock, 5, &|_, _| {});
        eprintln!("{} people in {} ms", v.len(), t.elapsed().as_millis());
        let mut by: std::collections::BTreeMap<String, [usize; 5]> = Default::default();
        for (i, t) in land.towns.iter().enumerate().filter(|t| land.history.places[t.0].ended.is_none()) {
            let e = by.entry(format!("{:?}", t.kind)).or_default();
            let hs = homes(t);
            e[0] += 1;
            e[1] += land.history.places[i].people as usize;
            e[2] += hs.iter().filter(|h| !h.bunk).map(|h| h.room as usize).sum::<usize>();
            e[3] += hs.iter().filter(|h| h.bunk).map(|h| h.room as usize).sum::<usize>();
            e[4] += v.iter().filter(|p| p.town == i as u16).count();
        }
        eprintln!("kind: towns, wanted, family beds, bunks, people | {by:?}");
        assert!(v.len() > 8500);
        let mut kids = 0;
        let mut jobs = std::collections::BTreeMap::new();
        for p in v.iter().skip(2) {
            assert_eq!(v[p.id as usize].id, p.id);
            let minor = !p.adult(&clock);
            kids += minor as usize;
            *jobs.entry(p.role.title()).or_insert(0) += 1;
            if p.role != Role::Stock {
                assert!(p.home.is_some());
                assert!(p.bare() < 0.5, "{} {:?}", p.name(), p.wear.items.iter().map(|g| g.def().id).collect::<Vec<_>>());
            } else {
                assert!(!minor, "nobody under age is ever held");
            }
            if minor {
                assert!(p.partner == 0 && p.ties.iter().all(|t| t.love == 0.0) && p.wear.items.iter().all(|g| g.def().for_minors()));
            }
            for (k, t) in p.ties.iter().enumerate() {
                let q = &v[t.who as usize];
                assert!(q.id > 1 && q.id != p.id);
                assert!(p.ties[..k].iter().all(|o| o.who != t.who), "{} knows {} twice", p.name(), q.name());
                if t.kin == Kin::Sibling && p.mother != 0 && p.mother == q.mother && p.male == q.male && p.culture == q.culture {
                    assert_ne!(p.given, q.given, "two of the {}s", p.family);
                }
                if t.kin == Kin::Parent {
                    assert!(p.mother == q.id || p.father == q.id);
                }
                if t.love > 0.0 {
                    assert!(q.adult(&clock) && p.adult(&clock));
                }
            }
            if p.partner != 0 {
                assert_eq!(v[p.partner as usize].partner, p.id);
            }
            if p.mother != 0 {
                let mo = &v[p.mother as usize];
                assert!(!mo.male && mo.age(&clock) - p.age(&clock) > 15.0, "{} {}", mo.age(&clock), p.age(&clock));
                assert!(p.genome.similarity(&mo.genome) > 0.45);
            }
        }
        eprintln!("{:.0}% children; {jobs:?}", kids as f32 * 100.0 / v.len() as f32);
        // one owner to a bench, and no bench with two
        let mut benches = 0;
        for f in lots.values() {
            let mut s: Vec<u16> = f.benches.iter().map(|b| b.0).collect();
            let n = s.len();
            s.sort();
            s.dedup();
            assert_eq!(n, s.len());
            benches += n;
        }
        eprintln!("{benches} benches owned, {} lots", lots.len());
        // the same town twice is the same town, down to what is in its pockets and hangs on its walls
        let cap = land.history.capital(3).expect("a capital").id;
        let (a, b) = (settle_town(&land, cap as usize, &clock, 5), settle_town(&land, cap as usize, &clock, 5));
        assert!(a.0.len() > 100 && a.0.iter().zip(&b.0).all(|(p, q)| p.bag == q.bag && p.lore == q.lore));
        assert!(a.1.iter().all(|(l, f)| f.stock == b.1[l].stock && f.stock == lots[l].stock));
        assert!(a.0.iter().zip(v.iter().filter(|p| p.town == cap)).all(|(p, q)| p.bag == q.bag));
        for c in 0..9u8 {
            let cap = land.history.capital(c).expect("each people has a seat");
            let ruler = v.iter().find(|p| p.town == cap.id && p.role == Role::Ruler);
            assert!(ruler.is_some(), "nobody rules {}", cap.name);
            let p = v.iter().filter(|p| p.town == cap.id).nth(12).expect("a capital has people");
            eprintln!("{} | {}", story(p, &land, &v, &clock), p.wear.items.iter().map(|g| g.label()).collect::<Vec<_>>().join(", "));
        }
    }

    /// In the quarter that people from elsewhere built live people from there: their names, their faces, their shops.
    #[test]
    fn strangers_live_among_their_own() {
        use crate::civ::ward::Quarter;
        let s = super::super::society::tests::world(5);
        let (mut quarters, mut souls, mut own, mut shops, mut kept, mut wrong) = (0, 0, 0, 0, 0, 0);
        for t in s.land.towns.iter().filter(|t| t.culture < 9 && t.wards.iter().any(|w| w.kind == Quarter::Foreign)) {
            for w in t.wards.iter().filter(|w| w.kind == Quarter::Foreign) {
                quarters += 1;
                assert!(w.culture != t.culture && w.culture < 9);
                let there = |l: u16| { let q = &t.lots[l as usize]; q.order.culture == w.culture && t.ward_at(q.stand.x + q.stand.w / 2, q.stand.z + q.stand.d / 2).is_some_and(|x| x.name == w.name) };
                let mut names = vec![];
                for p in s.towns[t.place as usize].folk.iter().map(|i| s.p(*i)).filter(|p| !p.made() && p.home.is_some_and(|h| there(h.lot))) {
                    souls += 1;
                    own += (p.culture == w.culture) as i32;
                    if p.culture == w.culture && names.len() < 4 { names.push(p.name()); }
                }
                for l in (0..t.lots.len() as u16).filter(|l| there(*l)) {
                    let Some(f) = s.lots.get(&(t.place, l)).filter(|f| !f.staff.is_empty()) else { continue };
                    shops += 1;
                    kept += f.staff.iter().any(|i| s.p(*i).culture == w.culture) as i32;
                }
                if t.kind == Kind::Capital {
                    eprintln!("{} in {}: {}", w.name, s.land.history.places[t.place as usize].name, names.join(", "));
                }
            }
            wrong += t.lots.iter().filter(|l| l.order.culture != t.culture && t.ward_at(l.stand.x + l.stand.w / 2, l.stand.z + l.stand.d / 2).is_some_and(|w| w.culture == t.culture)).count();
        }
        eprintln!("{quarters} quarters: {own} of {souls} who live there are of the people that built them, {kept} of {shops} shops kept by one of them; {wrong} houses strayed over the border");
        assert!(quarters >= 9 && souls > 45 && own * 100 > souls * 75, "{own} of {souls}");
        assert!(shops > 15 && kept * 10 > shops * 6, "{kept} of {shops}");
    }
}
