# fourth piece: cords that wind round the backbones
import sys
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
def edit(p, pairs):
    s=open(C+p).read()
    for a,b,*n in pairs:
        n=n[0] if n else 1
        assert s.count(a)==n, (p, s.count(a), a[:90])
        s=s.replace(a,b)
    open(C+p,'w').write(s)
edit('rust/crates/bloom_mill/src/growth.rs', [
 ("let path: Vec<[f32; 3]> = (0..=5).map(|j| { let t = j as f32 / 5.0; let u = a * 0.9 + (t * 5.0 + i as f32).sin() * 0.16;","let path: Vec<[f32; 3]> = (0..=8).map(|j| { let t = j as f32 / 8.0; let u = a * 0.9 + (t * 5.0 + i as f32).sin() * (0.16 + 0.55 * c.deep);"),
])
print('applied 4')
