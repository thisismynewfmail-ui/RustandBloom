fn main() {
    for h in 0..2u8 { let g = bloom_mill::plan::graph(h, &|_| None); println!("house {h}: {} ways, {} stations", g.ways.len(), g.posts.len()); }
}
