// which <station or all>: whose score falls over when it is asked for the names of its sounds, and with what job
use bloom_mill::heard;
use bloom_mill::station::{self, Spec};
fn main() {
    let only = std::env::args().nth(1).unwrap_or("all".into());
    let mut all = std::collections::BTreeSet::new();
    std::panic::set_hook(Box::new(|i| eprintln!("   {}", i.to_string().replace('\n', " "))));
    for m in station::ALL {
        if only != "all" && m.id != only { continue; }
        for (house, variant) in [(0, 0), (1, 1), (0, 2)] {
            let r = std::panic::catch_unwind(|| heard::names(m, &Spec { long: 6.0, house, variant }));
            match r { Ok(v) => { all.extend(v.iter().copied()); println!("{} {house}/{variant}: {} names", m.id, v.len()) } Err(_) => println!("{} {house}/{variant}: FALLS OVER", m.id) }
        }
    }
    println!("{} names in all: {}", all.len(), all.into_iter().collect::<Vec<_>>().join(" "));
}
