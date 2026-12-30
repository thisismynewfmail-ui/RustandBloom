S='/tmp/claude-0/s/988394540130/scratchpad/'
import shutil
f=S+'copy/giants/rust/crates/bloom_mill/src/station/tower.rs'
t=open(f).read()
def sub(x,y):
    global t
    assert t.count(x)==1,(t.count(x),x[:100]); t=t.replace(x,y)
sub('''        let at = |far: f32| Spot::limb(J::Chest, [o * (0.37 * k + far), -0.04 * k, -0.04]);''','''        let at = |far: f32| Spot::limb(J::Chest, [o * ((0.37 * k).max(0.34) + far), -0.04 * k, -0.04]);''')
sub('''        s.over(h, shoulder(o).off([o * 0.03, 0.05, 0.02]), 0.7, Ease::Soft, [o * 0.34, 0.06, 0.0]);''','''        // (whoever is small has them beside her: a hand is as long as her back)
        s.over(h, shoulder(o).off([o * (0.03 + (0.32 - 0.30 * k).max(0.0)), 0.05, 0.02]), 0.7, Ease::Soft, [o * 0.34, 0.06, 0.0]);''')
open(f,'w').write(t); shutil.copy(f,S+'mill/giants/work/rust/crates/bloom_mill/src/station/tower.rs'); print("small ones")
