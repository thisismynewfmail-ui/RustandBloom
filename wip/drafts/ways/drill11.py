S='/tmp/claude-0/s/988394540130/scratchpad/'
p=S+'copy/ways/godot/scripts/drill_mill.gd'; s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1, (s.count(a), a[:110])
    s=s.replace(a,b,1)
sub('''		await _press("alt")
		await d._wait(0.6)
		if p.bears() == q["id"]:
			return q["id"]
''','''		await _press("alt")
		if await d._until(func(): return p.bears() == q["id"], 3.0):
			return q["id"]
''')
sub('''		# (into the middle of the block: the crown of whoever is in it is its upper edge)
		await d._until(func(): _look(w.feet_of(who) + Vector3(0, 0.26, 0)); return int(p.aimed.get("id", 0)) == who, 3.0)
''','''		# (into the middle of the block, from whichever side the other one is not in the way)
		for go in 6:
			w.player_at(w.settle(w.feet_of(who) + Vector3(1.8, 0.3, 0.0).rotated(Vector3.UP, go * 1.05)))
			await d._wait(0.2)
			if await d._until(func(): _look(w.feet_of(who) + Vector3(0, 0.26, 0)); return int(p.aimed.get("id", 0)) == who and p.aimed.get("dist", 9.0) < 3.2, 1.0):
				break
''')
open(p,'w').write(s)
s=s.replace("_mill_seams]","_mill_seams, _mill_live]",1)+'''

func _mill_live() -> void:
	await load("res://scripts/live.gd").run(d, game)
'''
open(S+'play_ways/godot/scripts/drill_mill.gd','w').write(s)
