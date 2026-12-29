func go() -> void:
	d._late = 150.0
	game.shut_all()
	for x in [14.2, 15.0, 16.0, 17.0, 17.5, 18.0, 18.5, 18.9, 19.5, 20.5, 22.0]:
		w.player_at(w.works_spot(Vector3(x, 1.1, 0.72), false))
		for i in 4:
			await game.get_tree().process_frame
		var a: Vector3 = w.works_spot(w.player_spot(), true)
		d._key("forward", true)
		for i in 14:
			var me: Vector3 = w.player_spot()
			game.player.look_at_point(w.works_spot(Vector3(x, 0, 4.0), false) * Vector3(1, 0, 1) + Vector3(0, me.y + 1.6, 0))
			await game.get_tree().process_frame
		d._key("forward", false)
		var b: Vector3 = w.works_spot(w.player_spot(), true)
		# and as high as it is: jumped, or crept
		w.player_at(w.works_spot(Vector3(x, 1.1, 1.35), false))
		for i in 4:
			await game.get_tree().process_frame
		var c: Vector3 = w.works_spot(w.player_spot(), true)
		d._key("back", true)
		for i in 14:
			var me: Vector3 = w.player_spot()
			game.player.look_at_point(w.works_spot(Vector3(x, 0, 4.0), false) * Vector3(1, 0, 1) + Vector3(0, me.y + 1.6, 0))
			await game.get_tree().process_frame
		d._key("back", false)
		var e: Vector3 = w.works_spot(w.player_spot(), true)
		print("x %.1f: in from %s to %s; out from %s to %s" % [x, a.snapped(Vector3.ONE * 0.01), b.snapped(Vector3.ONE * 0.01), c.snapped(Vector3.ONE * 0.01), e.snapped(Vector3.ONE * 0.01)])
