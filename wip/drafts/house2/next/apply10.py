# tenth piece: lamps in the rooms down there that belong to no machine (mill/lamps.rs is closed: needs a pass)
import sys
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
def edit(p, pairs):
    s=open(C+p).read()
    for a,b,*n in pairs:
        n=n[0] if n else 1
        assert s.count(a)==n, (p, s.count(a), a[:110])
        s=s.replace(a,b)
    open(C+p,'w').write(s)
R='rust/crates/bloom_core/src/'
edit(R+'civ/own/mill/lamps.rs', [
 ("            let mut near: Vec<Vec3> = (-9..=9).flat_map(|a| (-9..=9).map(move |b| Vec3::new(p.x + a as f32 * 0.45, top, p.z + b as f32 * 0.45))).collect();\n            near.sort_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)));\n            let at = near.into_iter().find(|q| self.room(Fixture::Cage, *q));\n            if let Some(q) = at {","            if let Some(q) = self.by(Fixture::Cage, p.with_y(top)) {"),
 ("    /// Whoever works a lever, and whoever looks on, has some light at least:","""    /// As near as may be to a place under a ceiling where there is room for such a lamp.
    fn by(&self, is: Fixture, p: Vec3) -> Option<Vec3> {
        let mut near: Vec<Vec3> = (-9..=9).flat_map(|a| (-9..=9).map(move |b| p + Vec3::new(a as f32 * 0.45, 0.0, b as f32 * 0.45))).collect();
        near.sort_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)));
        near.into_iter().find(|q| self.room(is, *q))
    }
    /// The rooms where the staff see to themselves and to one another, and where heads are taken in and read to: a bulb over every bench.
    fn rooms(&mut self) {
        let k = self.h.kuro;
        let own = if k { Fixture::Carbide } else { Fixture::Shade };
        for (f, x, z, bulb, why) in ROOMS[k as usize] {
            let p = Vec3::new(*x, *f as f32 + 2.0, *z);
            let (make, is) = if *bulb { (Make::Bulb, own) } else { (Make::Stair, Fixture::Cage) };
            let Some(q) = self.ceiling(p).and_then(|top| self.by(is, p.with_y(top))) else { continue };
            self.thing(make, *f, "", is, Affine3A::from_translation(q), why);
        }
    }
    /// Whoever works a lever, and whoever looks on, has some light at least:"""),
 ("/// The whole list for one house, 0 the municipal one, 1 the black one.\n","""/// Where a lamp hangs in the rooms down there that belong to no machine ([`List::rooms`]): the floor, about where on it, is it a bulb over a bench, and why.
const ROOMS: [&[(i32, f32, f32, bool, &str)]; 2] = [
    &[
        (-7, 13.5, 32.5, true, "here the staff hang up their coats"), (-14, 13.5, 33.2, true, "here they mend one another"), (-14, 11.3, 33.2, true, "and here they look what is the matter with one of them"),
        (-21, 13.5, 33.0, true, "here heads are read to"),
    ],
    &[(-21, 14.5, 4.4, false, "the hatch where heads come in that come alone")],
];

/// The whole list for one house, 0 the municipal one, 1 the black one.
"""),
])
s=open(C+R+'civ/own/mill/lamps.rs').read()
i=s.index('BOTH[n as usize].get_or_init(|| { let (h, walls)'); j=s.index('\n',i); line=s[i:j]
print(line)
assert 'l.gloom();' in line
s=s[:i]+line.replace('l.gloom();','l.rooms(); l.gloom();')+s[j:]
open(C+R+'civ/own/mill/lamps.rs','w').write(s)
print('applied 10')
