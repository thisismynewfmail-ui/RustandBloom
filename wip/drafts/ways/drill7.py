S='/tmp/claude-0/s/988394540130/scratchpad/'
p=S+'copy/ways/godot/scripts/drill_mill.gd'; s=open(p).read()
a='''		if not await _on(q["tok"], q["id"], 4.0) or p.aimed.get("dist", 9.0) >= 3.2:
			continue
'''
assert a in s
s=s.replace(a,'''		if not await _on(q["tok"], q["id"], 4.0) or p.aimed.get("dist", 9.0) >= 3.2:
			continue
		# (one that is awake, if there is any: the others have nothing to say)
		if not "awake" in p.aimed["sub"] and q != v.back():
			continue
''',1)
open(p,'w').write(s)
s=s.replace("_mill_seams]","_mill_seams, _mill_live]",1)+'''

func _mill_live() -> void:
	await load("res://scripts/live.gd").run(d, game)
'''
open(S+'play_ways/godot/scripts/drill_mill.gd','w').write(s)
