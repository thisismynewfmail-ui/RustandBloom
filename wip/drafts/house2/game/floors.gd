func own(at: Vector3) -> Vector3:
	return w.works_spot(at, true).snapped(Vector3.ONE * 0.1)

func go() -> void:
	for q in [["recycling centre", 2, "metro"], ["reclamation yard", 3, "kuro"]]:
		var h: Dictionary = w.lot_near(q[0], q[1])
		w.garden(false)
		w.god(true)
		var there := func() -> bool: var o: Vector3 = own(w.player_spot()); return w.exhibits().size() > 1 and o.x > -5.0 and o.x < 40.0 and o.z > -8.0 and o.z < 45.0
		for k in 900:
			w.player_at(h["entry"] + Vector3(0, 0.6, 0))
			for i in 4:
				await game.get_tree().process_frame
			if k > 40 and there.call() and w.frame(0.0, game.player.cam.global_position) == 0:
				break
		var v: Array = JSON.parse_string(FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/house2/game/floors_" + q[2] + ".json"))
		var fell := []
		var held := 0
		for c in v:
			w.player_at(w.works_spot(Vector3(c[0] + 0.5, c[1] + 0.25, c[2] + 0.5), false))
			for i in 7:
				await game.get_tree().process_frame
			if game.player.move.get("held", false):
				held += 1
				for k in 12:
					if game.player.move.get("held", false):
						await d._press("jump")
			var me: Vector3 = w.works_spot(w.player_spot(), true)
			if me.y < c[1] - 0.3:
				fell.append([c, own(w.player_spot())])
		print(q[0], ": ", v.size(), " squares on all floors, one falls at ", fell, "; taken along by a frame ", held, " times")
