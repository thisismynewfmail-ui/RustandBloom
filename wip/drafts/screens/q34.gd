func go() -> void:
	d._late = 300.0
	var c := GDScript.new()
	c.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/screens/src/drill_desks.gd")
	c.reload()
	var m = c.new(d)
	if not await m._come():
		return
	for q in w.works_house(int(m.black))["posts"]:
		if q["make"] == "":
			continue
		var k: Dictionary = w.works_desk(m.lot, q["id"])
		var t := Time.get_ticks_msec()
		var ok: bool = await m._before(q["id"])
		print("%-10s %-22s %s  aimed: %s, %.1f m; %d ms" % [q["id"], k["name"], "ok" if ok else "NOT", game.player.aimed.get("name", "nothing"), game.player.aimed.get("dist", 0.0), Time.get_ticks_msec() - t])
