import sys
p=sys.argv[1]; s=open(p).read()
def one(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a)
    s=s.replace(a,b)
one("static var _fonts := {}\n","static var _fonts := {}\nstatic var noting := false\nstatic var noted := []\nstatic var cuts := []\n")
a="	c.draw_string(font(kind), _from(p, s, px, kind, align), s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)\n"
one(a,a+"	if noting:\n		noted.append([c, _from(p, s, px, kind, align), s, px, kind, col.a])\n")
a="	c.draw_string(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)\n"
one(a,a+"	if noting:\n		noted.append([c, q, s, px, kind, col.a])\n",3)
a="	var key := \"%s|%d|%s|%d\" % [s, px, kind, int(wide)]\n"
one(a,a+"	if noting:\n		cuts.append(s)\n")
open(p,'w').write(s)
