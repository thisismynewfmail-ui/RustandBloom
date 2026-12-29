use bloom_mill::flow::{circuit, End, Kind, Runs};
use bloom_mill::plan;
use bloom_mill::station::{self, takes, Sort};

fn floor(n: i8) -> String { if n == 0 { "street".into() } else { format!("{n}") } }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let what = a.first().map_or("table", |s| s.as_str());
    let [m, k] = [plan::graph(0, &|_| None), plan::graph(1, &|_| None)];
    match what {
        "table" => {
            // every station of the plan, in its order, and then what stands in the plan of nobody
            let mut had = vec![];
            for p in m.posts.iter().chain(&k.posts) {
                if had.contains(&p.make) || p.make.is_empty() { continue; }
                had.push(p.make);
                let make = station::by_id(p.make).unwrap();
                let at = |g: &bloom_mill::flow::Graph| { let v: Vec<_> = g.posts.iter().filter(|q| q.make == p.make).collect(); if v.is_empty() { "none".to_string() } else { format!("{}{}", floor(v[0].floor), if v.len() > 1 { format!(" x{}", v.len()) } else { String::new() }) } };
                let runs = match p.runs { Runs::Nobody => "nobody".to_string(), Runs::Heads(n) => format!("head{}", if n > 1 { format!("s x{n}") } else { String::new() }), Runs::Staff => "staff".into() };
                println!("@{}|{}|{}|{}|{}|{}|{}", make.id, make.name, at(&m), at(&k), runs, p.keeps, circuit::NAMES[p.circuit as usize]);
                for c in make.options { println!("  {}|{}|{}|{}", c.id, c.name, c.about, tk(c.takes)); }
            }
            println!("--- in no plan:");
            for x in station::ALL.iter().filter(|x| !had.contains(&x.id)) { println!("@{}|{}|{:?}", x.id, x.name, x.sort); for c in x.options { println!("  {}|{}|{}|{}", c.id, c.name, c.about, tk(c.takes)); } }
        }
        "posts" => for (n, g) in [("METRO", &m), ("KURO", &k)] {
            println!("== {n}: {} posts, {} ways, {} switches, {} frames", g.posts.len(), g.ways.len(), g.nodes.len(), plan::frames((n == "KURO") as u8));
            for f in plan::floors((n == "KURO") as u8) { println!("{f} {}: {}", plan::floor_name(*f), g.posts.iter().filter(|p| p.floor == *f).map(|p| format!("{}[{}]", p.id, p.bay)).collect::<Vec<_>>().join(" ")); }
        },
        "ways" => for (n, g) in [("METRO", &m), ("KURO", &k)] {
            println!("== {n}");
            for w in &g.ways { let e = |e: End| match e { End::At(s) => g.posts[s as usize].id.to_string(), End::Node(s) => format!("({})", g.nodes[s as usize]) }; println!("{:<20} {:<6} {:>12} -> {:<12} {:>5.1} m {:>5.2} m/s cap {} floor {}", w.id, format!("{:?}", w.kind), e(w.from), e(w.to), w.um as f32 / 1e6, w.mm_s as f32 / 1e3, w.cap, w.floor); }
        },
        "count" => {
            let st = station::ALL.iter().filter(|x| x.sort == Sort::Station).count();
            let hd = station::ALL.iter().filter(|x| x.sort == Sort::Head).count();
            println!("stations {st}, heads {hd}, all {}", station::ALL.len());
            let o: usize = station::ALL.iter().filter(|x| x.sort == Sort::Station).map(|x| x.options.len()).sum();
            println!("options of stations {o}");
            for x in station::ALL { println!("{} {:?} options {} lines {}", x.id, x.sort, x.options.len(), station::lines(x.id).len()); }
            for g in [&m, &k] { let mut n = [0; 7]; for w in &g.ways { n[match w.kind { Kind::Rail => 0, Kind::Belt => 1, Kind::Cups => 2, Kind::Chute => 3, Kind::Lift => 4, Kind::Wire => 5, Kind::Line => 6 }] += 1; } println!("{n:?}"); }
        }
        _ => {}
    }
}
fn tk(t: u8) -> String {
    let mut v = vec![];
    for (b, n) in [(takes::BODY, "body"), (takes::TRUNK, "trunk"), (takes::HEAD, "head"), (takes::LIMB, "limb"), (takes::CUBE, "cube"), (takes::LOAD, "load"), (takes::NOTHING, "nothing")] { if t & b != 0 { v.push(n); } }
    v.join("+")
}
