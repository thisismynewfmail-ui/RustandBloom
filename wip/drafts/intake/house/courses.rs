use civ::own::{kit::Work, mill};
/// Lays the ways of a house: courses metro|kuro [anew | id..] < my copy's courses.txt > courses_<house>.txt. Named ways are laid again; `anew` all of them.
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let name = ["metro", "kuro"][n as usize];
    let file = std::env::var("FROM").unwrap_or("/tmp/claude-0/s/988394540130/scratchpad/copy/intake/rust/crates/bloom_core/src/civ/own/mill/courses.txt".into());
    let was = std::fs::read_to_string(file).unwrap();
    let again = |l: &str| { let mut w = l.split(' '); w.next(); let id = w.next().unwrap_or(""); a[1..].iter().any(|v| v == "anew" || v == id || v.strip_suffix('*').is_some_and(|v| id.starts_with(v))) };
    let keep: String = was.lines().filter(|l| l.starts_with(name) && !again(l)).map(|l| format!("{l}\n")).collect();
    let h = mill::numbers::house(n);
    let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
    let mut r = rng::Rng::new(5); let s = civ::style::style_as(o.culture, 2, 0, 3); let mut k = Work::new(&o, &s, h.w, h.d, &mut r);
    mill::bare(&mut k, h, &mill::Layout::new(n, ""));
    let t = std::time::Instant::now();
    let out = mill::course::lay_all(n, &k.c, &keep, &mut |s| println!("{s}"));
    println!("{name}: {:.1} s; {} of {} kept", t.elapsed().as_secs_f32(), keep.lines().count(), out.lines().count());
    std::fs::write(format!("courses_{name}.txt"), out).unwrap();
}
