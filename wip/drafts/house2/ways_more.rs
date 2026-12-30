impl Walk {
    /// Step by step, as those legs take it, from one place to the next: each a square, and how high one stands there.
    pub fn route(&self, legs: &Legs, from: (i32, f32, i32), to: (i32, f32, i32)) -> Option<Vec<(i32, f32, i32)>> {
        let h = |i: usize| self.v[i].height() - self.below as f32;
        let best = |p: (i32, f32, i32), far: i32| { let mut b: Option<(f32, (i32, i32, usize))> = None; for z in p.2 - far..=p.2 + far { for x in p.0 - far..=p.0 + far { for i in self.at(x, z) { if self.seen[i] { let d = ((x - p.0).pow(2) + (z - p.2).pow(2)) as f32 + 3.0 * (h(i) - p.1).powi(2); if (h(i) - p.1).abs() < 1.2 && b.is_none_or(|b| d < b.0) { b = Some((d, (x, z, i))); } } } } } b.map(|b| b.1) };
        let (a, b) = (best(from, 2)?, best(to, 3)?);
        let mut was: rustc_hash::FxHashMap<usize, (i32, i32, usize)> = Default::default(); let mut q = std::collections::VecDeque::from([a]); was.insert(a.2, a);
        while let Some((x, z, i)) = q.pop_front() { if i == b.2 { break; }
            let me = self.v[i]; let mut side = [false; 4];
            for d in 0..8 { let (dx, dz) = if d < 4 { DIR[d] } else { CORNERS[d - 4] };
                if d >= 4 && !(side[d - 4] && side[(d - 3) % 4]) || !me.lets_out(d, false) { continue; }
                for j in self.at(x + dx, z + dz) { if step(&me, &self.v[j], d, legs).is_none() { continue; }
                    if d < 4 && (self.v[j].height() - me.height()).abs() <= 0.62 { side[d] = true; }
                    if !was.contains_key(&j) { was.insert(j, (x, z, i)); q.push_back((x + dx, z + dz, j)); } } } }
        if !was.contains_key(&b.2) { return None; }
        let mut v = vec![b]; let mut c = b; while c.2 != a.2 { c = was[&c.2]; v.push(c); } v.reverse();
        Some(v.into_iter().map(|(x, z, i)| (x, h(i), z)).collect())
    }
}
impl Walk { pub fn spans(&self, x: i32, z: i32) -> Vec<(f32, bool)> { self.at(x, z).map(|i| (self.v[i].height() - self.below as f32, self.seen[i])).collect() } }
