func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("res://scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	w.garden(false)
	w.god(true)
	w.live(false, 1.0)
	w.set_time(12.0, 0.8)
	var all: Array = w.heads_about(3)
	for make in ["till", "terminal"]:
		var v := all.filter(func(q): return q["make"] == make and q["on"])
		for q: Dictionary in v.slice(0, 4):
			var got: bool = await a._before(q, 1.8)
			print("==== %s %d in %s, there: %s, %.2f o'clock" % [make, q["prop"], q["lot"], got, d._hour()])
			for k in 4:
				await a._go(12.0)
				var line := []
				for i in 90:
					var id: int = w.who_near(i)
					if id < 2:
						break
					var far: float = w.feet_of(id).distance_to(q["at"])
					if far > 15.0:
						continue
					var x: Dictionary = w.inner(id)
					if not x.has("plan") or String(x["status"]).contains("and has done for"):
						continue
					line.append("%s %.0fm [%s] <%s>" % [String(x["name"]).get_slice(" ", 0), far, String(x["status"]).left(46), " > ".join(Array(x["plan"]).slice(0, 5))])
				print("  %.2f %d: %s" % [d._hour(), line.size(), " | ".join(line.slice(0, 9))])
			print("  used: ", a._one(q["prop"]))
	var r: Dictionary = w.heads_ready()
	print("all: ", r.get("used", []))
