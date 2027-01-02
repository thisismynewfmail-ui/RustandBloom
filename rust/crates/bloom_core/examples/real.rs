//! People of the realism mode without the game: how much of everything there is to them, whether any of it is out of place, and how long it takes. `real [n]` goes through every garment there is
//! on a woman, a man and a child, and through `n` people of each of the nine; what is odd about any of them is said.
use bloom_core::body::build::{PersonLook, PersonMesh};
use bloom_core::body::hair::HairStyle;
use bloom_core::body::real;
use bloom_core::body::shape::Condition;
use bloom_core::body::skeleton::B;
use bloom_core::body::wardrobe::{self, Garment, Slot, DEFS};
use bloom_core::genome::{Genome, Pheno, Population, HUMAN};
use bloom_core::rng::Rng;
use glam::Vec3;

/// What is wrong with it, if anything is.
fn odd(m: &PersonMesh) -> Vec<String> {
    let mut out = vec![];
    let h = m.shape.h / 32.0;
    for (what, s) in [("body", &m.body), ("face", &m.face)] {
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for (i, p) in s.pos.iter().enumerate() { let p = Vec3::from(*p); if !p.is_finite() { let n = s.pos.iter().filter(|p| !Vec3::from(**p).is_finite()).count(); out.push(format!("{what}: {n} corners are nowhere, the first of stuff {} on bone {} (the one before it at {:?})", s.col[i][3] >> 4, bloom_core::body::skeleton::NAMES[s.bone[i][0] as usize], s.pos[i.max(1) - 1])); return out; } (lo, hi) = (lo.min(p), hi.max(p)); }
        if lo.y < -0.10 || hi.y > h + 0.55 || lo.x < -h * 0.55 || hi.x > h * 0.55 || lo.z < -h * 0.5 || hi.z > h * 0.5 { out.push(format!("{what} goes from {lo:.2} to {hi:.2}, and they are {h:.2} high")); }
        if s.uv.iter().any(|q| !(-0.001..=1.001).contains(&q[0]) || !(-0.001..=1.001).contains(&q[1])) && what == "body" { out.push(format!("{what}: a picture that is not on the sheet")); }
        let long = s.idx.chunks_exact(3).filter(|t| { let p = [0, 1, 2].map(|i| Vec3::from(s.pos[t[i] as usize])); (p[0] - p[1]).length().max((p[1] - p[2]).length()) > 0.36 }).count();
        if long > 0 { out.push(format!("{what}: {long} faces are longer than a hand")); }
    }
    // is there something at every height of a leg, on both sides of it?
    let legs = m.shape.crotch / 32.0;
    for i in 1..24 {
        let y = legs * i as f32 / 24.0;
        for side in [-1.0f32, 1.0] {
            let there = m.body.idx.chunks_exact(3).any(|t| { let p = [0, 1, 2].map(|i| m.body.pos[t[i] as usize]); p.iter().any(|q| q[1] <= y) && p.iter().any(|q| q[1] >= y) && p.iter().all(|q| q[0] * side > -0.06 && q[0].abs() < 0.30) });
            if !there { out.push(format!("nothing of a leg at {:.0} cm", y * 100.0)); break; }
        }
    }
    out
}

/// Somebody, or a piece of them, written down for whoever wants to look at it: corners, lines, the sheet, and what a face is made of.
fn kept(path: &str, m: &PersonMesh) {
    let mut out: Vec<u8> = vec![];
    let n = |o: &mut Vec<u8>, v: usize| o.extend((v as u32).to_le_bytes());
    let f = |o: &mut Vec<u8>, v: &[f32]| v.iter().for_each(|x| o.extend(x.to_le_bytes()));
    let real = m.shape.born.as_ref().and_then(|b| b.real.clone()).expect("it is that mode");
    n(&mut out, 2);
    for (s, ink) in [(&m.body, &real.ink[0]), (&m.face, &real.ink[1])] {
        n(&mut out, s.pos.len());
        n(&mut out, s.idx.len());
        s.pos.iter().chain(&s.nrm).for_each(|v| f(&mut out, v));
        ink.iter().for_each(|v| f(&mut out, v));
        s.uv.iter().for_each(|v| f(&mut out, v));
        s.col.iter().for_each(|c| f(&mut out, &c.map(|v| v as f32 / 255.0)));
        s.idx.iter().for_each(|i| n(&mut out, *i as usize));
    }
    n(&mut out, m.atlas.w as usize);
    n(&mut out, m.atlas.h as usize);
    out.extend(m.atlas.px[..(m.atlas.w * m.atlas.h) as usize].iter().flatten());
    let face = real.face.as_ref().expect("they have been made");
    let all: Vec<(&str, [f32; 4])> = face.colours.iter().copied().chain(face.lines.iter().copied()).chain(bloom_core::body::real::visage::moves(&m.look, &Default::default())).collect();
    n(&mut out, all.len());
    for (k, v) in all { n(&mut out, k.len()); out.extend(k.as_bytes()); f(&mut out, &v); }
    std::fs::write(path, out).expect("there is room for it");
}

