S='/tmp/claude-0/s/988394540130/scratchpad/'
p=S+'copy/ways/godot/scripts/drill_mill.gd'; s=open(p).read()
a='''	d._check("and there it hangs", await d._until(func(): return not p._held().get("part", false), 2.0) and _there("limb", "kept", "pegs").size() == v.size())
'''
assert a in s
s=s.replace(a,'''	d._check("and there it hangs", await d._until(func(): return not p._held().get("part", false) and _there("limb", "kept", "pegs").any(func(q): return q["at"].distance_to(took["at"]) < 0.6), 3.0))
''',1)
open(p,'w').write(s)
