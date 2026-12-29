func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("res://scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	w.garden(false)
	w.god(true)
	w.live(false, 1.0)
	var q: Dictionary
	for o: Dictionary in w.heads_about(2):
		if o["make"] == "heap" and o["on"]:
			q = o
			break
	print(q)
	await a._before(q)
	await a._still(q["prop"])
	var id: int = q["who"]
	w.droid_tweak(id, "mine", 1)
	for go in 3:
		print("at ", w.player_spot(), " heap ", a._one(q["prop"]).get("at"), " she ", w.head_of(id), " ", w.droid(id)["berth"], " ", a._one(q["prop"])["who"])
		var no: String = w.droid_lift(id)
		print("lift: '", no, "' ", w.droid(id)["berth"])
		for i in 12:
			await a._go(0.1)
			var o: Dictionary = a._one(q["prop"])
			print("   ", o.get("what", "-"), " ", o.get("t", -1.0), " of ", o.get("long", -1.0), " turn ", o.get("turn", -1))
		await a._still(q["prop"])
		if w.droid(id)["berth"] == "held":
			print("in again: ", await a._puts_in(q, id))
		await a._still(q["prop"])
		await a._before(q)
