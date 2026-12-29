func go() -> void:
	var c := GDScript.new()
	c.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/screens/src/drill_desks.gd")
	c.reload()
	var m = c.new(d)
	await m._come()
	for st in ["weigh", "store"]:
		var at: Vector3 = w.works_spot(w.works_house(0)["posts"].filter(func(x): return x["id"] == st)[0]["at"], false)
		w.player_at(w.settle(at + Vector3(0, 0.4, 0)))
		await d._until(w.player_ready, 30.0)
		for i in 10:
			await game.get_tree().process_frame
		print(st, " me ", w.works_spot(w.player_spot(), true))
		var v: Array = []
		for go in 30:
			v = w.faces(16.0)
			if v.size() > 0:
				break
			await game.get_tree().process_frame
		for f in v:
			var id := int(f["id"])
			var p: Dictionary = w.person(id)
			if w.works_spot(w.feet_of(id), true).y > -2.0:
				print("  ", f["name"], " | ", p.get("role"), " | ", f["doing"], " | ", w.works_spot(w.feet_of(id), true).snapped(Vector3.ONE * 0.1), " | ", w.verbs_for(id))
	print(game.hud.me["time"])
