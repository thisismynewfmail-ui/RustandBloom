func go() -> void:
	var l1: Dictionary = w.lot_near("recycling centre", 2)
	print(l1)
	var l2: Dictionary = w.lot_near("reclamation yard", 3)
	print(l2)
	for h in 2:
		var p: Dictionary = w.works_house(h)
		print("house ", h, ": ", p["posts"].map(func(q): return "%s/%s f%d b%d %s" % [q["id"], q["make"], q["floor"], q["bay"], q["at"].round()]))
	print(w.player_spot(), " ", game.hud.me["time"], " me: ", w.person(1).get("name"), " coins ", game.hud.me.get("coins"))
	print(w.works_known(-1))
