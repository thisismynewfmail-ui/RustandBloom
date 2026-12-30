func go() -> void:
	d._late = 150.0
	var l: Dictionary = w.lot_near("recycling centre", 2)
	print(l, " me ", w.player_spot(), " ready ", w.player_ready())
	var lot := Vector2i(l["town"], l["lot"])
	for i in 4:
		print("spot of nought ", w.works_spot(Vector3.ZERO, false), " desk ", w.works_desk(lot, "header").size(), " there ", w.works_there().size(), " known ", w.works_known(-1), " time ", w.me().get("time"))
		await d._wait(0.5)
	var k: Dictionary = w.lot_near("reclamation yard", 3)
	print(k, " ", w.works_desk(Vector2i(k["town"], k["lot"]), "header").size())
