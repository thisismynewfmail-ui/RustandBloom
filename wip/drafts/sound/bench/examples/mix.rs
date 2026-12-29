// mix <out.wav> <station,..> [option=0,..] [seed=3] [secs=40] [from=0] [ear=0,1.7,-5] [gap=8] [beds=1] [talk=1]: how a station sounds from there, without any engine
use bloom_mill::heard::{Ear, Sight};
use bloom_mill::station::{self, Job, Spec};
use ear::sound;
use glam::{Affine3A, Vec3};
use std::collections::HashMap;

fn wav(v: &[f32], rate: u32) -> Vec<u8> {
    let n = v.len() as u32 * 2;
    let mut b = vec![];
    b.extend(b"RIFF"); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes());
    b.extend([1u16, 1].iter().flat_map(|x| x.to_le_bytes())); b.extend([rate, rate * 2].iter().flat_map(|x| x.to_le_bytes())); b.extend([2u16, 16].iter().flat_map(|x| x.to_le_bytes()));
    b.extend(b"data"); b.extend(n.to_le_bytes()); b.extend(v.iter().flat_map(|x| ((x.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes()));
    b
}
struct Shelf { made: HashMap<(String, u32), Vec<f32>>, n: HashMap<String, u32> }
impl Shelf {
    fn get(&mut self, n: &str, round: bool) -> Vec<f32> {
        let k = self.n.entry(n.to_string()).or_insert(0);
        let take = if round { 0 } else { *k = (*k + 1) % 3; *k };
        self.made.entry((n.to_string(), take)).or_insert_with(|| sound::make(n, take).iter().map(|x| *x as f32 / 32768.0).collect()).clone()
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let opt = |k: &str, d: &str| a.iter().find_map(|s| s.strip_prefix(&format!("{k}="))).unwrap_or(d).to_string();
    let list = |k: &str, d: &str| opt(k, d).split(',').map(|s| s.parse::<f32>().unwrap()).collect::<Vec<_>>();
    let (out, makes) = (&a[0], a[1].split(',').collect::<Vec<_>>());
    let (options, seed, secs, from, gap) = (list("option", "0"), list("seed", "3")[0], list("secs", "40")[0], list("from", "0")[0], list("gap", "8")[0]);
    let e = list("ear", "0,1.7,-5");
    let me = Vec3::new(e[0], e[1], e[2]);
    // the same numbers as the player has
    let t = std::fs::read_to_string("/home/user/RustandBloom/godot/scripts/mill_noise.gd").unwrap();
    let part = t.split("const REACH := {").nth(1).unwrap().split('}').next().unwrap();
    let reach: HashMap<String, f32> = part.split(',').filter_map(|q| { let mut i = q.split(':'); Some((i.next()?.trim().trim_matches('"').to_string(), i.next()?.trim().parse().ok()?)) }).collect();
    let fall = |n: &str, at: Vec3| { let s = n.rsplit('.').next().unwrap(); let r = if n.contains(".far.") { 26.0 } else { *reach.get(s).unwrap_or(&4.0) }; let d = me.distance(at); let k = r / d.max(r); if r > 7.0 { k } else { k * k } };
    let rate = sound::RATE;
    let mut tape = vec![0.0f32; ((secs + 3.0) * rate) as usize];
    let mut shelf = Shelf { made: HashMap::new(), n: HashMap::new() };
    let step = 1.0 / 30.0;
    // (what is said each moment, for whoever wants to play it himself)
    let dump = opt("dump", "");
    let mut said: Vec<(Vec<String>, Vec<String>, Vec<String>)> = vec![Default::default(); (secs / step) as usize];
    let fig = bloom_mill::body::Figure::new(1.65);
    let mut asked: HashMap<&'static str, usize> = HashMap::new();
    let mut most = (0usize, 0usize);
    let mut per = vec![0usize; (secs / step) as usize + 1];
    for (i, id) in makes.iter().enumerate() {
        let make = station::by_id(id).expect("such a make");
        let spec = Spec { long: 6.0, ..Default::default() };
        let rig = make.bones(&spec);
        let job = Job { option: options[i.min(options.len() - 1)] as u8, seed: seed as u64 + i as u64, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.6, fight: 0.7, much: 0.5, ..Default::default() };
        let s = (make.score)(&rig, &spec, &job);
        println!("{id}: {:.1} s, {} cues, {} hums", s.long, s.cues.len(), s.hums.len());
        let at = Affine3A::from_translation(Vec3::new((i as f32 - (makes.len() - 1) as f32 * 0.5) * gap, 0.0, 0.0));
        let mut ear = Ear::default();
        let mut on: HashMap<u64, (Vec<f32>, f64, f32, f32)> = HashMap::new();
        for k in 0..(secs / step) as usize {
            let t = from + k as f32 * step;
            let x = t % (s.long + 2.0);
            let (p, f, who) = bloom_mill::check::moment(make, &spec, &rig, Some(&s), &fig, x);
            let (mut heard, mut hums) = (vec![], vec![]);
            ear.listen(&Sight { id: make.id, rig: &rig, score: Some(&s), pose: &p, frame: &f, who: &who, at: &at }, if x < step { -1.0 } else { x - step }, x, step, 1.0, (i as u64 + 1) << 8, &mut heard, &mut hums);
            for (n, q, loud, pitch) in &heard { said[k].0.push(format!("[\"{n}\",{},{},{},{loud},{pitch}]", q.x, q.y, q.z)); }
            for (key, n, q, loud, pitch) in &hums { said[k].1.push(format!("[{key},\"{n}\",{},{},{},{loud},{pitch}]", q.x, q.y, q.z)); }
            for n in ear.soon.drain(..) { said[k].2.push(format!("\"{n}\"")); }
            for (n, q, loud, pitch) in heard {
                *asked.entry(n).or_insert(0) += 1;
                let v = shelf.get(n, false);
                let g = loud * 1.4 * 0.7 * fall(n, q);
                let a0 = ((k as f32 * step + me.distance(q) / 340.0) * rate) as usize;
                for j in 0..(v.len() as f32 / pitch) as usize { let y = j as f32 * pitch; let (b, u) = (y as usize, y.fract()); let w = v[b] * (1.0 - u) + v.get(b + 1).copied().unwrap_or(0.0) * u; if let Some(s) = tape.get_mut(a0 + j) { *s += w * g; } }
            }
            // what goes on: the loudest fourteen
            let mut h: Vec<_> = hums.iter().map(|h| (h.3 * fall(h.1, h.2), h)).filter(|q| q.0 > 0.004).collect();
            h.sort_by(|a, b| b.0.total_cmp(&a.0));
            h.truncate(14);
            per[k] += h.len();
            most.1 = most.1.max(h.len());
            for (_, q) in &h { asked.entry(q.1).or_insert(0); }
            for (key, (v, pos, now, high)) in on.iter_mut() {
                let want = h.iter().find(|q| q.1.0 == *key).map(|q| (q.0 * 1.4 * 0.7, q.1.4)).unwrap_or((0.0, *high));
                let n = (step * rate) as usize;
                for j in 0..n { let u = j as f32 / n as f32; let (g, pi) = (*now + (want.0 - *now) * u, *high + (want.1 - *high) * u); let b = *pos as usize % v.len(); let fr = pos.fract() as f32; let w = v[b] * (1.0 - fr) + v[(b + 1) % v.len()] * fr; tape[k * n + j] += w * g; *pos += pi as f64; }
                (*now, *high) = want;
            }
            on.retain(|_, q| q.2 > 0.0005);
            for (_, q) in &h { if !on.contains_key(&q.0) { let v = shelf.get(q.1, true); let p0 = (q.0 % 97) as f64 / 97.0 * v.len() as f64; on.insert(q.0, (v, p0, 0.0, q.4)); } }
        }
    }
    if !dump.is_empty() { std::fs::write(&dump, said.iter().map(|s| format!("[[{}],[{}],[{}]]\n", s.0.join(","), s.1.join(","), s.2.join(","))).collect::<String>()).unwrap(); }
    let own: f32 = (tape.iter().map(|x| x * x).sum::<f32>() / tape.len() as f32).sqrt();
    if opt("beds", "1") == "1" {
        for (n, g) in [("arm.on.mill.choir", 0.7), ("arm.on.mill.heart", 0.41), ("arm.on.mill.hum", 0.27)] { let v = shelf.get(n, true); for (i, s) in tape.iter_mut().enumerate() { *s += v[i % v.len()] * g; } }
    }
    if opt("talk", "0") == "1" {
        let (mut q, mut k) = (0.5f32, 7u32);
        while q < secs { k = k.wrapping_mul(1103515245).wrapping_add(12345); let v = sound::syllable((k >> 16) as usize % 5, (k >> 20) % 4); let a0 = (q * rate) as usize; for (j, x) in v.iter().enumerate() { if let Some(s) = tape.get_mut(a0 + j) { *s += *x as f32 / 32768.0 * 0.8 * 0.7; } } q += if (k >> 18) % 9 == 0 { 0.6 } else { 0.135 }; }
    }
    let top = tape.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    println!("loudest {:.2}, machines {:.1} dB, at most {} go on at once, {:.1} on average", top, 20.0 * own.log10(), most.1, per.iter().sum::<usize>() as f32 / per.len() as f32);
    let mut v: Vec<_> = asked.into_iter().collect(); v.sort();
    println!("{}", v.iter().map(|(n, k)| format!("{}:{k}", n.replace("arm.", "").replace("mill.", ""))).collect::<Vec<_>>().join(" "));
    // (as the limiter of the game would have it)
    let k = if top > 0.96 { 0.96 / top } else { 1.0 };
    std::fs::write(out, wav(&tape.iter().map(|x| x * k).collect::<Vec<_>>(), rate as u32)).unwrap();
}
