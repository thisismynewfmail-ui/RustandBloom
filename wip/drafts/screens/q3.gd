const LOT := Vector2i(2, 40)
func go() -> void:
	var posts: Array = w.works_house(0)["posts"]
	for q: Dictionary in posts:
		if q["make"] == "":
			continue
		var k: Dictionary = w.works_desk(LOT, q["id"])
		if k.is_empty():
			print("NO DESK for ", q["id"])
			continue
		var at: Vector3 = k["stand"]
		w.player_at(at + Vector3(0, 0.05, 0))
		game.shut_all()
		await d._wait(0.5)
		# where the desk is: seek with the crosshair
		var own: Vector3 = w.works_spot(at, true)
		var feet: Vector3 = w.works_spot(w.player_spot(), true)
		var hits := {}
		for go in 36:
			game.player.yaw = go * TAU / 36.0
			for p: float in [-0.35, -0.6, -0.85]:
				game.player.pitch = p
				await d._wait(0.05)
				var a: Dictionary = game.player.aimed
				if a.get("kind", "") != "" and not a.get("verbs", PackedStringArray()).is_empty():
					var n := "%s [%s]" % [a["name"], ", ".join(a["verbs"])]
					if not hits.has(n):
						hits[n] = [snappedf(a["dist"], 0.1), snappedf(game.player.yaw, 0.1), p]
		print("%s: stand %s, feet %s: %s" % [q["id"], own.snapped(Vector3.ONE * 0.1), feet.snapped(Vector3.ONE * 0.1), hits])
