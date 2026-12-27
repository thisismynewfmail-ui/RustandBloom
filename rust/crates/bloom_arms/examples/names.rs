//! What they are called, for reading over: `names [maker|all] [how many] [seed]`.

use bloom_arms::dice::Dice;
use bloom_arms::name::{called, name};
use bloom_arms::{Load, Maker, Piece};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let who = a.first().map_or("all", |s| s.as_str()).to_lowercase();
    let n = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(24);
    let mut d = Dice::new(a.get(2).and_then(|v| v.parse().ok()).unwrap_or(1));
    for m in Maker::ALL.iter().filter(|m| who == "all" || format!("{m:?}").to_lowercase() == who) {
        println!("---- {}", m.name());
        for i in 0..n {
            let v = m.makes();
            let c = v[d.weighted(&v.iter().map(|q| q.1).collect::<Vec<_>>())].0;
            let p = Piece::forge(*m, c, [1, 2, 3, 0, 4, 2, 1, 3][i % 8], &mut d);
            let q: Vec<&str> = p.quirk.iter().filter_map(|q| bloom_arms::quirk::at(*q)).map(|q| q.id).collect();
            println!("{:34} {:44} {} {}{}", name(&p), called(&p.weapon()), bloom_arms::piece::GRADES[p.grade as usize], c.name(), if p.load == Load::Plain && q.is_empty() { String::new() } else { format!(" ({}{}{})", if p.load == Load::Plain { "" } else { p.load.name() }, if p.load != Load::Plain && !q.is_empty() { ", " } else { "" }, q.join(", ")) });
        }
    }
}
