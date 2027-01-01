//! Numbers out of the ground as it is made now, for the test that holds old worlds to them (`world::map`).
use bloom_core::world::map::*;
fn main() {
    for seed in [5u64, 42, 612] {
        let m = Map::of(seed, 2, None);
        print!("({seed}, {}, {}, &[", m.reaches.len(), m.wonders.len());
        for i in 0..40i32 {
            let (x, z) = (1700.5 + (i * 7919 % 29000) as f32, 1900.5 + (i * 6007 % 28800) as f32);
            let (h, w) = m.ground(x, z);
            print!("({h:?}, {w:?}, {}), ", m.biome_at(x, z) as u8);
        }
        println!("]),");
    }
}
