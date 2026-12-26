//! Enter whatever has been added to the tables that saved worlds number things by. It will
//! not write down a table that has been changed anywhere but at its end.
//! `cargo run -p bloom_core --example ledger`
use bloom_core::ledger;

fn main() {
    let dir = ledger::shelf();
    std::fs::create_dir_all(&dir).expect("a place to keep them");
    let mut bad = 0;
    for (n, now) in ledger::tables() {
        let p = dir.join(format!("{n}.txt"));
        let t = std::fs::read_to_string(&p).unwrap_or_default();
        let was: Vec<&str> = t.lines().collect();
        if was.iter().zip(&now).any(|(a, b)| a != b) || was.len() > now.len() {
            bad += 1;
            eprintln!("NOT entered. {}", ledger::against(n, &was, &now).unwrap_err());
            continue;
        }
        if now.len() > was.len() {
            println!("{n}: {} new: {}", now.len() - was.len(), now[was.len()..].iter().take(8).cloned().collect::<Vec<_>>().join(", "));
            std::fs::write(&p, now.join("\n") + "\n").expect("written");
        } else {
            println!("{n}: {} entries, nothing new", now.len());
        }
    }
    std::process::exit(bad);
}
