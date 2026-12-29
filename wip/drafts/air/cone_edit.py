# hands in hall.rs, draw.rs, fly.rs and the example together with the lines of the bridge that want them: in one go, so that nobody builds half of it
import shutil,sys
M='/tmp/claude-0/s/988394540130/scratchpad/mill/air/'; T='/home/user/RustandBloom/rust/crates/'
p=T+'bloom_godot/src/mill_air.rs'; s=open(p).read()
def rep(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:90]); s=s.replace(a,b)
rep("""/// A lamp that hangs in the hall: which way it shines, how far one sees of that, and how wide (the cosine of half its cone; -1 all round).
#[derive(Clone, Copy, Debug)]
pub struct Cone { pub at: Vec3, pub way: Vec3, pub hue: [f32; 3], pub power: f32, pub reach: f32, pub wide: f32 }
""","")
rep("use bloom_mill::hall::{Haze, Hearth};","pub use bloom_mill::hall::Cone;\nuse bloom_mill::hall::{Haze, Hearth};")
rep("const HALOES: usize = 40;","const HALOES: usize = 64;")
rep("""            let own = self.lamps.iter().map(|(_, at, hue, reach)| Cone { at: *at, way: Vec3::NEG_Y, hue: *hue, power: 0.45, reach: (reach * 0.45).min(2.6), wide: -1.0 });
            for l in hang.copied().chain(own).take(HALOES) {""","""            for l in self.lamps.iter().map(|(_, at, hue, reach)| Cone::small(*at, *hue, *reach)).chain(hang.copied()).take(HALOES) {""")
import re
H=open(M+'src/hall.rs').read()
hue=re.search(r'hue: \[([^\]]*)\], glow: ([\d.]+)',H); hue,glow=hue.group(1),hue.group(2)
G='/home/user/RustandBloom/godot/shaders/'
z=open(G+'mill_haze.gdshader').read(); q=open(G+'mill_pool.gdshader').read()
z=re.sub(r'(uniform vec4 air = vec4\([\d.]+, [\d.]+, )[\d.]+',lambda m:m.group(1)+glow,z); z=re.sub(r'(uniform vec3 hue = vec3\()[^)]*',lambda m:m.group(1)+hue,z)
old=re.search(r'vec3\(0\.0\d+, 0\.0\d+, 0\.00\d+\)',q); assert old,'pool'
q=q.replace(old.group(0),'vec3(%s)'%hue); n=re.search(r'\* [\d.]+ \* hearth_hi\.w',q); assert n,'pool glow'; q=q.replace(n.group(0),'* %s * hearth_hi.w'%glow)
a='along * k * k * exp(-to_metre'; assert z.count(a)==1; z=z.replace(a,'along * k * k * k * exp(-to_metre')
e=open(G+'hearth.gdshaderinc').read()
def rep2(a,b):
    global e
    assert e.count(a)==1,(e.count(a),a[:80]); e=e.replace(a,b)
rep2('''global uniform float works_clock;''','''global uniform vec4 hearth_shaft; // x, z of two corners: over the slab only whoever stands in the shaft sees the fires, and a few metres round it less and less
global uniform vec4 hearth_slab;  // x: how high that slab is
global uniform float works_clock;''')
rep2('''// The flood of a cell, as much of it''','''// They burn at the bottom of a house with floors: how much of them there is to be seen from here. (Only the game has that; a picture of one machine has no floors.)
float from_below(vec3 w) {
	if (w.y < hearth_slab.x) return 1.0;
	vec2 off = max(max(hearth_shaft.xy - w.xz, w.xz - hearth_shaft.zw), vec2(0.0));
	return 1.0 - smoothstep(0.0, 4.5, length(off));
}

// The flood of a cell, as much of it''')
rep2('''	much.x *= 1.0 - hearth_lo.w;
''','''	much *= from_below(w);
	much.x *= 1.0 - hearth_lo.w;
''')
rep2('''	return dot(s, vec4(1.0)) * polish * polish * 1.1''','''	return dot(s, vec4(from_below(w))) * polish * polish * 1.1''')
rep2('''	vec4 k = 1.0 - smoothstep(far * 0.25, far * 0.60, d);''','''	vec4 k = (1.0 - smoothstep(far * 0.25, far * 0.60, d)) * from_below(w);''')
rep('''    /// it gets thinner between these two heights''','''    /// the slab under which the fires burn, and the shaft in it (x, z of two corners): over it only whoever stands in the shaft, or near its edge, is lit by them
    pub slab: Option<(f32, [f32; 4])>,
    /// it gets thinner between these two heights''')
rep('''        let r = h.pit();
''','''        let (c, d) = (p(Vec3::new(h.sh.0 as f32, 0.0, h.sh.1 as f32)), p(Vec3::new(h.sh.2 as f32 + 1.0, 0.0, h.sh.3 as f32 + 1.0)));
        w.slab = h.decks.last().map(|f| (p(Vec3::Y * *f as f32).y, [c.x.min(d.x), c.z.min(d.z), c.x.max(d.x), c.z.max(d.z)]));
        let r = h.pit();
''')
rep('''v4(w.map_or(Vec3::ZERO, |w| w.hi), thick),
        ];''','''v4(w.map_or(Vec3::ZERO, |w| w.hi), thick),
            w.and_then(|w| w.slab).map_or(Vector4::ZERO, |s| Vector4::new(s.1[0], s.1[1], s.1[2], s.1[3])), Vector4::new(w.and_then(|w| w.slab).map_or(1e6, |s| s.0), 0.0, 0.0, 0.0),
        ];''')
rep('told: [Vector4; 8],','told: [Vector4; HEARTHS.len()],')
rep('self.told = [Vector4::new(f32::NAN, 0.0, 0.0, 0.0); 8];','self.told = [Vector4::new(f32::NAN, 0.0, 0.0, 0.0); HEARTHS.len()];')
rep('''pub const HEARTHS: [&str; 8] = ["hearth_a", "hearth_b", "hearth_c", "hearth_d", "hearth_far", "hearth_power", "hearth_lo", "hearth_hi"];''','''pub const HEARTHS: [&str; 10] = ["hearth_a", "hearth_b", "hearth_c", "hearth_d", "hearth_far", "hearth_power", "hearth_lo", "hearth_hi", "hearth_shaft", "hearth_slab"];''')
hp='/home/user/RustandBloom/rust/crates/bloom_godot/src/mill_hall.rs'; hs=open(hp).read()
a='fume: 1.0, thins: [0.0; 2],'; assert hs.count(a)==1; hs=hs.replace(a,'fume: 1.0, slab: None, thins: [0.0; 2],')
gp='/home/user/RustandBloom/godot/project.godot'; g=open(gp).read(); assert 'hearth_hi={' in g and 'hearth_shaft' not in g
i=g.index('works_clock={'); g=g[:i]+'hearth_shaft={\n"type": "vec4",\n"value": Vector4(0, 0, 0, 0)\n}\nhearth_slab={\n"type": "vec4",\n"value": Vector4(1000000, 0, 0, 0)\n}\n'+g[i:]
print(hue,glow)
if '--do' in sys.argv:
    open(G+'mill_haze.gdshader','w').write(z); open(G+'mill_pool.gdshader','w').write(q); open(G+'hearth.gdshaderinc','w').write(e); open(hp,'w').write(hs); open(gp,'w').write(g)
    for f in ['src/hall.rs','src/fly.rs','src/draw.rs','examples/air.rs']: shutil.copy(M+f, T+'bloom_mill/'+f)
    open(p,'w').write(s); print('handed in')
else: print('it would fit')