fn who(male: bool, seed: u64) -> Pheno {
    let mut r = Rng::new(seed);
    Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let n: u64 = args.first().and_then(|v| v.parse().ok()).unwrap_or(2);
    // (`real 4 all`: say something of each; `real 0 kimono geta`: only these)
    let (all, only): (bool, Vec<&String>) = (args.iter().any(|a| a == "all"), args.iter().skip(1).filter(|a| *a != "all").collect());
    real::set(true);
    // (`real who salt 6 m 34 0.5`: what somebody of the studio's has on, and how they are measured)
    if args.first().is_some_and(|a| a == "who") {
        for q in args[1..].chunks(5) {
            let (tag, seed, male, age, wealth) = (q[0].as_str(), q[1].parse::<u64>().unwrap_or(1), q[2] == "m", q[3].parse::<f32>().unwrap_or(30.0), q[4].parse::<f32>().unwrap_or(0.5));
            let mut r = Rng::new(seed);
            let ph = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r));
            let c = Condition::natural(&ph, age);
            let o = wardrobe::dress(male, age >= 18.0, &[(tag, 1.0)], wealth, r.f32(), 0.3, &mut r);
            let f = real::frame::Frame::of(&ph, &c);
            let b = &f.body.b;
            println!("{tag} {seed}: {} | {:.0} cm, shoulders {:.1}, chest {:.1}, waist {:.1}, hips {:.1}, head {:.1}, {:.2} heads broad", o.items.iter().map(|g| g.def().id).collect::<Vec<_>>().join(" "), f.tall, b.shoulder * 2.0, b.chest * 2.0, b.waist * 2.0, b.hip * 2.0, f.tall - b.chin, b.shoulder * 2.0 / (f.lines.bone(1.57, 1.0).x * 2.0 * f.seat.k));
        }
        return;
    }
    // (`real cut /some/folder`: somebody of whom something has come off, and all of that, each in a file of its own)
    if args.first().is_some_and(|a| a == "cut") {
        let to = args.get(1).cloned().unwrap_or_else(|| ".".into());
        real::set_grade(real::Grade::Near);
        let mut l = PersonLook::reference(who(false, 5));
        let cuts = [B::FArmL, B::UArmR, B::ShinR, B::FootL, B::HandR, B::ThighL, B::Head];
        let (mut odds, mut some) = (0, vec![]);
        for c in cuts {
            l.severed = vec![c];
            let (rest, piece) = (bloom_core::body::build::build(&l), bloom_core::body::folk::piece(&l, c));
            for (what, m) in [("who is left", Some(&rest)), ("what is gone", piece.as_ref())] {
                let Some(m) = m else { println!("{c:?}: there is no {what}"); continue };
                let v = odd(m).into_iter().filter(|o| !o.contains("of a leg") && !o.contains("high")).collect::<Vec<_>>();
                if !v.is_empty() { odds += 1; println!("{c:?}, {what}: {}", v.join("; ")); }
                println!("{c:?}, {what}: {} faces", m.body.idx.len() / 3);
            }
            if let Some(p) = piece { some.push((c, p)); }
        }
        l.severed = vec![B::FArmL, B::ShinR];
        kept(&format!("{to}/left.bin"), &bloom_core::body::build::build(&l));
        for (c, p) in some { kept(&format!("{to}/{c:?}.bin"), &p); }
        println!("{odds} of them odd");
        return;
    }
    // (`real one`: a single one of them, as in a street, for whoever wants to watch where the time goes)
    if args.first().is_some_and(|a| a == "one") {
        let mut l = PersonLook::reference(who(false, 5));
        l.outfit.put(Garment::named("longcoat", 0x6A7A9A, 0xD8C8A8, wardrobe::Pattern::Solid, 2));
        real::set_grade(real::Grade::Street);
        let m = bloom_core::body::build::build(&l);
        println!("{} faces, {} dots down", m.body.idx.len() / 3, m.atlas.h);
        return;
    }
    // (`real cost`: what somebody takes to make, one after the other, in each grade and in the other mode)
    if args.first().is_some_and(|a| a == "cost") {
        let people: Vec<PersonLook> = (0..18u64).map(|i| {
            let mut r = Rng::new(900 + i);
            let (male, age) = (i % 2 == 1, 20.0 + (i * 7 % 50) as f32);
            let mut l = PersonLook::reference(who(male, 900 + i));
            l.cond = Condition::natural(&l.pheno, age);
            l.outfit = wardrobe::dress(male, true, &[(["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu"][i as usize % 9], 1.0)], 0.5, r.f32(), 0.3, &mut r);
            l.hair = HairStyle::random(male, age, &mut r);
            l
        }).collect();
        let some: usize = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(5);
        for (name, grade) in std::iter::once(("blocks".to_string(), None)).chain(real::Grade::ALL.into_iter().take(some).map(|g| (format!("{g:?}"), Some(g)))) {
            real::set(grade.is_some());
            if let Some(g) = grade { real::set_grade(g); }
            let (mut faces, mut dots) = (0, 0);
            let mut ms: Vec<f32> = people.iter().map(|l| { let t = std::time::Instant::now(); let m = bloom_core::body::build::build(l); faces += (m.body.idx.len() + m.face.idx.len()) / 3; dots += m.atlas.w * m.atlas.h; t.elapsed().as_secs_f32() * 1000.0 }).collect();
            // (and by what it is that they are of: see `Stuff`)
            if args.iter().any(|a| a == "kinds") {
                let mut n = [0usize; 12];
                for l in &people { let m = bloom_core::body::build::build(l); for t in m.body.idx.chunks(3) { n[((m.body.col[t[0] as usize][3] >> 4) as usize).min(11)] += 1; } n[10] += m.face.idx.len() / 3; }
                println!("   skin, cloth, silk, leather, metal, hair, gloss, glow, glass, fur, head: {:?}", n.map(|v| v / 18));
            }
            ms.sort_by(f32::total_cmp);
            println!("{name}: {:.0} ms in the middle, {:.0} at most; {} faces; {:.1} MB of picture", ms[9], ms[17], faces / 18, dots as f32 * 4.0 / 18.0 / 1048576.0);
        }
        return;
    }
    let mut jobs: Vec<(String, PersonLook)> = vec![];
    for d in DEFS {
        if !only.is_empty() && !only.iter().any(|o| *o == d.id) { continue; }
        for (male, age) in [(false, 27.0), (true, 31.0), (false, 8.0)] {
            if d.sex == wardrobe::Sex::M && !male || d.sex == wardrobe::Sex::F && male { continue; }
            let mut l = PersonLook::reference(who(male, 5));
            l.cond = Condition::natural(&l.pheno, age);
            if male { l.hair.style = 23; }
            l.outfit.items.retain(|g| !matches!(d.slot, Slot::OuterTop | Slot::OuterBottom | Slot::Jacket) || g.slot() != Slot::InnerTop);
            l.outfit.put(Garment::named(d.id, 0x6A7A9A, 0xD8C8A8, d.pats.first().copied().unwrap_or(wardrobe::Pattern::Solid), 2));
            jobs.push((format!("{} on {} of {age}", d.id, if male { "a man" } else { "a woman" }), l));
        }
    }
    for (c, tag) in ["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu"].into_iter().enumerate() {
        for seed in 0..n {
            let male = seed % 2 == 1;
            let mut r = Rng::new(seed * 31 + c as u64);
            let ph = who(male, seed * 100 + c as u64);
            let mut l = PersonLook::reference(ph.clone());
            let age = [24.0, 33.0, 9.0, 61.0, 15.0, 41.0, 3.0, 78.0][(seed % 8) as usize];
            l.cond = Condition::natural(&ph, age);
            l.outfit = wardrobe::dress(male, age >= 18.0, &[(tag, 1.0)], r.f32(), r.f32(), 0.3, &mut r);
            l.hair = HairStyle::random(male, age, &mut r);
            l.seed = seed * 977 + c as u64;
            (l.outfit.custom, l.outfit.means) = (c as u8 + 1, (r.f32() * 3.4) as u8);
            jobs.push((format!("{tag} {seed}: {}", l.outfit.items.iter().map(|g| g.def().id).collect::<Vec<_>>().join(" ")), l));
        }
    }
    if args.iter().any(|a| a == "crowd") {
        for i in 0..18u64 { for w in 0..8 {
            let (seed, male, tag) = (100 + i, i / 9 == 1, ["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu"][(i % 9) as usize]);
            let mut r = Rng::new(seed);
            let ph = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r));
            let mut l = PersonLook::reference(ph.clone());
            l.cond = Condition::natural(&ph, 20.0 + ((i * 13) % 45) as f32);
            l.outfit = wardrobe::dress(male, true, &[(tag, 1.0)], 0.1 + 0.12 * w as f32, r.f32(), 0.3, &mut r);
            l.hair = HairStyle::random(male, 30.0, &mut r);
            l.seed = seed;
            l.outfit.custom = (i % 9) as u8 + 1;
            jobs.push((format!("crowd {i} {tag} {w}: {}", l.outfit.items.iter().map(|g| g.def().id).collect::<Vec<_>>().join(" ")), l));
        } }
    }
    let t = std::time::Instant::now();
    let (next, bad, took) = (std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicU64::new(0));
    use std::sync::atomic::Ordering::Relaxed;
    std::thread::scope(|s| for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
        s.spawn(|| while let Some((what, l)) = jobs.get(next.fetch_add(1, Relaxed)) {
            let t = std::time::Instant::now();
            let m = bloom_core::body::build::build(l);
            let ms = t.elapsed().as_millis() as u64;
            took.fetch_add(ms, Relaxed);
            let v = odd(&m);
            if !v.is_empty() { bad.fetch_add(1, Relaxed); println!("{what}: {}", v.join("; ")); }
            if all { println!("  {what}: {} faces, {} dots down, {ms} ms", (m.body.idx.len() + m.face.idx.len()) / 3, m.atlas.h); }
        });
    });
    println!("{} people, {} of them odd, {:.0} ms each, all of it in {:.0} s", jobs.len(), bad.load(Relaxed), took.load(Relaxed) as f32 / jobs.len().max(1) as f32, t.elapsed().as_secs_f32());
}
