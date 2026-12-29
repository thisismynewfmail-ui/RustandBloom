R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_core/src/life/mill/'
p=R+'routes.rs'; s=open(p).read()
a='''        let spots: Vec<[f32; 3]> = self.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().filter(|s| (s.at[1] - e[1]).abs() < 2.0).map(|s| s.at).collect();
        let at = if spots.is_empty() { e } else { let a = spots[r.below(spots.len())]; [a[0] + r.range(-0.8, 0.8), a[1], a[2] + r.range(-0.8, 0.8)] };
'''
assert a in s
s=s.replace(a,'''        // (in the shop itself, and where one stands: elsewhere on that floor there are wells, and whoever was put down beside one of those lay at the bottom of it)
        let own = self.the_house_there(l).map(|w| w.inverse());
        let (x0, z0, x1, z1) = self.works.mills.at(l).map_or((0, 0, 0, 0), |m| crate::civ::own::mill::numbers::house(m.house).store);
        let within = |p: &[f32; 3]| own.is_some_and(|q| { let p = q.transform_point3((*p).into()); p.x > x0 as f32 + 0.8 && p.x < x1 as f32 + 0.2 && p.z > z0 as f32 + 0.8 && p.z < z1 as f32 + 0.2 });
        let all: Vec<[f32; 3]> = self.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().filter(|s| (s.at[1] - e[1]).abs() < 2.0).map(|s| s.at).collect();
        let shop: Vec<[f32; 3]> = all.iter().copied().filter(within).collect();
        let spots = if shop.is_empty() { all } else { shop };
        let at = if spots.is_empty() { e } else { let a = spots[r.below(spots.len())]; [a[0] + r.range(-0.3, 0.3), a[1], a[2] + r.range(-0.3, 0.3)] };
''',1)
open(p,'w').write(s)
p=R+'bargain.rs'; s=open(p).read()
a='''            self.put_android(id, crate::droid::Berth::Free, beside);
        }'''
assert s.count(a)==1, s.count(a)
s=s.replace(a,'''            self.put_android(id, crate::droid::Berth::Free, beside);
            // (they were at the other end of the shop, and have been brought over the counter: now they are within reach)
            let _ = self.lift(PLAYER, id);
        }''',1)
open(p,'w').write(s)
