//! What must never be renumbered.
//!
//! Saved worlds name some things by their number: the blocks in a wall, what is in
//! somebody's pockets, the coat on their back, the wires in their head, what a rifle is put
//! together from, the kind of house a shop is in. Those tables may be added to **at the end** and nowhere else, and nothing in
//! them may be renamed or taken out. The lists in `ledger/` are what they were the last time
//! anybody promised that, and a test holds them to it.
//!
//! After adding something: `cargo run -p bloom_core --example ledger`.

use crate::body::wardrobe;
use crate::droid::{book, Class};
use crate::life::beast;
use crate::life::item::{Skill, THINGS};
use crate::life::mind::{Goal, SENSES};
use crate::world::block::BLOCKS;
use crate::world::props;

/// Every table that is saved by number: what its list is called, and what is in it now.
pub fn tables() -> Vec<(&'static str, Vec<String>)> {
    let own = |v: &str| v.to_string();
    vec![
        ("blocks", BLOCKS.iter().map(|b| own(b.name)).collect()),
        ("furniture", props::DEFS.iter().map(|d| own(d.name)).collect()),
        // (streets are written down by name, but a firm knows by its number what kind of a house it is in)
        ("buildings", crate::civ::arch::ARCHES.iter().map(|a| own(a.name)).collect()),
        ("things", THINGS.iter().map(|d| own(d.name)).collect()),
        ("garments", wardrobe::DEFS.iter().map(|d| own(d.id)).collect()),
        ("beasts", beast::KINDS.iter().map(|k| own(k.name)).collect()),
        ("skills", Skill::ALL.iter().map(|s| own(s.name())).collect()),
        ("goals", Goal::ALL.iter().map(|g| format!("{g:?}")).collect()),
        ("senses", SENSES.iter().map(|s| own(s)).collect()),
        ("gun_parts", bloom_arms::parts::PARTS.iter().map(|p| own(p.id)).collect()),
        ("gun_finishes", bloom_arms::finish::FINISHES.iter().map(|f| own(f.id)).collect()),
        ("gun_quirks", bloom_arms::quirk::QUIRKS.iter().map(|q| own(q.id)).collect()),
        ("gun_stories", bloom_arms::story::STORIES.iter().map(|s| own(s.name)).collect()),
        // what an android is, by the place of its model in its class, of a coat of paint in the row of cans, and of a board in
        // the rack
        ("droid_basic", book::list(Class::Basic)),
        ("droid_fem", book::list(Class::Fembot)),
        ("droid_nan", book::list(Class::Nandroid)),
        ("droid_labor", book::list(Class::Labor)),
        ("droid_misc", book::list(Class::Misc)),
        ("droid_sprays", book::SPRAYS.iter().map(|s| own(s.0)).collect()),
        ("droid_genes", crate::genome::DROID.loci.iter().map(|l| own(l.gene)).collect()),
    ]
}

/// Where the lists are kept.
pub fn shelf() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ledger")
}

/// What is wrong with a table, if anything, held against its list.
pub fn against(name: &str, was: &[&str], now: &[String]) -> Result<(), String> {
    for (i, w) in was.iter().enumerate() {
        match now.get(i) {
            Some(n) if n == w => {}
            Some(n) => return Err(format!("{name}: number {i} was \"{w}\" and is now \"{n}\". Worlds already saved call it by its number: put new entries at the end, and leave the old ones where they are, under the names they have.")),
            None => return Err(format!("{name}: number {i}, \"{w}\", is gone. Somebody somewhere has one. Keep the entry, even if nothing makes it any more.")),
        }
    }
    if now.len() > was.len() {
        return Err(format!("{name}: new since the ledger was written: {}. If they are at the end, as they should be, enter them: cargo run -p bloom_core --example ledger", now[was.len()..].join(", ")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_has_been_renumbered() {
        let mut bad = vec![];
        for (n, now) in tables() {
            let t = std::fs::read_to_string(shelf().join(format!("{n}.txt"))).unwrap_or_default();
            let was: Vec<&str> = t.lines().collect();
            if let Err(e) = against(n, &was, &now) {
                bad.push(e);
            }
        }
        assert!(bad.is_empty(), "\n{}\n", bad.join("\n"));
    }

    #[test]
    fn it_would_notice() {
        let now = ["oak", "birch", "stone"].map(String::from);
        assert!(against("t", &["oak", "birch", "stone"], &now).is_ok());
        assert!(against("t", &["oak", "birch"], &now).is_err_and(|e| e.contains("stone") && e.contains("example ledger")));
        assert!(against("t", &["oak", "stone"], &now).is_err_and(|e| e.contains("number 1 was \"stone\"")));
        assert!(against("t", &["oak", "birch", "stone", "sand"], &now).is_err_and(|e| e.contains("gone")));
    }
}
