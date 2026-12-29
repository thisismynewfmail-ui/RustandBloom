func go() -> void:
	w.garden(false)
	w.god(true)
	w.live(false, 1.0)
	print("beat ", d.get_process_delta_time(), "  clock ", d._hour(), "  at ", w.player_spot())
	for c in [2, 3]:
		var t := Time.get_ticks_msec()
		var all: Array = w.heads_about(c)
		var n := {}
		for q: Dictionary in all:
			var k: Array = n.get(q["make"], [0, 0, 0, 0])
			k[0] += int(q["place"] == 0)
			k[1] += 1
			k[2] += int(q["who"] != 0)
			k[3] += int(q["on"])
			n[q["make"]] = k
		print("people ", c, ": ", all[0]["town"] if not all.is_empty() else "none", ", ", all.size(), " places, ", Time.get_ticks_msec() - t, " ms")
		for m: String in n:
			print("   %-9s %4d pieces, %4d places, %4d with somebody in, %4d awake" % [m, n[m][0], n[m][1], n[m][2], n[m][3]])
