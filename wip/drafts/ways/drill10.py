S='/tmp/claude-0/s/988394540130/scratchpad/'
p=S+'copy/ways/godot/scripts/drill_mill.gd'; s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1, (s.count(a), a[:110])
    s=s.replace(a,b,1)
sub('''		await _press("alt")
		if d._check("%s takes them out of it" % Prefs.hint("alt"), await d._until(func(): return p.bears() == q["id"], 2.0)):
			got = q["id"]
			break
''','''		await _press("alt")
		if await d._until(func(): return p.bears() == q["id"], 2.0):
			d._check("%s takes them out of it" % Prefs.hint("alt"), true)
			got = q["id"]
			break
		_said("they are not in one's hands: %s; one aims at %s, %.2f m; they are %s %.2f" % [_told(), p.aimed.get("name", "nothing"), p.aimed.get("dist", -1.0), _again(q["tok"]).get("where", "nowhere"), _again(q["tok"]).get("far", 0.0)])
''')
# the works in sight has to be the one that is meant
sub('''	elif w.works_there().is_empty():
		# (one has been somewhere else meanwhile)
		w.player_at(_house["entry"] + Vector3(0, 0.6, 0))
		d._check("one is back there", await d._until(func(): w.player_at(_house["entry"] + Vector3(0, 0.6, 0)); return not w.works_there().is_empty() and w.frame(0.0, game.player.cam.global_position) == 0, 400.0))
''','''	if not _is_it():
		# (one has been somewhere else meanwhile, or in another one)
		w.player_at(_house["entry"] + Vector3(0, 0.6, 0))
		d._check("one is there", await d._until(func(): w.player_at(_house["entry"] + Vector3(0, 0.6, 0)); return _is_it() and w.frame(0.0, game.player.cam.global_position) == 0, 400.0))
''')
sub('''## To a place in the house's own room (feet), and there until everything round it is there as well.
''','''## Is the works that is in sight the one that is meant? (`works_spot` goes by the one that is.)
func _is_it() -> bool:
	var v: Array = game.world.works_there()
	return not v.is_empty() and v[0]["town"] == _house["town"] and v[0]["house"] == _house["lot"]


## To a place in the house's own room (feet), and there until everything round it is there as well.
''')
open(p,'w').write(s)
s=s.replace("_mill_seams]","_mill_seams, _mill_live]",1)+'''

func _mill_live() -> void:
	await load("res://scripts/live.gd").run(d, game)
'''
open(S+'play_ways/godot/scripts/drill_mill.gd','w').write(s)
