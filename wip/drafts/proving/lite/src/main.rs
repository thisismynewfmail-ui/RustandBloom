#![allow(dead_code, unused_imports)]
// My machines by themselves, with the picture tool: a small thing to build.
mod tool;
mod through;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) { Some("through") => through::main(&a[2..]), Some("weigh") => through::weigh(&a[2..]), Some("reach") => through::reach(&a[2..]), Some("tests") => {
        let mut bad = 0;
        for (n, f) in bloom_mill::station::proof_tests::EACH.iter().filter(|q| a.len() < 3 || a[2..].iter().any(|w| q.0.contains(w.as_str()))) {
            let t = std::time::Instant::now();
            let ok = std::panic::catch_unwind(f).is_ok();
            bad += !ok as i32;
            println!("test {n} ... {} ({:.1} s)", if ok { "ok" } else { "FAILED" }, t.elapsed().as_secs_f32());
        }
        println!("{bad} failed");
    }, _ => tool::main() }
}
