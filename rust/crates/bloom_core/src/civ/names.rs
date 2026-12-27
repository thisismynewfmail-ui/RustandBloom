//! What people and places are called.

use crate::rng::Rng;

type Parts = &'static [&'static str];

const PLACES: [(Parts, Parts); 9] = [
    (&["Oak", "Barley", "Mill", "Ash", "Honey", "Thistle", "Wren", "Fallow", "Bramble", "Rye", "Hazel", "Otter", "Goose", "Apple", "Long", "Clover", "Sheaf", "Badger", "Plum", "Larks"], &["ham", "stead", "field", "brook", "croft", "ford", "wick", "ley", "hollow", "mere", "acre", "barrow"]),
    (&["Val", "Mont", "Beau", "Clair", "Rose", "Argen", "Belle", "Haute", "Fleur", "Noble", "Laurier", "Miral", "Auber", "Vert", "Solenne"], &["mont", "court", "ville", "rive", "aire", "lac", "bourg", "cour", "champ", "voix", "seigne", "tour"]),
    (&["Union", "Harbor", "Highline", "Exchange", "Foundry", "Lakeside", "Ridge", "Transit", "Parallel", "Civic", "Eastway", "Beacon", "Signal", "Terminal", "Cedar"], &[" Heights", " Junction", " Point", " Park", " Quay", " Cross", " Square", " Yards", " Commons", " Terrace"]),
    (&["Kuro", "Shin", "Ama", "Taka", "Hoshi", "Iro", "Ryu", "Kage", "Den", "Aka", "Tetsu", "Mura", "Oboro", "Rai"], &["gane", "kawa", "saka", "machi", "zawa", "bashi", "to", "mon", "hama", "dori", "sei"]),
    (&["Grau", "Schwarz", "Falken", "Raben", "Eisen", "Winter", "Dorn", "Adler", "Nacht", "Wolfs", "Hohen", "Dunkel", "Frost", "Geier"], &["burg", "fels", "wald", "holt", "stein", "tor", "bach", "heim", "mark", "wacht", "grat"]),
    (&["Yuki", "Haru", "Mino", "Kiyo", "Sugi", "Tsuru", "Asa", "Shira", "Momo", "Kaze", "Fuyu", "Hina", "Suzu", "Kasumi"], &["mori", "no", "hara", "tani", "shima", "mizu", "dera", "yama", "zuka", "numa", "ura"]),
    (&["Copper", "Iron", "Deep", "Cinder", "Lode", "Gear", "Coal", "Hammer", "Slag", "Lantern", "Rivet", "Bellows", "Gantry"], &["hold", "delve", "pit", "gate", "fall", "works", "level", "mouth", "seam", "drop", "vault"]),
    (&["Gull", "Brine", "Wrack", "Tar", "Kelp", "Drift", "Storm", "Barnacle", "Rope", "Eel", "Cormorant", "Salt", "Heron"], &["haven", "wick", "ness", "reach", "point", "sound", "hythe", "strand", "mouth", "spit", "shoal"]),
    (&["Os", "Kha", "Ur", "Sen", "Ne", "Am", "Dje", "Tah", "Ib", "Sha", "Mer", "Zu", "Het"], &["suun", "ret", "mar", "khet", "nath", "beth", "aru", "dara", "met", "zir", "ophis", "rabat"]),
];

