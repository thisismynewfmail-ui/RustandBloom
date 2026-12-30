p='/tmp/claude-0/s/988394540130/scratchpad/copy/house/godot/shaders/smoke.gdshader'
t=open(p).read()
def edit(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a[:100]); t=t.replace(a,b)
edit('''and lies down over the town)
	float great = step(1.5, INSTANCE_CUSTOM.z), fire = INSTANCE_CUSTOM.z - great;
	float t = fract(INSTANCE_CUSTOM.x + clock * (0.10 + 0.05 * INSTANCE_CUSTOM.y) * mix(1.0, 0.30, great));
''','''and lies down over the town. Over two and a
	// half it is that of a great works: a hundred metres and more, slowly, and seen from the next village)
	float great = step(1.5, INSTANCE_CUSTOM.z), vast = step(2.5, INSTANCE_CUSTOM.z), fire = INSTANCE_CUSTOM.z - great - vast;
	float t = fract(INSTANCE_CUSTOM.x + clock * (0.10 + 0.05 * INSTANCE_CUSTOM.y) * mix(mix(1.0, 0.30, great), 0.11, vast));
''')
edit('* mix(1.0, 5.2, great);\n','* mix(mix(1.0, 5.2, great), 15.0, vast);\n')
edit('* mix(1.0, 3.6, great);\n','* mix(mix(1.0, 3.6, great), 17.0, vast);\n')
edit('wind * up * up * mix(0.035, 0.016, great) +','wind * up * up * mix(mix(0.035, 0.016, great), 0.0045, vast) +')
edit('* mix(0.22, 1.5, great) * t;','* mix(mix(0.22, 1.5, great), 7.0, vast) * t;')
open(p,'w').write(t)
print('done')
