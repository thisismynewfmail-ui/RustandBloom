func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("res://scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	w.garden(false)
	w.god(true)
	w.live(false, 1.0)
	for i in w.droids_carried():
		w.show_over(PackedInt64Array([i]))
	var q: Dictionary
	for o: Dictionary in w.heads_about(3):
		if o["make"] == "rack" and o["on"] and o["place"] == 0:
			q = o
			break
	print(q)
	await a._before(q)
	await a._still(q["prop"])
	print("those in it: ", a._one(q["prop"])["who"].map(func(h): return [h["id"], h["place"]]))
	var id: int = q["who"]
	w.droid_tweak(id, "mine", 1)
	print("lift: '", w.droid_lift(id), "' ", w.droid(id)["berth"])
	await a._through(q["prop"], id)
	await a._still(q["prop"])
	print("stow: '", w.droid_stow(id), "' ", w.droid(id)["berth"])
	await a._go(0.4)
	print("on the foot: ", await a._on_the_foot(q, "head rack"), " ", game.player.aimed["verbs"], " dist ", game.player.aimed["dist"])
	await a._nth(1)
	print("screen: ", game.screen.name if game.screen else "none", " told ", a._told(), " ", game.hud.notes.rows.map(func(r): return r["text"]).slice(-3))
	game.shut_all()
	for i in 6:
		await a._go(0.1)
		print("   ", a._one(q["prop"]).get("what", "-"), " ", a._one(q["prop"]).get("t", -1.0))
	print("lift out of the bag: '", w.droid_lift(id), "' ", w.droid(id)["berth"])
