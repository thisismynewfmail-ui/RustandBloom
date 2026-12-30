import sys
S='/tmp/claude-0/s/988394540130/scratchpad/'
f=S+('mill/giants/work' if sys.argv[1:]==['work'] else 'copy/giants')+'/rust/crates/bloom_mill/src/station/regulator.rs'
t=open(f).read()
def sub(x,y):
    global t
    assert t.count(x)==1,(t.count(x),x[:90]); t=t.replace(x,y)
sub('''    let at = Spot::limb(J::ShoulderR, [0.05, 0.09, 0.0]);
    s.point(h, Way::Dir(Vec3::new(-0.55, -0.8, 0.0)), 0.5);
    s.open(h, 0.35, 0.3, Ease::Soft);
    s.to(h, at.off([0.10, 0.34, 0.0]), 1.0, Ease::Stalk);
    s.to(h, at.off([0.0, 0.02, 0.0]), 0.4, Ease::Soft);''','''    // (from in front, for their arms are over their heads: and measured from the trunk, for a shoulder turns with its arm)
    let k = j.tall / 1.65;
    let at = Spot::limb(J::Chest, [0.235 * k, 0.15 * k, -0.07]);
    s.point(h, Way::Dir(Vec3::new(-0.12, -0.60, 0.79)), 0.5);
    s.open(h, 0.35, 0.3, Ease::Soft);
    s.to(h, at.off([0.14, 0.20, -0.42]), 1.0, Ease::Stalk);
    s.to(h, at, 0.4, Ease::Soft);''')
sub('''    s.to(h, at.off([0.10, 0.30, 0.0]), 0.5, Ease::Out);
    s.home(h, 1.4);''','''    s.to(h, at.off([0.16, 0.16, -0.45]), 0.5, Ease::Out);
    s.home(h, 1.4);''')
open(f,'w').write(t); print("fingers",f)
