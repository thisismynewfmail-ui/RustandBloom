//! Contact sheet of painted faces, for eyeballing the painter: `cargo run --example faces out.ppm`
use bloom_core::body::face::*;
use bloom_core::color::{Canvas, Rgb};

fn main() {
    let out = std::env::args().nth(1).unwrap_or("faces.ppm".into());
    let look = |k: usize| FaceLook {
        skin: bloom_core::body::tone::skin([0.5, 0.15, 0.85, 0.4, 0.6, 0.3][k % 6]),
        hair: Rgb::hex([0xD2742A, 0x2A1C1A, 0xE3C48A, 0x5A3522, 0x8E3A1C, 0x18141A][k % 6]),
        iris: [bloom_core::body::tone::iris([0.1, 0.3, 0.5, 0.8, 0.05, 0.95][k % 6], [0.7, 0.2, 0.6, 0.4, 0.1, 0.3][k % 6]); 2],
        male: k % 6 == 3 || k % 6 == 5,
        age: [24.0, 27.0, 31.0, 58.0, 22.0, 35.0][k % 6],
        eye_w: [1.0, 1.06, 0.95, 0.9, 1.08, 0.94][k % 6],
        eye_h: [1.0, 0.92, 1.08, 0.78, 1.05, 0.82][k % 6],
        eye_gap: 0.0,
        tilt: [0.5, 1.4, 0.0, 0.1, -0.6, 0.4][k % 6],
        lash: [0.6, 1.3, 0.4, 0.0, 1.0, 0.0][k % 6],
        brow: 0.0,
        arch: 0.4,
        nose: 0.0,
        lip: [0.2, 1.2, -0.3, -0.4, 0.8, 0.0][k % 6],
        freckle: [0.35, 0.0, 0.0, 0.0, 0.9, 0.0][k % 6],
        liner: [0.2, 0.9, 0.0, 0.0, 0.3, 0.0][k % 6],
        shadow: if k % 6 == 1 { Some(Rgb::hex(0x7A3B6A)) } else { None },
        lipstick: if k % 6 == 1 { Some(Rgb::hex(0xA3172E)) } else { None },
        stubble: [0.0, 0.0, 0.0, 0.35, 0.0, 0.8][k % 6],
        mole: if k % 6 == 1 { Some((36, 41)) } else { None },
        marks: vec![],
        seed: k as u64 * 77 + 5,
        mask: None,
    };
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
    let (gw, gh) = (states.len() as i32, 6);
    let mut sheet = Canvas::filled(gw * 56, gh * 56, Rgb::hex(0x24262B));
    for r in 0..gh {
        for (k, st) in states.iter().enumerate() {
            sheet.blit(&paint(&look(r as usize), st), k as i32 * 56 + 2, r * 56 + 2);
        }
    }
    let mut buf = format!("P6\n{} {}\n255\n", sheet.w, sheet.h).into_bytes();
    for p in &sheet.px {
        buf.extend_from_slice(&p[..3]);
    }
    std::fs::write(out, buf).unwrap();
}
