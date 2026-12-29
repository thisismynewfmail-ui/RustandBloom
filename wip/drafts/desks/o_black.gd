func run(m) -> void:
	var p := "/tmp/claude-0/s/988394540130/scratchpad/mill/desks/pics/k_"
	var s = await m.page("works_desk", {"st": "header"})
	await m.shoot(p + "desk.png")
	s = await m.page("works_intake", {"how": "trade"})
	await m.shoot(p + "intake.png")
	s = await m.page("works_tally")
	await m.shoot(p + "tally.png")
	s = await m.page("works_store", {"board": "heads"})
	await m.shoot(p + "store.png")