/// given (women), given (men), family
const PEOPLE: [(Parts, Parts, Parts); 9] = [
    (
        &["Tess", "Maren", "Hollie", "Bryn", "Odette", "Wren", "Posy", "Elsie", "Marigold", "Nell", "Hazel", "Fern", "Ada", "Junie", "Clover", "Rosalind", "Pippa", "Dell"],
        &["Tam", "Hob", "Corwin", "Bram", "Alder", "Jory", "Ned", "Oswin", "Perrin", "Rowan", "Silas", "Wat", "Emmet", "Garrick", "Lyle", "Barnaby"],
        &["Oakes", "Thatcher", "Greenhalgh", "Mallow", "Fenner", "Barley", "Whitlock", "Cobb", "Ashdown", "Pell", "Hawthorn", "Rook", "Tiller", "Quince", "Marsh"],
    ),
    (
        &["Élodie", "Margaux", "Céleste", "Vivienne", "Solange", "Aurore", "Colette", "Noémie", "Ysabeau", "Delphine", "Odile", "Mireille", "Clémence", "Sabine", "Fleur"],
        &["Lucien", "Armand", "Bastien", "Étienne", "Rémy", "Gaspard", "Thibault", "Olivier", "Auguste", "Marcel", "Florian", "Hugo", "Laurent", "Émile"],
        &["Delacourt", "Marchand", "Rosier", "Beaumarais", "Lefèvre", "Montclair", "Duval", "Chastain", "Verrier", "Girault", "Sauvage", "Belrose", "Fontanel", "Aubert"],
    ),
    (
        &["Dana", "Maya", "Renee", "Alexis", "Priya", "Jordan", "Nina", "Camille", "Tasha", "Erin", "Lena", "Sofia", "Imani", "Paige", "Robin"],
        &["Marcus", "Eli", "Theo", "Andre", "Kyle", "Omar", "Victor", "Sam", "Leon", "Grant", "Felix", "Reza", "Dominic", "Cole", "Wes"],
        &["Hale", "Okafor", "Brandt", "Reyes", "Kowalski", "Mercer", "Sato", "Whitman", "Diaz", "Lang", "Petrov", "Marsh", "Carver", "Ellison", "Nakamura", "Osei"],
    ),
    (
        &["Rin", "Akane", "Yua", "Mika", "Sora", "Kaori", "Nana", "Hikaru", "Reiko", "Aoi", "Tsubaki", "Miu", "Shiori", "Ran", "Ichika"],
        &["Kaito", "Ren", "Daichi", "Jin", "Shou", "Takumi", "Riku", "Hayate", "Kenji", "Makoto", "Yuto", "Tetsuo", "Itsuki", "Goro"],
        &["Kurosawa", "Ishiguro", "Tachibana", "Amano", "Fujiwara", "Hoshino", "Kanzaki", "Saionji", "Mishima", "Okabe", "Shiraishi", "Tendo", "Uehara", "Yagami"],
    ),
    (
        &["Greta", "Liesel", "Annika", "Hedwig", "Brunhild", "Klara", "Ottilie", "Sigrun", "Mathilde", "Ilse", "Frieda", "Gisela", "Wilhelmine", "Adelheid"],
        &["Konrad", "Dietrich", "Albrecht", "Lothar", "Gunther", "Matthias", "Reinhard", "Ulrich", "Emmerich", "Wolfram", "Kaspar", "Bertram", "Falk", "Veit"],
        &["von Dornfels", "Steinhauer", "Falkenrath", "Eisenbart", "Krähe", "Wolff", "Grimmer", "Schattenbach", "Zimmermann", "Voss", "Nachtigall", "Hartmann", "Rabe", "Kessler"],
    ),
    (
        &["Yuki", "Haruka", "Sakura", "Kiyomi", "Hana", "Fumiko", "Mio", "Ayame", "Chiyo", "Kasumi", "Natsuki", "Oto", "Shizuku", "Tomoe", "Umeko"],
        &["Hiroshi", "Akihiko", "Souta", "Genji", "Isamu", "Kazuki", "Masaru", "Noboru", "Sadao", "Toshiro", "Yasuo", "Haruto", "Jiro", "Kanata"],
        &["Minamoto", "Shirakawa", "Morino", "Tsukishima", "Hayashi", "Kitagawa", "Asakura", "Nishimura", "Fuyuki", "Kamino", "Sugimoto", "Takeda", "Yamabuki", "Onodera"],
    ),
    (
        &["Brenna", "Cass", "Dagny", "Hilde", "Marta", "Ros", "Tilda", "Una", "Vigdis", "Ember", "Gerta", "Ingot", "Ruby", "Slate"],
        &["Bram", "Dorn", "Gorm", "Hask", "Joss", "Kell", "Magnus", "Orrin", "Rusk", "Stig", "Torben", "Ulf", "Viggo", "Garnet"],
        &["Cinderlock", "Hammerfell", "Pitsworth", "Lodestone", "Coalbeck", "Ironside", "Drummond", "Boltwright", "Smelter", "Kettleblack", "Rivett", "Gantry", "Undercroft", "Tinhand"],
    ),
    (
        &["Isla", "Marina", "Pearl", "Corrie", "Sable", "Nerys", "Morwenna", "Teague", "Coral", "Linnet", "Demelza", "Rhosyn", "Skye", "Tansy"],
        &["Finn", "Callum", "Dougal", "Jago", "Kerr", "Lorcan", "Murdo", "Ronan", "Tavish", "Cade", "Denzil", "Ewan", "Pike", "Shaw"],
        &["Tregarth", "Saltmarsh", "Penhale", "Wrackham", "Gannet", "MacRae", "Netherwick", "Shoal", "Driftwood", "Kelso", "Harrow", "Mudge", "Skerry", "Barnes"],
    ),
    (
        &["Nefra", "Tiye", "Amunet", "Sahar", "Iset", "Meret", "Zahra", "Ankhet", "Layal", "Neith", "Safiya", "Hathra", "Senbi", "Yasmin"],
        &["Khaemwas", "Rashid", "Ammar", "Djeser", "Imhot", "Kasim", "Menna", "Nadir", "Osor", "Rahotep", "Sabir", "Tarek", "Userkaf", "Zahir"],
        &["al-Ossuun", "of the Reeds", "Ankhari", "Benu", "Djedet", "ibn Khet", "Maranes", "Nahkt", "Qadesh", "Sethar", "Tahir", "of the Ninth Step", "Wadjet", "Zemar"],
    ),
];

