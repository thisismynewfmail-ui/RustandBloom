var m
var dir := "/tmp/claude-0/s/988394540130/scratchpad/mill/screens/pics/"
var n := 0


func shot(what: String, world := false) -> void:
	game.get_viewport().disable_3d = not world
	for i in (6 if world else 3):
		await game.get_tree().process_frame
	await RenderingServer.frame_post_draw
	n += 1
	game.get_viewport().get_texture().get_image().save_png("%s%02d_%s.png" % [dir, n, what])
	game.get_viewport().disable_3d = true
	print("picture ", n, " ", what, " at ", Time.get_ticks_msec() / 1000)


func desk(st: String, o: String) -> Screen:
	if not await m._before(st):
		return null
	var s: Screen = await m._opens("works_desk")
	if s == null:
		return null
	for go in 20:
		var r: Dictionary = w.works_try_out(m.lot, st, o)
		if not String(r["word"]).begins_with("It is at something"):
			break
		await d._wait(0.3)
	s._look()
	await d._click("lever:" + o)
	await d._wait(0.4)
	return s


func go() -> void:
	var c := GDScript.new()
	c.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/screens/src/drill_desks.gd")
	if c.reload() != OK:
		print("== the drill does not compile")
		return
	m = c.new(d)
	if not await m._come():
		return
	await m._nothing_on_me()
	m._rich(3000.0)
	# ---- the Intake
	await m._before("weigh")
	await shot("crosshair", true)
	var id: int = await m._mine({"grade": 3, "lose": "left_arm"})
	w.part_gain(w.part_new({"class": "nandroid", "model": 0, "seat": "left_arm", "grade": 4, "seed": 44})["lump"])
	w.gain("iron ingot", 3)
	var s: Screen = await m._with(id)
	if s:
		await d._click("howkeep")
		await d._wait(0.5)
		await shot("intake", true)
		await d._click("howtrade")
		await d._wait(0.3)
		await shot("intake_trade")
		await d._click("howsell")
		await d._click("tickoff")
		await d._click("sign")
		await d._wait(0.6)
		await shot("intake_signed")
	game.shut_all()
	# ---- the Store
	var one: int = await m._mine({"grade": 3, "lose": "left_arm"})
	await m._at_the_counter()
	game.open("works_store", {"lot": m.lot})
	await d._until(func(): return game.screen.age > 0.5, 3.0)
	s = game.screen
	await d._click("against0")
	await d._wait(0.4)
	await shot("store_parts", true)
	for b in ["heads", "metal", "clothes", "odds"]:
		await d._click("board" + b)
		await d._wait(0.4)
		await shot("store_" + b)
	game.shut_all()
	# ---- desks
	s = await desk("header", "ring")
	if s:
		await shot("desk_header", true)
		w.garden(true)
		await d._click("go")
		await d._until(func(): return s.d["state"] == "work", 3.0)
		w.garden(false)
		await d._wait(1.0)
		await shot("desk_header_at_work")
		w.works_try_out(m.lot, "header", "stuck")
		await d._until(func(): return s.d["state"] == "stuck", 3.0)
		await d._wait(0.4)
		await shot("desk_header_stuck")
		await d._click("jam0")
		await d._click("red")
		await d._wait(0.4)
		await shot("desk_header_struck")
		await d._click("red")
	game.shut_all()
	for q in [["interview", ""], ["cuber", ""], ["vault", ""], ["ladle", ""], ["copyist", ""], ["sorter", ""], ["magnet", ""]]:
		var k: Dictionary = w.works_desk(m.lot, q[0])
		if k.is_empty():
			continue
		s = await desk(q[0], k["levers"][0]["id"])
		if s:
			await shot("desk_" + q[0])
		else:
			print("no page of ", q[0], ": ", game.screen.name if game.screen else "nothing")
			if game.screen:
				await shot("desk_" + q[0])
		game.shut_all()
	# ---- the counting-house
	await m._before("tally")
	s = await m._opens("works_tally")
	if s:
		await shot("tally", true)
		var v: Array = await m._asked(s, "whose", "Ash")
		await d._click("found0")
		await d._wait(0.5)
		await shot("tally_found")
		await d._click("nine")
		await d._click("grounddear")
		await d._wait(0.3)
		await shot("tally_nine")
		await d._click("sign")
		await d._click("away")
		await d._click("books")
		await d._click("all")
		await d._wait(0.4)
		await shot("tally_stopped")
		await d._click("all")
	game.shut_all()
	# ---- the map, the handbook, and what one has on paper
	await d._press("map")
	await d._until(func(): return game.screen != null and game.screen.age > 0.8, 4.0)
	if game.screen and not (game.screen._below and game.screen._below.visible):
		await d._click("works")
	await d._wait(0.5)
	await shot("map")
	game.shut_all()
	game.open("help", {"page": 6})
	await d._wait(0.5)
	await shot("handbook")
	game.shut_all()
	for t in ["half of a ticket", "third copy of a form", "slip off a desk"]:
		if d._slot(t) >= 0:
			game.open("bag")
			await d._until(func(): return game.screen.age > 0.35, 3.0)
			await d._click("me/%d" % d._slot(t), 2)
			await d._until(func(): return game.screen != null and String(game.screen.name) == "pages" and game.screen.age > 0.5, 3.0)
			await shot("paper_" + t.replace(" ", "_"))
			game.shut_all()
	# ---- and in a small window, and in one that is not so wide
	for z in [Vector2i(800, 450), Vector2i(960, 720)]:
		game.get_window().size = z
		await d._wait(0.4)
		await m._before("weigh")
		s = await m._opens("works_intake")
		await d._wait(0.4)
		await shot("small_intake_%d" % z.x)
		game.shut_all()
		game.open("works_store", {"lot": m.lot, "board": "parts"})
		await d._wait(0.6)
		await shot("small_store_%d" % z.x)
		game.shut_all()
		s = await desk("header", "ring")
		await shot("small_desk_%d" % z.x)
		game.shut_all()
		await m._before("tally")
		s = await m._opens("works_tally")
		await d._wait(0.4)
		await shot("small_tally_%d" % z.x)
		game.shut_all()
	game.get_window().size = Vector2i(1280, 720)
