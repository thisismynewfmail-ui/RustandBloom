R='/tmp/claude-0/s/988394540130/scratchpad/copy/giants/'
f="rust/crates/bloom_core/src/sound/great/place.rs"
t=open(R+f).read(); x='''        "points" | "control" => Desk,
'''
assert t.count(x)==1 and '"regulator"' not in t
open(R+f,"w").write(t.replace(x,x+'''        "regulator" | "tower" => Nave,
        "hat" => Wheels,
'''))
print("halls")
