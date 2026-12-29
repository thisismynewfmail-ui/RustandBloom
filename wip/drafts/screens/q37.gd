func go() -> void:
	d._late = 150.0
	var c := GDScript.new()
	c.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/screens/src/drill_desks.gd")
	c.reload()
	var m = c.new(d)
	if not await m._come():
		return
	var at: Vector3 = w.works_house(int(m.black))["posts"].filter(func(q): return q["id"] == "store")[0]["at"]
	for by: Vector2 in [Vector2(0, 0), Vector2(2.5, 1), Vector2(-2.5, -2)]:
		w.player_at(w.works_spot(Vector3(at.x + by.x, 1.0, at.z + by.y), false) + Vector3(0, 0.1, 0))
		await d._wait(0.2)
		await d._until(w.player_ready, 10.0)
		var tried := {}
		for go in 12:
			game.player.yaw = go * TAU / 12.0
			game.player.pitch = -0.12
			await d._wait(0.2)
			var a: Dictionary = game.player.aimed
			if "See what there is" in a.get("verbs", []) and not tried.has(a["name"]):
				tried[a["name"]] = true
				var i: int = Array(a["verbs"]).find("See what there is")
				var o := "%s %s %s: " % [by, a["name"], a["verbs"]]
				await d._press(["use", "other"][i])
				for k in 10:
					await game.get_tree().process_frame
					o += " %s" % (game.screen.name if game.screen else "-")
				print(o)
				game.shut_all()
				await d._wait(0.2)
