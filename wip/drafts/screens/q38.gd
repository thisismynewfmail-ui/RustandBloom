func go() -> void:
	d._late = 150.0
	game.shut_all()
	var house: Dictionary = w.lot_near("recycling centre", 2)
	for x in [17.5, 18.2]:
		w.player_at(w.settle(w.works_spot(Vector3(x, 1.7, -2.5), false)))
		await d._until(w.player_ready, 60.0)
		for i in 6:
			await game.get_tree().process_frame
		print("x ", x, " from ", w.works_spot(w.player_spot(), true).snapped(Vector3.ONE * 0.01))
		d._key("forward", true)
		var o := ""
		var last := Vector3.INF
		for i in 60:
			var me: Vector3 = w.player_spot()
			game.player.look_at_point(w.works_spot(Vector3(x, 0, 4.0), false) * Vector3(1, 0, 1) + Vector3(0, me.y + 1.6, 0))
			await game.get_tree().process_frame
			var at: Vector3 = w.works_spot(w.player_spot(), true)
			if at.distance_to(last) > 0.12 or i % 15 == 14:
				last = at
				o += " (%.2f %.2f %.2f)" % [at.x, at.y, at.z]
		d._key("forward", false)
		print("  ", o)
		print("  ", game.player.move)
		var near := []
		await d._until(func(): near.assign(w.faces(3.0)); return near.size() > 0, 1.0)
		for f in near:
			print("     beside: ", f["name"], " ", f["id"], " ", f["doing"], " ", w.works_spot(w.feet_of(int(f["id"])), true))
