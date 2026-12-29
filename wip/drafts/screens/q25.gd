func go() -> void:
	var house: Dictionary = w.lot_near("recycling centre", 2)
	w.player_at(house["entry"] + Vector3(0, 0.6, 0))
	await d._until(w.player_ready, 60.0)
	for round in 2:
		for z in [0.3, 0.45, 0.6, 0.75, 0.9, 1.05, 1.2]:
			var o := ""
			for x in [17.0, 17.1, 17.2, 17.3, 17.4, 17.5, 17.6, 17.7, 17.8, 17.9, 18.0]:
				w.player_at(w.works_spot(Vector3(x, 1.02, z), false))
				await game.get_tree().process_frame
				var me: Vector3 = w.works_spot(w.player_spot(), true)
				o += " %5.2f,%5.2f%s" % [me.x - x, me.z - z, "^" if me.y > 1.3 else " "]
			print("z ", z, o)
		for f in w.faces(6.0):
			print("  ", f["name"], " ", f["doing"], " ", w.works_spot(w.feet_of(int(f["id"])), true).snapped(Vector3.ONE * 0.01))
		await d._wait(5.0)
