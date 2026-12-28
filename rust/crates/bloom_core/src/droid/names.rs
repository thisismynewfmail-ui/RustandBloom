//! What androids are called: by the works, by whoever bought them, and by themselves.

use super::book::{Model, Voice};
use super::Class;
use crate::rng::Rng;

/// Names that were in fashion when the first nandroids were, and that nobody has given a daughter since.
const PARLOUR: [&str; 72] = [
    "Clementine", "Marigold", "Rosemary", "Beatrix", "Tabitha", "Winifred", "Odette", "Philippa", "Cordelia", "Dorothea", "Henrietta", "Josephine", "Lavinia", "Millicent", "Ottilie", "Prudence", "Susannah", "Theodora", "Verity", "Wilhelmina", "Agatha", "Adelaide", "Arabella",
    "Bernadette", "Blanche", "Cecily", "Constance", "Cressida", "Daphne", "Delphine", "Drusilla", "Edith", "Eglantine", "Elspeth", "Emmeline", "Ernestine", "Estelle", "Eudora", "Euphemia", "Evangeline", "Florence", "Genevieve", "Georgiana", "Gwendolen", "Harriet", "Hester",
    "Hortensia", "Imogen", "Isadora", "Ivy", "Lettice", "Loveday", "Lucasta", "Mabel", "Maud", "Mehitabel", "Mildred", "Minerva", "Myrtle", "Nell", "Octavia", "Pearl", "Perpetua", "Petronella", "Primrose", "Rosalind", "Sybil", "Temperance", "Thomasina", "Ursula", "Viola", "Zelda",
];
/// What somebody calls a thing that has been useful to them for a long time.
const FOND: [&str; 48] = [
    "Bess", "Biscuit", "Bolts", "Buttons", "Captain", "Clank", "Dot", "Duke", "Dusty", "Echo", "Fern", "Fitz", "Ginger", "Grumble", "Gus", "Hob", "Jasper", "Juno", "Kettle", "Lucky", "Mister", "Moss", "Nettle", "Nickel", "Otto", "Patch", "Pepper", "Pip", "Poppy", "Professor", "Queenie",
    "Ribbon", "Roland", "Rusty", "Sarge", "Scout", "Sixpence", "Smudge", "Socks", "Spanner", "Squeak", "Tansy", "Tin", "Tock", "Tully", "Velvet", "Whisper", "Ziggy",
];
const PHONETIC: [&str; 26] = ["Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliet", "Kilo", "Lima", "Mike", "November", "Oscar", "Papa", "Quebec", "Romeo", "Sierra", "Tango", "Uniform", "Victor", "Whiskey", "X-ray", "Yankee", "Zulu"];

/// A given name, and what goes where a family's would. `house`: the name of whoever it belongs to, if they are the sort to
/// lend it.
pub fn of(m: &Model, class: Class, house: Option<&str>, r: &mut Rng) -> (String, String) {
    let number = format!("{}{:02}", PHONETIC[r.below(26)].chars().next().unwrap_or('X'), r.below(100));
    let first = m.name.split(' ').next().unwrap_or(m.name).to_string();
    match class {
        Class::Nandroid => {
            let given = if r.chance(0.34) { first } else { PARLOUR[r.below(PARLOUR.len())].to_string() };
            (given, house.map_or(number, |h| h.to_string()))
        }
        Class::Fembot => {
            let given = if r.chance(0.55) { first } else if r.chance(0.5) { PARLOUR[r.below(PARLOUR.len())].to_string() } else { FOND[r.below(FOND.len())].to_string() };
            (given, if r.chance(0.3) { house.unwrap_or(&number).to_string() } else { number })
        }
        _ => {
            // (most are only a number; one in four has been about long enough for somebody to have called it something)
            if r.chance(0.26) { (FOND[r.below(FOND.len())].to_string(), number) } else { (first, number) }
        }
    }
}

/// What one of two calls itself, who has had enough of being called by the name of the other one.
pub fn another(class: Class, not: &str, r: &mut Rng) -> &'static str {
    let v: &[&'static str] = match class { Class::Nandroid | Class::Fembot => &PARLOUR, _ => &FOND };
    let k = r.below(v.len());
    if v[k] == not { v[(k + 1) % v.len()] } else { v[k] }
}

/// He, him, his, himself; and so on.
pub fn pronoun(v: Voice) -> [&'static str; 4] {
    match v { Voice::He => ["he", "him", "his", "himself"], Voice::She => ["she", "her", "her", "herself"], Voice::It => ["it", "it", "its", "itself"] }
}

#[cfg(test)]
mod tests {
    use super::super::book;
    use super::*;

    #[test]
    fn they_have_names() {
        let mut r = Rng::new(5);
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..400 {
            let c = Class::ALL[i % 5];
            let m = book::model(c, i as u8);
            let (g, f) = of(m, c, if i % 3 == 0 { Some("Okonkwo") } else { None }, &mut r);
            assert!(!g.is_empty() && !f.is_empty() && g.chars().next().is_some_and(|c| c.is_uppercase()), "{g} {f}");
            seen.insert(format!("{g} {f}"));
        }
        assert!(seen.len() > 330, "{}", seen.len());
    }
}
