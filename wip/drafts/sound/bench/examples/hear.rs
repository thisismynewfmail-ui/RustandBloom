use ear::sound;
use std::time::Instant;
fn wav(v: &[i16], rate: u32) -> Vec<u8> {
    let n = v.len() as u32 * 2;
    let mut b = vec![];
    b.extend(b"RIFF"); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes());
    b.extend([1u16, 1].iter().flat_map(|x| x.to_le_bytes())); b.extend([rate, rate * 2].iter().flat_map(|x| x.to_le_bytes())); b.extend([2u16, 16].iter().flat_map(|x| x.to_le_bytes()));
    b.extend(b"data"); b.extend(n.to_le_bytes()); b.extend(v.iter().flat_map(|x| x.to_le_bytes()));
    b
}
fn main() {
    let mut a = std::env::args().skip(1);
    let dir = std::path::PathBuf::from(a.next().unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let takes: u32 = a.next().unwrap().parse().unwrap();
    let mut names: Vec<String> = a.collect();
    if names.is_empty() { names = sound::arms::mill::all(); }
    let (mut ms, mut kb, mut worst) = (0.0, 0, (0.0, String::new()));
    for n in &names {
        for t in 0..if sound::round(n) || n.starts_with("tune.") { 1 } else { takes } {
            let q = Instant::now();
            let v = if let Some(c) = n.strip_prefix("tune.") { let c: u8 = c.parse().unwrap(); sound::tune(c, c as u64 * 77 + 5, "") } else if let Some(k) = n.strip_prefix("syl.") { sound::syllable(k.parse().unwrap(), t) } else { sound::make(n, t) };
            let c = q.elapsed().as_secs_f64() * 1e3;
            if c > worst.0 { worst = (c, n.clone()); }
            ms += c; kb += v.len() / 512;
            std::fs::write(dir.join(format!("{n}~{t}.wav")), wav(&v, sound::arms::rate(n) as u32)).unwrap();
        }
    }
    println!("{} sounds: {ms:.0} ms, {kb} KB; dearest {} {:.1} ms", names.len(), worst.1, worst.0);
}
