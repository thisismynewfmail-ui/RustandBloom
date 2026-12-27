//! What things sound like, as files to play or to look at:
//! `cargo run --profile quick -p bloom_core --example hear -- <folder> [takes] arm.shot.1.7.1 cry.burn.1 thunder ..`
//! With no names, everything that weapons have to say. For each: how long it is, how loud, when it is at its loudest, what it cost.
use bloom_core::sound;
use std::time::Instant;

/// A strip of samples in the plainest file there is for them.
fn wav(v: &[i16], rate: u32) -> Vec<u8> {
    let n = v.len() as u32 * 2;
    let mut b = vec![];
    for (tag, size) in [(b"RIFF", 36 + n), (b"WAVE", 0), (b"fmt ", 16)] {
        b.extend(tag);
        if tag != b"WAVE" {
            b.extend(size.to_le_bytes());
        }
    }
    // plain numbers, one channel, so many a second, two bytes each
    b.extend([1u16, 1].iter().flat_map(|x| x.to_le_bytes()));
    b.extend([rate, rate * 2].iter().flat_map(|x| x.to_le_bytes()));
    b.extend([2u16, 16].iter().flat_map(|x| x.to_le_bytes()));
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    b.extend(v.iter().flat_map(|x| x.to_le_bytes()));
    b
}

fn main() {
    let mut a = std::env::args().skip(1).peekable();
    let dir = std::path::PathBuf::from(a.next().expect("a folder to put them in"));
    std::fs::create_dir_all(&dir).expect("the folder");
    let takes = a.peek().and_then(|n| n.parse::<u32>().ok()).inspect(|_| { a.next(); }).unwrap_or(1);
    let mut names: Vec<String> = a.collect();
    if names.is_empty() {
        names = sound::arms::common().into_iter().chain(sound::arms::reports(0)).collect();
    }
    let (mut ms, mut kb) = (0.0, 0);
    for n in &names {
        for t in 0..takes {
            let q = Instant::now();
            let v = sound::make(n, t);
            let cost = q.elapsed().as_secs_f64() * 1e3;
            let rate = sound::arms::rate(n);
            let rms = (v.iter().map(|x| (*x as f64 / 32768.0).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
            let top = v.iter().enumerate().max_by_key(|x| x.1.unsigned_abs()).map_or(0, |x| x.0);
            println!("{n:24} {t}  {:5.2} s  {:6.1} dB  loudest at {:4.0} ms  {cost:5.1} ms", v.len() as f32 / rate, 20.0 * rms.max(1e-6).log10(), top as f32 / rate * 1e3);
            std::fs::write(dir.join(format!("{n}~{t}.wav")), wav(&v, rate as u32)).expect("written");
            ms += cost;
            kb += v.len() / 512;
        }
    }
    println!("{} sounds, {takes} of each: {ms:.0} ms, {kb} KB", names.len());
}