/// With a capital letter.
pub fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

pub fn place(culture: u8, r: &mut Rng) -> String {
    let (a, b) = PLACES[(culture as usize).min(8)];
    let mut n = format!("{}{}", r.pick(a), r.pick(b));
    if r.chance(0.12) {
        let w: Parts = match culture { 0 | 7 => &["Upper ", "Nether ", "Little ", "Old "], 1 => &["Sainte-", "Haut-", "Vieux-"], 2 => &["New ", "West ", "South "], 3 => &["Neo-", "Under-"], 4 => &["Alt-", "Ober"], 5 => &["Kami-", "Oku-"], 6 => &["Lower ", "Far "], _ => &["Tel ", "Per-"] };
        let w = *r.pick(w);
        // (Oberrabenfels, but Alt-Rabenfels)
        n = if w.ends_with(char::is_alphabetic) { format!("{w}{}", n.to_lowercase()) } else { format!("{w}{n}") };
    }
    n
}

/// What a street is called: the great ones, and the rest.
pub fn street(culture: u8, great: bool, r: &mut Rng) -> String {
    let own = if r.chance(0.5) { family(culture, r).trim_start_matches("von ").trim_start_matches("al-").trim_start_matches("ibn ").trim_start_matches("of the ").to_string() } else { fore(culture, r).to_string() };
    let of: Parts = match (culture, great) {
        (0, true) => &["High Street", "{} Road", "Market Way", "the Drove"],
        (0, false) => &["{} Lane", "{} Row", "Back {}", "{} Path"],
        (1, true) => &["Boulevard {}", "Avenue des {}s", "Cours {}", "Avenue de la Voix"],
        (1, false) => &["Rue {}", "Passage {}", "Rue des Trois {}s", "Impasse {}"],
        (2, true) => &["{} Avenue", "Broadway", "{} Boulevard", "First Avenue", "Central Avenue"],
        (2, false) => &["{} Street", "Fourth Street", "{} Drive", "Eleventh Street", "{} Place"],
        (3, true) => &["{}-odori", "Route {}", "Expressway Side"],
        (3, false) => &["{}-dori", "{} Alley", "Block {}"],
        (4, true) => &["{}strasse", "Königsweg", "Torstrasse"],
        (4, false) => &["{}gasse", "Am {}", "Hinter {}"],
        (5, true) => &["{}-kaido", "Castle Road", "Suzaku Way"],
        (5, false) => &["{}-koji", "{} Lane", "Path of {}"],
        (6, true) => &["{} Haulway", "Main Drift", "Foundry Road"],
        (6, false) => &["{} Drift", "{} Row", "Cross-cut {}"],
        (7, true) => &["Front Street", "{} Road", "the Causeway"],
        (7, false) => &["{} Steps", "{} Lane", "Net {}"],
        (_, true) => &["the Processional", "Way of {}", "Street of the Sun"],
        _ => &["Street of {}", "Lane of {}", "{} Stair"],
    };
    r.pick(of).replace("{}", &own)
}

/// The first half of a place's name, which will do for part of one.
pub fn fore(culture: u8, r: &mut Rng) -> &'static str {
    r.pick(PLACES[(culture as usize).min(8)].0)
}

