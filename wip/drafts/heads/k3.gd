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
	for o: Dictionary in w.heads_about(3):
		if o["make"] == "heap":
			print(o["prop"], " ", o["place"], " at ", o["at"], " lot ", o["lot"], " who ", o["who"], " on ", o["on"])
			if o["who"] != 0:
				var r: Dictionary = w.droid(o["who"])
				print("     ", r.get("given"), " ", r.get("class"), " berth ", r.get("berth"), " whose ", r.get("whose"), " serves ", r.get("serves"), "  ", r.keys())
				await a._before(o)
				await a._go(2.0)
				print("     player ", w.player_spot(), " in it: ", a._one(o["prop"]).get("who", "nothing"), " head_of ", w.head_of(o["who"]), " feet ", w.feet_of(o["who"]))
				print("     person ", w.person(o["who"]).get("status"), " ", w.person(o["who"]).get("where", ""), " near ", w.who_near(0), w.who_near(1))
				print("     lift: ", w.droid_lift(o["who"]))
