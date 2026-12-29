func go() -> void:
	print("time ", w.me().get("time"), " hud ", game.hud.me.get("time"), " screen ", game.screen.name if game.screen else "none")
	var lot := Vector2i(w.lot_near("recycling centre", 2)["town"], w.lot_near("recycling centre", 2)["lot"])
	for q in game.world.droids_mine():
		print("  mine: ", q.get("name"), " ", q.get("where"), " ", q.get("id"))
	for t in ["Biscuit", "Franks"]:
		var id := 0
		for q in w.works_there():
			var c: Dictionary = w.works_card(lot, int(q["lot"])) if int(q["lot"]) > 0 else {}
			if c.get("name", "") == t:
				print("  there: ", t, " ", c.get("state"), " ", q)
	if game.screen and game.screen.name == "works_tally":
		print("  page: ", game.screen.page.get("name"), " ", game.screen.page.get("state"), " ", game.screen.page.get("next"))
		var who := int(game.screen.page.get("id", 0))
		var p: Dictionary = w.person(who)
		print("  ", w.droid(who).get("where"), " owner ", w.droid(who).get("owner"), " follows ", p.get("follows"), " feet ", w.works_spot(w.feet_of(who), true), " ", w.droid(who).get("body"))
