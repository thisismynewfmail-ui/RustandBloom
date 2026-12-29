p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/godot/scripts/drill_mill.gd'; s=open(p).read()
def sub(a,b):
    global s
    assert a in s, a[:90]
    s=s.replace(a,b,1)
sub("w.exhibits().size() > 1 and w.frame(0.0, game.player.cam.global_position) == 0, 200.0)):","w.exhibits().size() > 1 and w.frame(0.0, game.player.cam.global_position) == 0, 400.0)):")
# off the wall: as long as it takes
sub('''		w.player_at(w.works_spot(Vector3(own.x, -46.0, own.z + 2.2), false))
		if not await _on(q["tok"], q["id"], 1.5) or p.aimed.get("dist", 9.0) >= 3.2:
			continue
''','''		w.player_at(w.works_spot(Vector3(own.x, -46.0, own.z + 2.2), false))
		await d._wait(0.3)
		if not await _on(q["tok"], q["id"], 4.0) or p.aimed.get("dist", 9.0) >= 3.2:
			continue
''')
sub('''			var there: bool = await d._until(func(): return Array(w.works_store(lot)["things"]).any(func(t): return t["id"] == id and t["board"] == "cubes"), 60.0)
''','''			# (there may be others in the hall before them: a few minutes at a time)
			var there := false
			for i in 40:
				there = Array(w.works_store(lot)["things"]).any(func(t): return t["id"] == id and t["board"] == "cubes")
				if there:
					break
				w.sleep(0.05)
				await d._wait(0.3)
''')
open(p,'w').write(s)
