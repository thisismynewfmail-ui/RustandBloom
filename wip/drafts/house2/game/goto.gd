func own(at: Vector3) -> Vector3:
	return w.works_spot(at, true).snapped(Vector3.ONE * 0.1)

func go() -> void:
	var there := func() -> bool: var o: Vector3 = own(w.player_spot()); return w.exhibits().size() > 1 and o.x > -5.0 and o.x < 40.0 and o.z > -8.0 and o.z < 45.0
	var h: Dictionary = w.lot_near("recycling centre" if H == "metro" else "reclamation yard", 2 if H == "metro" else 3)
	w.garden(false)
	w.god(true)
	for k in 900:
		w.player_at(h["entry"] + Vector3(0, 0.6, 0))
		for i in 4:
			await game.get_tree().process_frame
		if k > 40 and there.call() and w.frame(0.0, game.player.cam.global_position) == 0:
			break
	print("before ", h["name"], " of ", h["place"], ", in its own room at ", own(w.player_spot()))
