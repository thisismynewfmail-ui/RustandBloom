func go() -> void:
	var lot := Vector2i(w.lot_near("recycling centre", 2)["town"], w.lot_near("recycling centre", 2)["lot"])
	for i in 4:
		var k: Dictionary = w.works_desk(lot, "receive")
		print("t ", w.me().get("t"), " state ", k.get("state"), " option ", k.get("option"), " t ", k.get("t"), " long ", k.get("long"), " words ", k.get("words"), " hands ", k.get("hands"), " struck ", k.get("struck"))
		await d._wait(1.0)
	print(game.screen.name if game.screen else "no page", " ", game.screen.d.get("state") if game.screen else "", " creative ", w.me().get("creative"))
