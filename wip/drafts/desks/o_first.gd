func run(m) -> void:
	var p := "/tmp/claude-0/s/988394540130/scratchpad/mill/desks/pics/"
	var s = await m.page("works_desk", {"st": "header"})
	await m.shoot(p + "desk_c.png")
	s = await m.page("works_intake")
	await m.shoot(p + "intake_a.png")
	s = await m.page("works_store")
	await m.shoot(p + "store_a.png")
	s = await m.page("works_tally", {"no": 40712})
	await m.shoot(p + "tally_a.png")
	s._hot.clear()
	s.form = true
	s.grounds = "mistake"
	await m.wait(0.3)
	await m.shoot(p + "tally_b.png")
