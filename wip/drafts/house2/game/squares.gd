# every square of the street front, the hall, the lane and the shop: somebody is set down on it, and stands there, or falls
func own(at: Vector3) -> Vector3:
	return w.works_spot(at, true).snapped(Vector3.ONE * 0.1)

func go() -> void:
	for q in [["recycling centre", 2, 33, 13], ["reclamation yard", 3, 27, 13]]:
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
		print(q[0], " of ", h["place"], ": ", own(w.player_spot()))
		var fell := []
		var n := 0
		for z in q[3]:
			var line := ""
			for x in q[2]:
				w.player_at(w.works_spot(Vector3(x + 0.5, 1.4, z + 0.5), false))
				for i in 9:
					await game.get_tree().process_frame
				var me: Vector3 = w.works_spot(w.player_spot(), true)
				n += 1
				line += "." if absf(me.y - 1.0) < 0.6 else ("^" if me.y > 1.0 else "O")
				if me.y < 0.3:
					fell.append([x, z, snappedf(me.y, 0.1)])
			print("%02d %s" % [z, line])
		print(n, " squares, one falls at ", fell)
