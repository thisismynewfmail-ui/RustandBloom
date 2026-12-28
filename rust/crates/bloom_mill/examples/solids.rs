//! What is solid of each machine, seen from above, and whether whoever has its lever can stand where they stand (-3.0, -1.7) and at the desk.
use bloom_mill::station::{self, Sort, Spec};
fn main() {
    for house in 0..2u8 {
        println!("== house {house}");
        for p in bloom_mill::plan::posts(house) {
            let Some(m) = station::by_id(p.make).filter(|m| m.sort == Sort::Station || m.id == "copyist") else { continue };
            let r = m.bones(&Spec { variant: 0, long: p.long, house });
            let at = |x: f32, z: f32| r.solid.iter().filter(|b| b[1] < 1.8 && b[4] > 0.2 && x > b[0] - 0.35 && x < b[3] + 0.35 && z > b[2] - 0.35 && z < b[5] + 0.35).count();
            println!("{:10} beside {} hand {} | {}", p.id, at(-3.0, -1.7), at(-2.7, -3.5), r.solid.iter().map(|b| format!("[{:.1}..{:.1} {:.1}..{:.1} {:.1}..{:.1}]", b[0], b[3], b[1], b[4], b[2], b[5])).collect::<Vec<_>>().join(" "));
        }
    }
}
