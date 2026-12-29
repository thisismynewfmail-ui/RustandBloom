//! Where the mouths of a station are.
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = bloom_mill::station::by_id(&a[0]).expect("a station");
    let g = |n: &str, d: f32| a.iter().find_map(|x| x.strip_prefix(n).and_then(|v| v.parse::<f32>().ok())).unwrap_or(d);
    let r = m.bones(&bloom_mill::station::Spec { long: g("long=", 1.0), house: g("house=", 0.0) as u8, variant: 0 });
    for s in &r.sockets { println!("{:10} {:.2} {:.2}", s.name, s.at, s.way); }
}
