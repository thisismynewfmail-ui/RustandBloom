func go() -> void:
	var house: Dictionary = w.lot_near("recycling centre", 2)
	w.player_at(w.works_spot(Vector3(15.5, 1.1, 0.8), false))
	await d._until(w.player_ready, 60.0)
	for round in 6:
		var v: Array = []
		for go in 60:
			v = w.faces(5.0)
			if v.size() > 0:
				break
			await game.get_tree().process_frame
		for f in v:
			var id := int(f["id"])
			var at: Vector3 = w.works_spot(w.feet_of(id), true)
			if at.y > -1.0 and at.z < 2.2:
				print(round, "  ", id, " ", f["name"], " ", w.person(id).get("role"), " ", f["doing"], " ", at.snapped(Vector3.ONE * 0.01), " ", w.verbs_for(id), " follows ", w.person(id).get("follows"))
		await d._wait(3.0)
