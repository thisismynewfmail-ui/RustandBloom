use bloom_core::{body::shape::*, genome::*, rng::Rng};
fn main() {
    let mut r = Rng::new(11);
    for male in [false, true] {
        for fat in [0.1, 0.35, 0.6, 0.9] {
            let (mut m, mut b, mut lo, mut hi) = (0.0, 0.0, 999.0f32, 0.0f32);
            for _ in 0..200 {
                let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r));
                let s = Shape::new(&p, &Condition { age: 25.0, fat, muscle: 0.4, pregnant: 0.0 });
                let kg = s.mass();
                m += kg / 200.0;
                b += kg / (p.height / 100.0f32).powi(2) / 200.0;
                lo = lo.min(kg);
                hi = hi.max(kg);
            }
            println!("male={male} fat={fat} mass={m:.1} bmi={b:.1} range {lo:.0}-{hi:.0}");
        }
    }
}
