import sys
S='/tmp/claude-0/s/988394540130/scratchpad/'
D=S+('mill/giants/work' if sys.argv[1:]==['work'] else 'copy/giants')+'/rust/crates/bloom_mill/src/station/'
def edit(f,subs):
    t=open(D+f).read()
    for x,y in subs:
        assert t.count(x)==1,(f,t.count(x),x[:110]); t=t.replace(x,y)
    open(D+f,"w").write(t)
edit("old.rs",[('''    match j.option {
        1 => is_tapped(&mut s, rig, j),''','''    // (behind the clay it is only seen through the cracks, unless she is tapped)
    if j.option != 1 { s.lamp(lamp_on(rig, "glow.mouth"), 0.0, 0.01, 0.05); }
    match j.option {
        1 => is_tapped(&mut s, rig, j),''')])
edit("tower.rs",[('.sign(F::Front, if tue { "TUESDAY" } else { "MONDAY" }, 3, d.ink);','.kept(F::Front, if tue { "TUESDAY" } else { "MONDAY" }, 3, d.ink);')])
print("laid in",D)
