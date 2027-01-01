//! What there is to build with, by its name in `world::block`: `cargo run -p bloom_core --example mats -- folder` writes a little picture of
//! the side of every material into a folder, laid two by two, for whoever has to choose one.
use bloom_core::world::{block::*, tex};
fn main() {
    let dir = std::env::args().nth(1).unwrap_or("mats".into());
    std::fs::create_dir_all(&dir).expect("a folder");
    for (i, b) in BLOCKS.iter().enumerate().filter(|b| matches!(b.1.kind, Kind::Mat | Kind::Glass | Kind::Door)) {
        let c = &tex::all()[fast()[i].layers[1] as usize];
        let mut px = format!("P6 96 96 255\n").into_bytes();
        for y in 0..96i32 {
            for x in 0..96i32 {
                let p = c.get(x * 2 / 3 % 32, y * 2 / 3 % 32);
                let back = if (x / 8 + y / 8) % 2 == 0 { 70.0 } else { 110.0 };
                let dye = if p[3] == tex::TINT { [0.55, 0.78, 0.36] } else { [1.0; 3] };
                let al = if matches!(p[3], tex::TINT | tex::GLOW) { 1.0 } else { p[3] as f32 / 255.0 };
                px.extend((0..3).map(|k| (p[k] as f32 * dye[k] * al + back * (1.0 - al)) as u8));
            }
        }
        std::fs::write(format!("{dir}/{i:03}_{}.ppm", b.name.replace(' ', "-")), px).expect("written");
    }
}
