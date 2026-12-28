//! How long each thing takes that a station can do: at the least, on the average and at the most, by who has the lever and who is in it.
use bloom_mill::station::{self, takes, Job, Sort, Spec};
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for house in 0..2u8 {
        println!("== house {house}");
        for m in station::ALL.iter().filter(|m| m.sort == Sort::Station || m.id == "copyist") {
            let s = Spec { variant: 0, long: match m.id { "vault" => 13.0, "ladle" | "magnet" => 27.0, _ => 0.0 }, house };
            let r = m.bones(&s);
            let mut out = vec![];
            for (k, o) in m.options.iter().enumerate() {
                let mut v = vec![];
                for n in 0..12u64 {
                    let x = n as f32 / 11.0;
                    let has = if o.takes & takes::BODY != 0 { 63 } else if o.takes & takes::HEAD != 0 { 1 } else if o.takes & takes::TRUNK != 0 { 62 } else { 3 };
                    let j = Job { option: k as u8, seed: 77 + n * 131, has, tall: 1.68, grade: 3, awake: true, cruel: x, fight: 1.0 - x, much: 0.5, many: 0b111, place: 1, ..Job::default() };
                    if let Ok(s) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (m.score)(&r, &s, &j))) { v.push(s.long); }
                }
                if v.is_empty() { out.push(format!("{} (none)", o.id)); continue; }
                v.sort_by(f32::total_cmp);
                out.push(format!("{} {:.0} {:.0} {:.0}", o.id, v[0], v.iter().sum::<f32>() / v.len() as f32, v[v.len() - 1]));
            }
            println!("{:10} {}", m.id, out.join(" | "));
        }
    }
}
