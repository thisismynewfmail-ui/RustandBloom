# what is to go into my copy once the gate has answered
import shutil
import sys
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
N='/tmp/claude-0/s/988394540130/scratchpad/mill/house2/next/'
shutil.copy(N+'growth.rs', C+'rust/crates/bloom_mill/src/growth.rs')
shutil.copy(N+'mill_growth.rs', C+'rust/crates/bloom_godot/src/mill_growth.rs')
shutil.copy(N+'smoke.gdshader', C+'godot/shaders/smoke.gdshader')
def edit(p, pairs):
    s=open(C+p).read()
    for a,b in pairs:
        assert s.count(a)==1, (p, s.count(a), a[:80])
        s=s.replace(a,b)
    open(C+p,'w').write(s)
edit('rust/crates/bloom_godot/src/marks.rs', [("_ if bloom_core::civ::own::machina::unmakes(l.order.arch) => 1.0,","_ if bloom_core::civ::own::machina::unmakes(l.order.arch) => 2.0,"),
  ("            // (under a works there is a fire that never goes out)\n".replace('            ','                    ',1),"                    // (under a works there is a fire that never goes out; and its chimneys are another matter: `smoke.gdshader`)\n")])
edit('rust/crates/bloom_godot/src/works.rs', [("use crate::mill_growth::Grown;\n","use crate::mill_growth::{Fronts, Grown};\n"),
  ("pub struct Works {\n    houses: Vec<House>,\n","pub struct Works {\n    houses: Vec<House>,\n    /// what the fronts of all of them stand on that are in sight, whether they have anything to say or not\n    fronts: Fronts,\n"),
  ("    pub fn hear(&mut self, looks: Vec<Arc<Look>>, land: Option<&Land>) {\n","    pub fn hear(&mut self, looks: Vec<Arc<Look>>, land: Option<&Land>) {\n        self.fronts.hear(land, self.eye);\n"),
  ("        let Works { houses, hands, goods, said, clock, heard, hums, soon, jolts, writer, .. } = self;\n        let w = writer.get_or_insert_with(Writer::default);","        for h in &self.houses { self.fronts.has(h.lot, h.house, h.room); }\n        crate::laps::lap(\"works: fronts\", || self.fronts.show(floor, on, store));\n        let Works { houses, hands, goods, said, clock, heard, hums, soon, jolts, writer, .. } = self;\n        let w = writer.get_or_insert_with(Writer::default);")])
edit('rust/crates/bloom_core/src/civ/ways.rs', [("""    fn at(&self, x: i32, z: i32) -> std::ops::Range<usize> {
""","""    /// Everywhere somebody gets to, but not away from again: a hole they cannot climb out of. (Reckoned from the street backwards: whoever can step to somebody who gets out gets out.)
    #[cfg(test)]
    pub(super) fn traps(&self, legs: &Legs) -> Vec<(i32, i32, i32)> {
        let mut out = vec![false; self.v.len()];
        let mut open: Vec<(i32, i32, usize)> = (0..self.w).flat_map(|x| self.at(x, 0).map(move |i| (x, 0, i))).filter(|q| self.seen[q.2]).collect();
        open.iter().for_each(|q| out[q.2] = true);
        while let Some((x, z, i)) = open.pop() {
            if self.v[i].flags & CLIMB != 0 { for j in self.at(x, z) { if self.seen[j] && !out[j] && (self.v[j].y as i32 - self.v[i].y as i32).abs() == 1 { out[j] = true; open.push((x, z, j)); } } }
            for d in 0..8 {
                let (dx, dz) = if d < 4 { DIR[d] } else { CORNERS[d - 4] };
                let (a, b) = (x - dx, z - dz);
                for j in self.at(a, b) { if self.seen[j] && !out[j] && self.v[j].lets_out(d, false) && step(&self.v[j], &self.v[i], d, legs).is_some() { out[j] = true; open.push((a, b, j)); } }
            }
        }
        let mut v = vec![];
        for z in 0..self.d { for x in 0..self.w { for i in self.at(x, z) { if self.seen[i] && !out[i] { v.push((x, self.v[i].y as i32 - self.below, z)); } } } }
        v
    }
    fn at(&self, x: i32, z: i32) -> std::ops::Range<usize> {
""")])
edit('rust/crates/bloom_core/src/civ/own/mill.rs', [("""        k.soft(x, y.floor() as i32, z, st(if bar { IRON_WEEP } else { WIRE }, if y.fract() > 0.5 { shape::CEIL } else { shape::CARPET }));
    } }
""","""        k.soft(x, y.floor() as i32, z, st(if bar { IRON_WEEP } else { WIRE }, if y.fract() > 0.5 { shape::CEIL } else { shape::CARPET }));
        // (and where it is steep the netting goes down as well: nobody crawls in under it)
        for d in 0..4 {
            let to = f as f32 + 1.0 + up(x as f32 + 0.5 + DIR[d].0 as f32, z as f32 + 0.5 + DIR[d].1 as f32);
            let edge = !within(grow(r, 1), x + DIR[d].0, z + DIR[d].1);
            for a in (if edge { f + 1 } else { to.floor() as i32 })..y.floor() as i32 { k.soft(x, a, z, st(WIRE, shape::PLATE + d as u16)); }
        }
    } }
"""),("""        // it hangs from the slab by rods as thick as an arm""","""        // (what has fallen behind the machines there nobody has fetched out again: whoever falls on it gets up on to that, and out)
        let full = course::busy(h.number());
        for (r, f) in if h.kuro { [((14, 6, 14, 6), -41)] } else { [((1, 20, 4, 22), -40)] } { if f == *y { for z in r.1..=r.3 { for x in r.0..=r.2 { if !full.contains(&IVec3::new(x, y + 1, z)) { k.soft(x, y + 1, z, SLAG); } } } } }
        // it hangs from the slab by rods as thick as an arm"""),("""    /// No daylight comes down the shaft;""","""    /// And whoever has climbed over the rail, or let themselves down somewhere, gets out again: there is no hole without a way up, on whatever legs somebody has.
    #[test]
    fn whoever_has_got_in_somewhere_gets_out_again() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            let legs = Legs { tall: 1.7, swim: false, crawl: true, jump: true, arms: true, rungs: true, key: true, drop: 3.2, haul: 1.15, ..Default::default() };
            // (where a machine reaches by itself nobody stays, one way or the other)
            let v: Vec<_> = Walk::among(&p.c, &legs, course::solid(i as u8)).traps(&legs).into_iter().filter(|q| !course::busy(i as u8).contains(&IVec3::new(q.0, q.1, q.2))).collect();
            let n = v.len();
            for q in v.into_iter().step_by((n / 12).max(1)) { bad.push(format!("in {} nobody gets away from {q:?} ({n} such places)", name(h))); }
        }
        held(bad);
    }
    /// No daylight comes down the shaft;""")])
print("applied")
