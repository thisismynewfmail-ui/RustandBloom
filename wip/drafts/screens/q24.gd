func go() -> void:
	var house: Dictionary = w.lot_near("recycling centre", 2)
	w.player_at(house["entry"] + Vector3(0, 0.6, 0))
	await d._until(w.player_ready, 60.0)
	for x in [14.5, 15.5, 16.5, 17.0, 17.5, 18.0, 18.5, 19.5, 20.5, 23.5]:
		var o := ""
		for z in [0.45, 0.6, 0.75, 0.9, 1.05, 1.2]:
			w.player_at(w.works_spot(Vector3(x, 1.02, z), false))
			for i in 2:
				await game.get_tree().process_frame
			var me: Vector3 = w.works_spot(w.player_spot(), true)
			o += "  %.2f->(%.2f %.2f %.2f)" % [z, me.x, me.y, me.z]
		print("x ", x, o)
