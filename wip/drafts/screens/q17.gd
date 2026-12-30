func go() -> void:
	var house: Dictionary = w.lot_near("recycling centre", 2)
	w.player_at(house["entry"] + Vector3(0, 0.6, 0))
	await d._until(w.player_ready, 60.0)
	for x in [15.5, 16.5, 17.5, 18.5, 19.5, 24.5]:
		var o := ""
		for z in range(-12, 8):
			var p: Vector3 = w.works_spot(Vector3(x, 1.2, z * 0.25 + 0.125), false)
			o += " %.2f" % [w.works_spot(w.settle(p + Vector3(0, 0.9, 0)), true).y]
		print("x ", x, " from z -3 to 2: ", o)
	for z in [-0.6, -0.1, 0.3, 0.6, 0.9, 1.2]:
		w.player_at(w.works_spot(Vector3(17.5, 1.05, z), false))
		for i in 4:
			await game.get_tree().process_frame
		print("put at ", z, ", and stands at ", w.works_spot(w.player_spot(), true).snapped(Vector3.ONE * 0.01), " ", game.player.move)
