"""A sheet made without paint has none to draw on. usage: dry.py <root of the crate>"""
import sys
p = f"{sys.argv[1]}/src/kit.rs"
s = open(p).read()
a = """        let (o, a, d) = (v(at), v(along), v(down));
        self.lump([o, o + a, o + d, o + a + d]);
"""
b = """        if self.dry { return Cut { b: self, of: vec![] }; }
        let (o, a, d) = (v(at), v(along), v(down));
        self.lump([o, o + a, o + d, o + a + d]);
"""
if b in s: print("already in")
else:
    assert s.count(a) == 1
    open(p, "w").write(s.replace(a, b)); print("patched")
