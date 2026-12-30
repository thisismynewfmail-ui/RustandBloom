//! What every option of every machine there is takes, and what is done in it at which second: written down once, for the light lab.
use bloom_mill::score::What;
use bloom_mill::station::{self, takes, Job, Sort, Spec};
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for m in station::ALL.iter().filter(|m| m.sort == Sort::Station || m.id == "copyist") {
        for house in 0..2u8 {
            let s = Spec { variant: 0, long: match m.id { "vault" => 13.0, "ladle" | "magnet" => 24.0, _ => 0.0 }, house };
            let r = m.bones(&s);
            for (k, o) in m.options.iter().enumerate() {
                for n in 0..6u64 {
                    let x = n as f32 / 5.0;
                    for (tag, has) in [("body", 63u8), ("trunk", 62), ("bare", 3), ("torso", 2), ("head", 1)] {
                        let t = o.takes;
                        let fits = match tag { "body" | "bare" => t & takes::BODY != 0, "trunk" | "torso" => t & takes::TRUNK != 0, _ => t & takes::HEAD != 0 };
                        let other = t & (takes::BODY | takes::TRUNK | takes::HEAD) == 0 && tag == "torso";
                        if !fits && !other { continue; }
                        let j = Job { option: k as u8, seed: 77 + n * 131, has, tall: 1.68, grade: 3, awake: tag != "trunk" && tag != "torso", cruel: x * 0.6, fight: 1.0 - x, much: 0.5, many: 0b111, place: 1, ..Job::default() };
                        let Ok(q) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (m.score)(&r, &s, &j))) else { continue };
                        let d: Vec<String> = q.cues.iter().filter_map(|c| if let What::Deed(d) = c.what { Some(format!("{:.2}:{d:?}", c.t).replace(' ', "")) } else { None }).collect();
                        println!("{} {} {house} {tag} {:.2} {}", m.id, o.id, q.long, d.join("/"));
                    }
                }
            }
        }
    }
}
