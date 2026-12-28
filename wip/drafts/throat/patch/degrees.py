# whoever draws a machine with a head: after its habit, and before the score, what has just changed goes over by degrees
import sys
root = sys.argv[1]
p = f'{root}/examples/mill.rs'; s = open(p).read()
a = "        if let Some(s) = &self.score { s.pose(&mut p, t); }\n        p\n"
b = "        if let Some(s) = &self.score {\n            throat::by_degrees(&mut p, &self.rig, &self.spec, self.make, &now, s, &self.job);\n            s.pose(&mut p, t);\n        }\n        p\n"
if 'by_degrees' in s: print('nothing to do')
else:
    assert s.count(a) == 1; open(p, 'w').write(s.replace(a, b)); print('changed examples/mill.rs')
