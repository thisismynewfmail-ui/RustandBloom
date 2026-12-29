func go() -> void:
	var at: Vector3 = w.works_house(0)["posts"].filter(func(q): return q["id"] == "store")[0]["at"]
	print("shop at ", at)
	var seen := {}
	for spot: Vector3 in [Vector3(27, 1, 6), Vector3(29.5, 1, 9.0), Vector3(24.5, 1, 6.0)]:
		w.player_at(w.works_spot(spot, false) + Vector3(0, 0.1, 0))
		for go in 48:
			game.player.yaw = go * TAU / 24.0
			game.player.pitch = -0.1 if go < 24 else -0.5
			for i in 2:
				await game.get_tree().process_frame
			var a: Dictionary = w.aim(4.6)
			if a.get("kind", "") in ["prop", "person"] and not seen.has(a["name"]):
				seen[a["name"]] = [a["kind"], a["verbs"], snappedf(a.get("dist", 0), 0.1), a.get("hand", ""), a.get("sub", "")]
	for k in seen:
		print("  ", k, ": ", seen[k])
	print(game.hud.me.get("day"), " ", game.hud.me.get("date"), " ", game.hud.me["time"], " ", w.weather_text(w.player_spot()) if w.has_method("weather_text") else "")