pub fn given(culture: u8, male: bool, r: &mut Rng) -> &'static str {
    let p = PEOPLE[(culture as usize).min(8)];
    r.pick(if male { p.1 } else { p.0 })
}
/// Is that a man's name among these people? For somebody of whom only the name is left.
pub fn a_man(culture: u8, full: &str) -> bool {
    let p = PEOPLE[(culture as usize).min(8)];
    full.split(' ').any(|w| p.1.contains(&w)) && !full.split(' ').any(|w| p.0.contains(&w))
}
/// This name, or if a brother or sister has it already, the next one on the list that nobody has.
pub fn unlike(culture: u8, male: bool, name: &str, taken: &[String]) -> String {
    let free = |n: &str| !taken.iter().any(|t| t == n);
    let p = PEOPLE[(culture as usize).min(8)];
    // (whoever was here before has a list of their own)
    let e = if male { ELDER.1 } else { ELDER.0 };
    let v = if e.contains(&name) { e } else if male { p.1 } else { p.0 };
    let at = v.iter().position(|n| *n == name).unwrap_or(0);
    if free(name) { name.into() } else { v.iter().cycle().skip(at).take(v.len()).find(|n| free(n)).map_or_else(|| name.into(), |n| n.to_string()) }
}
pub fn family(culture: u8, r: &mut Rng) -> &'static str {
    r.pick(PEOPLE[(culture as usize).min(8)].2)
}

/// What people are called in the cities that nobody has found, and what their house has always looked after.
const ELDER: (Parts, Parts, Parts) = (
    &["Ysmara", "Thessa", "Oonith", "Aunelle", "Ulaia", "Qarune", "Ilmith", "Nahlia", "Vorenna", "Ebbath", "Zhaen", "Hyrille", "Mhoren", "Xethia"],
    &["Uthren", "Ilmar", "Qaroth", "Vorun", "Zhael", "Hyrim", "Oomen", "Nahlos", "Ebbar", "Mhorin", "Aunis", "Thessur", "Xethan", "Ysander"],
    &["Ninthstair", "Lowlamp", "Doorward", "Sweptcourt", "Bellcount", "Longwick", "Stillwell", "Underroot", "Ashkeep", "Hushgate", "Paleshutter", "Evenwater", "Lastcandle", "Firstkey"],
);
pub fn elder(male: bool, r: &mut Rng) -> &'static str {
    r.pick(if male { ELDER.1 } else { ELDER.0 })
}
pub fn elder_house(r: &mut Rng) -> &'static str {
    r.pick(ELDER.2)
}

/// Order of names follows the culture's custom.
pub fn full(culture: u8, given: &str, family: &str) -> String {
    if family.is_empty() {
        return given.to_string();
    }
    // (a number off a plate is not a family, and goes behind the name everywhere)
    let plate = family.ends_with(|c: char| c.is_ascii_digit());
    if matches!(culture, 3 | 5) && !plate { format!("{family} {given}") } else { format!("{given} {family}") }
}

/// Names for the houses people drink, eat and sleep in.
pub fn sign(culture: u8, kind: &str, r: &mut Rng) -> String {
    let adj: Parts = match culture {
        0 => &["Merry", "Golden", "Sleeping", "Old", "Honest", "Tipsy"],
        1 => &["Blue", "Gilded", "Last", "Velvet", "Royal", "Little"],
        2 => &["Corner", "Metro", "Daily", "Third", "Uptown", "Night"],
        3 => &["Neon", "Zero", "Midnight", "Chrome", "Electric", "Lucky"],
        4 => &["Black", "Hanged", "Iron", "Weeping", "Seven", "Hollow"],
        5 => &["Quiet", "Snow", "Falling", "Crane's", "Plum", "First"],
        6 => &["Rusty", "Broken", "Deep", "Steam", "Copper", "Ninth"],
        7 => &["Drowned", "Salty", "Laughing", "Crooked", "Tarry", "Blind"],
        _ => &["Silent", "Brass", "Forty", "Scarlet", "Sun's", "Reed"],
    };
    let noun: Parts = match kind {
        "drink" => &["Badger", "Lantern", "Fox", "Barrel", "Crown", "Anchor", "Raven", "Moon", "Stag", "Whistle"],
        "food" => &["Spoon", "Kettle", "Table", "Pear", "Bowl", "Hearth", "Oven", "Fig", "Garden", "Plate"],
        "sleep" => &["Pillow", "Swallow", "Traveller", "Bell", "Star", "Rest", "Gate", "Feather", "Harbour", "Key"],
        _ => &["Needle", "Wheel", "Rose", "Hand", "Hammer", "Thread", "Page", "Mirror", "Clock", "Basket"],
    };
    let the = if culture == 3 || r.chance(0.25) { "" } else { "The " };
    format!("{the}{} {}", r.pick(adj), r.pick(noun))
}
