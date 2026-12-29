func go() -> void:
	w.garden(false)
	w.god(true)
	w.live(false, 1.0)
	var a = load("res://scripts/drill_attended.gd").new(d)
	a.parts()
	var all: Array = w.heads_about(2)
	for make in ["till"]:
		var v := all.filter(func(q): return q["make"] == make)
		v.sort_custom(func(x, y): return int(x["on"]) * 2 + int(x["place"] == 0) > int(y["on"]) * 2 + int(y["place"] == 0))
		print(await a._try(make, v[0], true))
	print("bad ", d.bad)
