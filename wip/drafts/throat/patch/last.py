# where a hand has been told to be last: for whoever wants it to start from there and come back
import sys
root = sys.argv[1]
p = root + '/src/score.rs'; s = open(p).read()
if 'pub fn told(' not in s:
    old = "    /// It goes there with its tool.\n    pub fn to(&mut self, h: &mut Hand, at: Spot, long: f32, e: Ease) {"
    assert s.count(old) == 1
    s = s.replace(old, "    /// Where it has been told to be last: for whoever wants it to come back there.\n    pub fn told(&self, h: &Hand) -> Spot {\n        self.arms[h.arm].tip.last().map_or(Spot::At(Vec3::ZERO), |k| k.0.v)\n    }\n" + old)
    open(p, 'w').write(s); print('changed score.rs')
s = open(p).read()
if 'pub fn rolled(' not in s:
    old = "    /// Back to where it hangs when it has nothing to do.\n    pub fn home("
    assert s.count(old) == 1
    s = s.replace(old, "    /// And how far round it holds its tool then.\n    pub fn rolled(&mut self, arm: usize, deg: f32) {\n        self.arms[arm].roll = Track(vec![Key { t: 0.0, v: deg, e: Ease::Line }]);\n    }\n" + old)
    open(p, 'w').write(s); print('changed score.rs')
