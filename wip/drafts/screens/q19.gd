func go() -> void:
	var house: Dictionary = w.lot_near("recycling centre", 2)
	var room: Vector3 = w.works_spot(house["entry"], true)
	print("entry in its own room ", room, " world ", house["entry"])
	w.player_at(w.works_spot(Vector3(17.5, 1.1, 0.3), false))
	await d._until(w.player_ready, 60.0)
	for i in 5:
		await game.get_tree().process_frame
	print("me ", w.works_spot(w.player_spot(), true))
	for at in [Vector3(17.5, 1.3, 3), Vector3(17.5, 2.6, 3), Vector3(17.5, 3.6, 3), Vector3(16.5, 2.6, 3), Vector3(18.5, 2.6, 3), Vector3(19.5, 2.6, 3), Vector3(14.5, 2.6, 3), Vector3(20.5, 2.6, 3), Vector3(23.5, 2.6, 3)]:
		for i in 3:
			game.player.look_at_point(w.works_spot(at, false))
			await game.get_tree().process_frame
		var a: Dictionary = w.aim(4.6)
		print(at, ": ", a.get("kind"), " ", a.get("name"), " ", a.get("verbs"), " ", a.get("dist"), " ", a.get("cell", ""), " ", w.works_spot(a["at"], true) if a.has("at") and a["at"] is Vector3 else a.get("at", ""))
	print(w.aim(4.6).keys())
