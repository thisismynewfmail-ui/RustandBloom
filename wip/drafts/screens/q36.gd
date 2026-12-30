func go() -> void:
	d._late = 150.0
	game.shut_all()
	var at: Vector3 = w.works_house(1)["posts"].filter(func(q): return q["id"] == "store")[0]["at"]
	for by: Vector2 in [Vector2(0, 0), Vector2(2.5, 1), Vector2(-2.5, -2)]:
		w.player_at(w.works_spot(Vector3(at.x + by.x, 1.0, at.z + by.y), false) + Vector3(0, 0.1, 0))
		await d._wait(0.2)
		await d._until(w.player_ready, 10.0)
		for go in 12:
			game.player.yaw = go * TAU / 12.0
			game.player.pitch = -0.12
			await d._wait(0.15)
			var a: Dictionary = w.aim(4.6)
			if "See what there is" in a.get("verbs", []):
				var i: int = Array(a["verbs"]).find("See what there is")
				var o: Dictionary = w.act(i)
				print(by, " ", go, " ", a["name"], " ", a["verbs"], " act ", i, " -> ", o)
				if o.size() > 0:
					game.outcome(o)
					for k in 8:
						await game.get_tree().process_frame
					print("     ", game.screen.name if game.screen else "nothing", " shut by itself: ", game.screen == null)
					game.shut_all()
