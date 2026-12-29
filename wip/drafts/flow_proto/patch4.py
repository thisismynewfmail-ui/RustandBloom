p='src/main.rs'
s=open(p).read()
def rep(a,b,n=1):
    global s
    assert a in s, a[:90]
    s=s.replace(a,b) if n==0 else s.replace(a,b,n)
rep("        let until = 2 * DAY;","        let until = std::env::var(\"SAME\").ok().and_then(|d| d.parse().ok()).unwrap_or(2) * DAY;")
rep("let mut t = 0; while t < until { t += 50; fine.run(t); }","let t1 = std::time::Instant::now(); let mut t = 0; while t < until { t += 50; fine.run(t); } println!(\"a step of 0.05 s costs {:.2} microseconds\", t1.elapsed().as_secs_f64() * 1e6 / (until / 50) as f64);")
rep("""println!("two days in steps""","""println!("{} days in steps""")
rep("""in the same place {}", fine.log""","""in the same place {}", until / DAY, fine.log""")
rep("""        let t0 = std::time::Instant::now();""","""        let cart = std::env::var("CART").ok().and_then(|d| d.parse().ok()).unwrap_or(cart);
        let t0 = std::time::Instant::now();""")
open(p,'w').write(s)
