//! Contact sheet of painted faces, for eyeballing the painter: a row for each of some people, two men, three women, one of them seventy-four, and a girl of nine; a column for each thing a face can do (she is
//! spared the last three).
//!   cargo run --profile quick -p bloom_core --example faces -- /tmp/faces.ppm [seed]
use bloom_core::body::build::{build, PersonLook};
use bloom_core::body::face::*;
use bloom_core::color::{Canvas, Rgb};
use bloom_core::genome::{Genome, Pheno, Population, HUMAN};
use bloom_core::rng::Rng;

fn main() {
    let mut args = std::env::args().skip(1);
    let (out, seed) = (args.next().unwrap_or("faces.ppm".into()), args.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(5));
    let folk: Vec<FaceLook> = [(false, 24.0f32), (false, 31.0), (true, 27.0), (true, 58.0), (false, 9.0), (false, 74.0)].into_iter().enumerate().map(|(i, (male, age))| {
        let mut r = Rng::new(seed * 31 + i as u64);
        let mut l = PersonLook::reference(Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r)));
        l.cond.age = age;
        build(&l).look
    }).collect();
    let d = FaceState::default();
    let states: Vec<FaceState> = vec![
        d,
        FaceState { lid: [0.0; 2], ..d },
        FaceState { gaze: [[1.0, 0.0]; 2], smile: 0.7, wide: 0.6, squint: [0.4; 2], blush: 0.3, ..d },
        FaceState { lid: [1.25; 2], brow: [1.0; 2], furrow: [-0.8; 2], open: 0.7, wide: 0.1, pupil: [0.9; 2], sweat: 0.7, pallor: 0.4, clock: 0.4, ..d },
        FaceState { furrow: [1.0; 2], squint: [0.4; 2], lid: [0.85; 2], teeth: 1.0, wide: 0.7, smile: -0.4, ..d },
        FaceState { furrow: [-0.9; 2], lid: [0.75; 2], tears: 0.9, smile: -0.7, open: 0.15, clock: 0.6, ..d },
        FaceState { glint: Glint::Heart, blush: 0.9, smile: 0.5, lid: [0.92; 2], ..d },
        FaceState { ruined: [1.0, 0.0], bruise: [0.0, 0.7], teeth: 1.0, wide: 0.5, nosebleed: 0.8, mouth_blood: 0.7, furrow: [0.3, -0.5], ..d },
        FaceState { glint: Glint::None, cyanosis: 0.8, pallor: 0.9, lid: [0.6; 2], pupil: [1.0; 2], open: 0.2, ..d },
    ];
    const W: i32 = 68;
    let mut sheet = Canvas::filled(states.len() as i32 * W, folk.len() as i32 * W, Rgb::hex(0x24262B));
    for (r, look) in folk.iter().enumerate() {
        for (k, st) in states.iter().enumerate().take(if look.age < 18.0 { 6 } else { 99 }) {
            sheet.blit(&paint(look, st), k as i32 * W + 2, r as i32 * W + 2);
        }
    }
    let mut buf = format!("P6\n{} {}\n255\n", sheet.w, sheet.h).into_bytes();
    for p in &sheet.px {
        buf.extend_from_slice(&p[..3]);
    }
    std::fs::write(out, buf).unwrap();
}
