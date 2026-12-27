//! Write sounds out as files, to listen to or to look at.
//! `cargo run --example voices -- <folder> [names, between commas; all the animals and their choruses if none] [takes]`
use bloom_core::life::beast::KINDS;
use bloom_core::sound::{make, voices, RATE};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(a.get(1).cloned().unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&dir).expect("a place to put them");
    let mut names: Vec<String> = match a.get(2).filter(|w| !w.is_empty()) {
        Some(w) => w.split(',').map(str::to_string).collect(),
        None => KINDS.iter().filter(|q| !q.machine && !q.call.is_empty()).map(|q| q.call.to_string()).chain(voices::DAWNS.iter().map(|n| n.to_string())).collect(),
    };
    names.sort();
    names.dedup();
    let takes: u32 = a.get(3).and_then(|n| n.parse().ok()).unwrap_or(1);
    for n in &names {
        for k in 0..takes {
            let t = std::time::Instant::now();
            let v = make(n, k);
            let mut o = vec![];
            o.extend(b"RIFF");
            o.extend((36 + v.len() as u32 * 2).to_le_bytes());
            o.extend(b"WAVEfmt ");
            o.extend(16u32.to_le_bytes());
            for h in [1u16, 1] {
                o.extend(h.to_le_bytes());
            }
            o.extend((RATE as u32).to_le_bytes());
            o.extend((RATE as u32 * 2).to_le_bytes());
            for h in [2u16, 16] {
                o.extend(h.to_le_bytes());
            }
            o.extend(b"data");
            o.extend((v.len() as u32 * 2).to_le_bytes());
            o.extend(v.iter().flat_map(|x| x.to_le_bytes()));
            std::fs::write(dir.join(format!("{n}{k}.wav")), o).expect("written");
            println!("{n} {k}: {:.2} s, made in {:.1} ms", v.len() as f32 / RATE, t.elapsed().as_secs_f32() * 1e3);
        }
    }
}
