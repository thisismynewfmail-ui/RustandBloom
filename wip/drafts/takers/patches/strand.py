import sys
root = sys.argv[1]
p = root + '/src/arm.rs'; s = open(p).read()
if 'pub fn strand(' not in s:
    a = '''    /// A cable that is always tight.
    pub fn cable('''
    if a not in s: print('NOT FOUND: cable'); sys.exit(1)
    s = s.replace(a, '''    /// A hose, a wire, a nerve, of no more pieces than one says: for where there are many, or where one is only seen from afar. `way`: how stiff it is, how much it hangs, how much it
    /// trembles ([`Cord`]). `rings`: is it ribbed?
    #[allow(clippy::too_many_arguments)]
    pub fn strand(&mut self, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), long: f32, links: usize, r: f32, sides: usize, rings: bool, way: [f32; 3], m: Stuff) {
        let l = long / links.max(1) as f32;
        let one = self.cast(|k| {
            let ring = |y: f32, r: f32| Bench::round(Vec3::Y * y, Vec3::Y, r, sides);
            if rings { k.skin(&[ring(-l * 0.56, r * 0.76), ring(-l * 0.10, r), ring(l * 0.24, r), ring(l * 0.56, r * 0.76)], [false, false], m); } else { k.skin(&[ring(-l * 0.54, r), ring(l * 0.54, r)], [false, false], m); }
        });
        let links = (0..links.max(1)).map(|i| { let q = self.free_bone(format!("{name}.{i}")); self.on(q, |k| k.put(&one, Affine3A::IDENTITY)); q }).collect();
        self.joins.push(Join::Cord(Cord { links, a: (a.0, v(a.1), v(a.2)), b: (b.0, v(b.1), v(b.2)), long, stiff: way[0], hang: way[1], chain: false, live: way[2] }));
    }
''' + a, 1)
    open(p, 'w').write(s)
print('strand: in')
