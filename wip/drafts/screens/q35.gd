func go() -> void:
	d._late = 150.0
	print("screen ", game.screen.name if game.screen else "none", " aimed ", game.player.aimed.get("name"), " ", game.player.aimed.get("verbs"), " me ", w.works_spot(w.player_spot(), true), " busy ", game.busy())
	print("faces ", w.faces(4.0).map(func(f): return [f["name"], f["doing"]]))
	game.shut_all()
	await d._wait(0.3)
	var at: Vector3 = w.works_house(1)["posts"].filter(func(q): return q["id"] == "store")[0]["at"]
	print("store at ", at)
	for by: Vector2 in [Vector2(0, 0), Vector2(0, -2), Vector2(2.5, 1), Vector2(-2.5, -2), Vector2(2.5, -1)]:
		w.player_at(w.works_spot(Vector3(at.x + by.x, 1.0, at.z + by.y), false) + Vector3(0, 0.1, 0))
		await d._wait(0.2)
		await d._until(w.player_ready, 10.0)
		var o := ""
		for go in 12:
			game.player.yaw = go * TAU / 12.0
			game.player.pitch = -0.12
			await d._wait(0.15)
			var a: Dictionary = game.player.aimed
			if a.get("kind", "") == "prop":
				o += " | %s %s %.1f" % [a["name"], a["verbs"], a["dist"]]
			if "See what there is" in a.get("verbs", []):
				await d._press("use")
				for i in 10:
					await game.get_tree().process_frame
				o += " => %s" % (game.screen.name if game.screen else "nothing")
				game.shut_all()
		print(by, " me ", w.works_spot(w.player_spot(), true).snapped(Vector3.ONE * 0.1), o)
