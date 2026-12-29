# a part goes over from what the machine does with it by itself to what is written for it: when, and how long that takes
import sys
root = sys.argv[1]
def edit(path, pairs):
    p = root + '/src/' + path
    s = open(p).read(); was = s
    for mark, old, new in pairs:
        if mark in s: continue
        assert s.count(old) == 1, (path, mark, s.count(old))
        s = s.replace(old, new)
    if s != was: open(p, 'w').write(s); print('changed', path)
    else: print('nothing to do in', path)
edit('score.rs', [
 ('    alone: Vec<(Id, f32, f32)>,', "    alone: Vec<Id>,\n    lone: Vec<usize>,\n", "    alone: Vec<(Id, f32, f32)>,\n    lone: Vec<(usize, f32, f32)>,\n"),
 ('pub fn over_from(',
  "    pub fn mine(&mut self, b: Id) {\n        if !self.alone.contains(&b) { self.alone.push(b); }\n    }\n    /// The same for a lamp.\n    pub fn mine_lamp(&mut self, i: usize) {\n        if !self.lone.contains(&i) { self.lone.push(i); }\n    }\n",
  """    pub fn mine(&mut self, b: Id) {
        self.over_from(b, 0.0, 0.22);
    }
    /// The same from `t` on: within `long` it goes over from wherever the machine has it by itself to where it is written to be. (So a thing can be taken up from however it stood,
    /// though nobody here knows how that was.) Whoever says it twice is held to the first.
    pub fn over_from(&mut self, b: Id, t: f32, long: f32) {
        if !self.alone.iter().any(|a| a.0 == b) { self.alone.push((b, t, long.max(0.02))); }
    }
    /// The same for a lamp.
    pub fn mine_lamp(&mut self, i: usize) {
        self.lamp_from(i, 0.0, 0.22);
    }
    pub fn lamp_from(&mut self, i: usize, t: f32, long: f32) {
        if !self.lone.iter().any(|a| a.0 == i) { self.lone.push((i, t, long.max(0.02))); }
    }
"""),
 ('let hers = |t0: f32, up: f32|',
  "        let hers = { let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; s(t / 0.22).min(s((self.long - t) / 0.45)) };\n        let habit: Vec<(Vec3, Quat, Vec3)> = self.alone.iter().map(|b| { let i = *b as usize;",
  "        let hers = |t0: f32, up: f32| { let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; s((t - t0) / up).min(s((self.long - t) / 0.45)) };\n        let habit: Vec<(Vec3, Quat, Vec3)> = self.alone.iter().map(|b| { let i = b.0 as usize;"),
 ('self.lone.iter().map(|i| p.lamp.get_mut(i.0)',
  "self.lone.iter().map(|i| p.lamp.get_mut(*i)", "self.lone.iter().map(|i| p.lamp.get_mut(i.0)"),
 ('let (i, hers) = (b.0 as usize, hers(b.1, b.2));',
  "            let i = *b as usize;\n            (p.slide[i], p.turn[i], p.grow[i])", "            let (i, hers) = (b.0 as usize, hers(b.1, b.2));\n            (p.slide[i], p.turn[i], p.grow[i])"),
 ('*l = was + (*l - was) * hers(i.1, i.2)',
  "            if let Some(l) = p.lamp.get_mut(*i) { *l = was + (*l - was) * hers; }\n", "            if let Some(l) = p.lamp.get_mut(i.0) { *l = was + (*l - was) * hers(i.1, i.2); }\n"),
])
