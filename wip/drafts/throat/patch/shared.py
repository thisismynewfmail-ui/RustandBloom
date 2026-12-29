# puts the few lines into score.rs and rig.rs that machines built round a head cannot do without; says what it has done, and does nothing twice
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
 ('Driven(u8, u8)',
  "    /// As a thing falls.\n    Drop,\n}",
  "    /// As a thing falls.\n    Drop,\n    /// It gives up half way: stops there from so many hundredths of its time to so many, and is then driven through the rest by something stronger.\n    Driven(u8, u8),\n}"),
 ('Ease::Driven(a, b) =>',
  "            Ease::Drop => x * x,\n",
  "            Ease::Drop => x * x,\n            Ease::Driven(a, b) => { let (a, b) = (a.clamp(5, 80) as f32 / 100.0, b.clamp(6, 95) as f32 / 100.0); if x < a { soft(x / a) * 0.5 } else if x < b { 0.5 } else { 0.5 + 0.5 * Ease::Hit.at((x - b) / (1.0 - b)) } }\n"),
 ('Ease::Driven(30, 75)',
  "Ease::Notch(4), Ease::Drop] {",
  "Ease::Notch(4), Ease::Drop, Ease::Driven(30, 75)] {"),
 ('    alone: Vec<',
  "    bones: Vec<(Id, Dof, Track)>,\n",
  "    bones: Vec<(Id, Dof, Track)>,\n    /// parts and lamps that do nothing but what is written here, as long as it lasts\n    alone: Vec<Id>,\n    lone: Vec<usize>,\n"),
 ('alone: vec![], lone: vec![]',
  "dice: Dice::new(seed), bones: vec![],",
  "dice: Dice::new(seed), bones: vec![], alone: vec![], lone: vec![],"),
 ('pub fn mine(',
  "    /// How far it would be along or about that axis at that moment.\n",
  "    /// From here to the end this part does nothing but what is written for it: what the machine does with it by itself fades out as the score begins, and in again as it\n    /// ends. For whatever has a pose of its own that depends on how things are (lit or not, somebody in it or nobody), and would otherwise be moved twice.\n    pub fn mine(&mut self, b: Id) {\n        if !self.alone.contains(&b) { self.alone.push(b); }\n    }\n    /// The same for a lamp.\n    pub fn mine_lamp(&mut self, i: usize) {\n        if !self.lone.contains(&i) { self.lone.push(i); }\n    }\n    /// How far it would be along or about that axis at that moment.\n"),
 ('let hers = ',
  "    pub fn pose(&self, p: &mut Pose, t: f32) {\n",
  "    pub fn pose(&self, p: &mut Pose, t: f32) {\n        // (what is written for alone: the habit is laid aside, and comes back at the end)\n        let hers = { let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; s(t / 0.22).min(s((self.long - t) / 0.45)) };\n        let habit: Vec<(Vec3, Quat, Vec3)> = self.alone.iter().map(|b| { let i = *b as usize; (std::mem::take(&mut p.slide[i]), std::mem::take(&mut p.turn[i]), std::mem::replace(&mut p.grow[i], Vec3::ONE)) }).collect();\n        let lit: Vec<f32> = self.lone.iter().map(|i| p.lamp.get_mut(*i).map_or(1.0, |l| std::mem::replace(l, 1.0))).collect();\n"),
 ('for (b, (at, q, g)) in self.alone',
  "        for (i, a) in self.arms.iter().enumerate() {\n            if a.tip.len() < 2 && a.way.len() < 2 {\n",
  "        for (b, (at, q, g)) in self.alone.iter().zip(habit) {\n            let i = *b as usize;\n            (p.slide[i], p.turn[i], p.grow[i]) = (at.lerp(p.slide[i], hers), q.slerp(p.turn[i], hers), g.lerp(p.grow[i], hers));\n        }\n        for (i, was) in self.lone.iter().zip(lit) {\n            if let Some(l) = p.lamp.get_mut(*i) { *l = was + (*l - was) * hers; }\n        }\n        for (i, a) in self.arms.iter().enumerate() {\n            if a.tip.len() < 2 && a.way.len() < 2 {\n"),
 ('pub fn rests(&mut self',
  "    /// Back to where it hangs when it has nothing to do.\n",
  "    /// Where it is when this begins, and where [`Score::home`] takes it: a place on a part that the machine moves by itself, so that the hand is where the habit has left it.\n    pub fn rests(&mut self, arm: usize, at: Spot, way: Way) {\n        let a = &mut self.arms[arm];\n        a.tip[0].0.v = at;\n        a.way[0].v = way;\n    }\n    /// Back to where it hangs when it has nothing to do.\n"),
])
edit('rig.rs', [
 ('(what runs through it swells it)',
  "            bones[*link as usize] = Affine3A::from_mat3_translation(Mat3::from_cols(x, d, x.cross(d)), q);\n",
  "            // (what runs through it swells it)\n            let g = p.grow[*link as usize];\n            bones[*link as usize] = Affine3A::from_mat3_translation(Mat3::from_cols(x * g.x, d * g.y, x.cross(d) * g.z), q);\n"),
])
