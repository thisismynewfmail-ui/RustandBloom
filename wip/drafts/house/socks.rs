use bloom_mill::station::{self, Spec, Sort};
fn main() {
    for m in station::ALL.iter().filter(|m| m.sort == Sort::Station) {
        for h in 0..2 { let r = m.bones(&Spec { variant: 0, long: match m.id { "vault" => 13.0, "ladle" | "magnet" => 24.0, _ => 1.0 }, house: h });
        let v: Vec<String> = r.sockets.iter().filter(|s| s.name.starts_with("in") || s.name.starts_with("out") || s.name.starts_with("gate")).map(|s| format!("{} {:.2},{:.2},{:.2}", s.name, s.at.x, s.at.y, s.at.z)).collect();
        println!("{} {h} room {:?}: {}", m.id, m.room, v.join(" | ")); }
    }
}
