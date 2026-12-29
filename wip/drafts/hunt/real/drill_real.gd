extends RefCounted
## `drill=real`: what the user says ends the game, over and over and in every order, with the mouse and the keys: heads out of whatever runs on one, and into it again; the showroom, bought and
## ordered; pages opened and shut as fast as it goes. `real=heads,shop,quick` which of it, `rounds=100` how often, `luck=1` which dice.
## After every round a line with what the engine holds.

var d: Node  # `drill.gd`
var game: Node
var out: RefCounted  # `drill_attended.gd`: getting about, and pointing at things
var made: RefCounted  # `drill_droids.gd`
var dice := RandomNumberGenerator.new()
var n := 0
var t0 := 0


func _init(drill: Node) -> void:
	d = drill
	game = drill.game
	out = preload("res://scripts/drill_attended.gd").new(drill)
	made = preload("res://scripts/drill_droids.gd").new(drill)
	dice.seed = int(game.args.get("luck", "1"))


func parts() -> Array[Callable]:
	return [_real]


func _real() -> void:
	t0 = Time.get_ticks_msec()
	var what := String(game.args.get("real", "heads,shop,quick")).split(",")
	var rounds := int(game.args.get("rounds", "100"))
	game.world.god(true)
	game.world.garden(false)
	out.beat = 0.05
	if game.args.has("cheap"):
		# (what only costs time, on a machine that has to draw without a card)
		for k: Array in [["finery", 0], ["shadows", 16.0], ["scale", 0.5], ["view", int(game.args.get("view", "2"))], ["folk", 40]]:
			Prefs.v[k[0]] = k[1]
		game.prefer()
	if game.args.has("smooth"):
		# (as for anybody who plays: dots, shadows and distance go when pictures come slowly, and come back)
		Prefs.quiet = false
		Prefs.v["smooth"] = true
	print("REAL %s, %d rounds, dice %d, on %s, sound %s, window %s, %s" % [what, rounds, dice.seed, RenderingServer.get_video_adapter_name(), AudioServer.get_driver_name(), game.get_window().size, DisplayServer.get_name()])
	_counts()
	if "shop" in what:
		await _shop(rounds)
		_counts()
	if "heads" in what:
		await _heads(rounds)
		_counts()
	if "quick" in what:
		await _quick(rounds)
	print("REAL done after %.0f s" % ((Time.get_ticks_msec() - t0) * 0.001))


func _say(s: String) -> void:
	print("%6.1f  %s" % [(Time.get_ticks_msec() - t0) * 0.001, s])


## What the engine holds just now: whatever only grows is not given back.
func _tells(s: String) -> void:
	n += 1
	var f := FileAccess.open("/proc/self/statm", FileAccess.READ)
	var rss := (f.get_line() if f else "").split(" ")
	if game.args.has("smooth"):
		_say("(%s; msaa %d, mode %d, scale %.2f)" % [game.smooth.word(), game.get_viewport().msaa_3d, game.get_viewport().scaling_3d_mode, game.get_viewport().scaling_3d_scale])
	_say("round %d %s | %d MB, objects %d, resources %d, nodes %d, orphans %d, video %.1f MB (textures %.1f, buffers %.1f), %d fps, frame %d" % [n, s, int(rss[1]) * 4 / 1024 if rss.size() > 1 else 0,
		Performance.get_monitor(Performance.OBJECT_COUNT), Performance.get_monitor(Performance.OBJECT_RESOURCE_COUNT), Performance.get_monitor(Performance.OBJECT_NODE_COUNT), Performance.get_monitor(Performance.OBJECT_ORPHAN_NODE_COUNT),
		Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED) / 1048576.0, Performance.get_monitor(Performance.RENDER_TEXTURE_MEM_USED) / 1048576.0, Performance.get_monitor(Performance.RENDER_BUFFER_MEM_USED) / 1048576.0,
		Performance.get_monitor(Performance.TIME_FPS), Engine.get_process_frames()])


## How many things have numbers of their own for their shader (there is room for 4,096 of them in the engine, and whoever comes after that has none), and how many are drawn at all.
func _counts() -> void:
	var todo: Array[Node] = [game.get_tree().root]
	var all := 0
	var own := {}
	var sum := 0
	while not todo.is_empty():
		var q: Node = todo.pop_back()
		if q is GeometryInstance3D:
			all += 1
			var v: Array = RenderingServer.instance_geometry_get_shader_parameter_list(q.get_instance())
			if v.size() > 0:
				sum += 1
				var m: Material = q.get_surface_override_material(0) if q is MeshInstance3D and q.mesh and q.get_surface_override_material_count() > 0 else null
				if m == null and q is MeshInstance3D and q.mesh and q.mesh.get_surface_count() > 0:
					m = q.mesh.surface_get_material(0)
				if m == null:
					m = q.material_override
				var k := String(m.shader.resource_path).get_file() if m is ShaderMaterial and m.shader else q.get_class()
				own[k] = own.get(k, 0) + 1
		todo.append_array(q.get_children(true))
	_say("%d things are drawn, %d of them with numbers of their own: %s" % [all, sum, own])


func _frames(k: int) -> void:
	for i in k:
		await game.get_tree().process_frame


## A moment, as somebody has it who is in a hurry, or is not.
func _moment() -> void:
	var k := dice.randf()
	if k < 0.3:
		await _frames(dice.randi_range(0, 3))
	elif k < 0.8:
		await d._wait(dice.randf_range(0.02, 0.4))
	else:
		await d._wait(dice.randf_range(0.4, 1.6))


## The key itself, down and up.
func _tap(k: Key) -> void:
	for down in [true, false]:
		var e := InputEventKey.new()
		e.physical_keycode = k
		e.keycode = k
		e.pressed = down
		Input.parse_input_event(e)
		if dice.randf() < 0.5:
			await game.get_tree().process_frame


## The middle of whatever is called that on the open window, and pressed there with the mouse. Does not wait until the window has come to rest.
func _hit(k: String, wait := 1.5) -> bool:
	if not await d._until(func(): return d._lit(k), wait):
		return false
	for h: Array in game.screen._hot:
		if h[1] == k and h[2].is_valid():
			await _mouse(h[0].get_center())
			return true
	return false


func _mouse(p: Vector2) -> void:
	var at: Vector2 = game.get_viewport().get_final_transform() * p
	Input.warp_mouse(at)
	var m := InputEventMouseMotion.new()
	m.position = at
	m.global_position = at
	m.relative = Vector2(3, 1)
	Input.parse_input_event(m)
	await _frames(dice.randi_range(1, 2))
	for down in [true, false]:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = down
		e.position = at
		e.global_position = at
		Input.parse_input_event(e)
		await game.get_tree().process_frame


# ------------------------------------------------------------- heads out of things, and into them

func _heads(rounds: int) -> void:
	var w: BloomWorld = game.world
	var c := int(game.args.get("culture", "2"))
	var all: Array = w.heads_about(c)
	var makes := String(game.args.get("make", "lamp,rack,signal,post,till,terminal,niche,fortune,bell,frame")).split(",")
	print("there are %d of them in %s" % [all.size(), all[0]["town"] if not all.is_empty() else "no town"])
	var k := 0
	while k < rounds:
		for make: String in makes:
			var v := all.filter(func(q): return q["make"] == make)
			if v.is_empty():
				continue
			v.sort_custom(func(a, b): return int(a["on"]) * 2 + int(a["place"] == 0) > int(b["on"]) * 2 + int(b["place"] == 0))
			var q: Dictionary = v[dice.randi() % mini(v.size(), 3)]
			var hour := 22.5 if make in ["lamp", "signal"] or dice.randf() < 0.3 else 11.0
			if absf(fposmod(d._hour() - hour + 12.0, 24.0) - 12.0) > 1.5:
				w.set_time(hour, 0.8)
			if not await out._before(q):
				_say("(one cannot get to a %s)" % make)
				continue
			w.live(true, 1.0)
			await _with_one(make, q, int(game.args.get("each", "6")))
			k += 1
			_tells("%s in %s at %s" % [make, q["town"], q["at"].snapped(Vector3.ONE)])
			if k >= rounds:
				break


## So many times out of it and in again, each time another way.
func _with_one(make: String, q: Dictionary, times: int) -> void:
	var w: BloomWorld = game.world
	var id := 0
	for o: Dictionary in w.heads_about(int(game.args.get("culture", "2"))):
		if o["prop"] == q["prop"] and o["place"] == q["place"]:
			id = o["who"]
	if id == 0:
		id = w.droid_make({"class": ["nandroid", "fembot", "basic", "labor", "misc"][dice.randi() % 5], "model": dice.randi() % 12, "grade": 4, "mine": true, "lose": "torso"}, w.player_spot() + Vector3(0, 0.3, 0))
		await d._until(func(): return w.head_of(id) != Vector3.ZERO, 12.0)
		var no: String = w.droid_lift(id)
		await _moment()
		if no != "" or not await _goes_in(make, q, id):
			_say("(nobody goes into the %s: %s)" % [make, no])
			game.shut_all()
			return
	w.droid_tweak(id, "mine", 1)
	for i in times:
		var how := dice.randi() % 4
		var ok := await _comes_out(id, how)
		if not ok:
			game.shut_all()
			await out._before(q)
			w.live(true, 1.0)
			ok = await _comes_out(id, 0)
		if not ok:
			_say("(it did not come out of the %s: %s)" % [make, w.droid(id).get("where", "?")])
			game.shut_all()
			return
		match dice.randi() % 6:
			0: # talked to between one's hands
				await _moment()
				await d._press("use")
				await _moment()
				await _tap(KEY_ESCAPE)
			1: # its page, and shut again
				await _moment()
				await d._press("other")
				await _moment()
				await _tap(KEY_ESCAPE)
			2: # into the bag, and out
				w.droid_stow(id)
				await _moment()
				w.droid_lift(id)
			3: # a few steps
				await d._press("forward" if dice.randf() < 0.3 else "back", dice.randf_range(0.1, 0.6))
			_: pass
		game.shut_all()
		if w.droid(id).get("berth", "") != "held":
			w.droid_lift(id)
		await _moment()
		if not await _goes_in(make, q, id):
			await out._before(q)
			w.live(true, 1.0)
			if not await _goes_in(make, q, id):
				_say("(it does not go into the %s again: %s, looking at %s)" % [make, w.droid(id).get("where", "?"), game.player.aimed.get("name", "nothing")])
				w.droid_down(id)
				return
		await _moment()


func _sees_foot(q: Dictionary, name: String) -> bool:
	return await out._on_the_foot(q, name)


func _goes_in(make: String, q: Dictionary, id: int) -> bool:
	var w: BloomWorld = game.world
	if not await _sees_foot(q, out.KINDS[make]):
		return false
	w.live(true, 1.0)
	await d._press("alt", dice.randf_range(0.03, 0.15))
	return await d._until(func(): return w.droid(id).get("berth", "") == "set", 2.0)


## Out of it: with the window one speaks in, or with the page about it, or at once.
func _comes_out(id: int, how: int) -> bool:
	var w: BloomWorld = game.world
	if not await out._on_the_face(id):
		return false
	w.live(true, 1.0)
	match how:
		0, 3:
			await d._press("use", dice.randf_range(0.02, 0.12))
			if not await d._until(d._shows.bind("meet"), 3.0):
				return false
			if how == 3:
				# (while it says something)
				var v: Array = game.screen._chips()
				if v.size() > 0:
					await _moment()
					var c: Dictionary = v[dice.randi() % v.size()]
					if game.screen != null:
						await _hit("c%d" % c["at"], 0.3)
				await _moment()
				if game.screen == null or not d._shows("meet"):
					# (it is about something now: once more)
					game.shut_all()
					await _moment()
					if w.droid(id).get("berth", "") == "held":
						return true
					if not await out._on_the_face(id):
						return false
					w.live(true, 1.0)
					await d._press("use")
					if not await d._until(d._shows.bind("meet"), 3.0):
						return false
			elif dice.randf() < 0.5:
				await _moment()
			if not await _hit("do_lift"):
				_say("(no PICK UP: %s, %s)" % [game.screen, w.droid(id).get("near", "?")])
				return false
		1:
			# (with nothing in the hand the right button opens the page about it)
			await d._press("alt", dice.randf_range(0.02, 0.12))
			if not await d._until(d._shows.bind("droid"), 3.0):
				return false
			if dice.randf() < 0.5:
				await _moment()
			if dice.randf() < 0.3:
				await _hit("t%d" % (dice.randi() % 5))
				await _moment()
			if not await _hit("lift"):
				return false
		2:
			var no: String = w.droid_lift(id)
			if no != "":
				_say("(%s)" % no)
				return false
	return await d._until(func(): return w.droid(id).get("berth", "") == "held", 2.0)


# ------------------------------------------------------------- the showroom

func _shop(rounds: int) -> void:
	var w: BloomWorld = game.world
	var l: Dictionary = await made._off_to(["android factory", "android works"])
	if l.is_empty():
		print("nobody makes androids here")
		return
	var lot := Vector2i(l["town"], l["lot"])
	print("the showroom of %s" % l.get("name", "?"))
	w.tweak(1, "coins", 900000.0)
	var mine := []
	for r in rounds:
		w.live(true, 1.0)
		if r % 25 == 0:
			await made._morning()
			w.tweak(1, "coins", 900000.0)
		game.open("showroom", {"lot": lot})
		var s: Screen = game.screen
		await _moment()
		# every offer of one page of it
		var tab := dice.randi_range(0, 5)
		await _hit("t%d" % tab, 1.0)
		for k in dice.randi_range(1, 8):
			if game.screen != s or s._those(s.tab).is_empty():
				break
			await _hit("o%d" % dice.randi_range(0, mini(s._those(s.tab).size(), 9) - 1), 0.4)
			if dice.randf() < 0.5:
				await _moment()
			if dice.randf() < 0.25 and not s.pick.is_empty() and not s.pick.has("id"):
				await _hit("coat%d" % (dice.randi() % 18), 0.4)
		var here: Array = s._those(0) if game.screen == s else []
		if game.screen == s:
			match dice.randi() % 5:
				0, 1:
					# one that is ready: it gets down, and its page opens by itself
					if not here.is_empty():
						await _hit("t0")
						await _hit("o%d" % (dice.randi() % mini(here.size(), 8)), 0.5)
						if s.pick.has("id"):
							var id := int(s.pick["id"])
							await _hit("buy", 0.5)
							if dice.randf() < 0.5:
								# (and Escape in the same moment)
								_tap(KEY_ESCAPE)
								if dice.randf() < 0.5:
									_tap(KEY_ESCAPE)
							if int(w.droid(id).get("owner", 0)) == 1:
								mine.append(id)
								_say("bought %s; open: %s" % [w.droid(id).get("name", "?"), game.screen])
							await _moment()
				2:
					# one that has yet to be made
					await _hit("t%d" % dice.randi_range(1, 5))
					await _hit("o%d" % dice.randi_range(0, 7), 0.5)
					await _hit("buy", 0.5)
					await _moment()
					if game.screen == s and dice.randf() < 0.5:
						await _hit("made0", 0.4)
						await _moment()
				3:
					# spoken to on its plinth, and looked over
					if not here.is_empty():
						await _hit("t0")
						await _hit("o%d" % (dice.randi() % mini(here.size(), 8)), 0.5)
						await _hit("ask" if dice.randf() < 0.5 else "over", 0.5)
						await _moment()
				_: await _tap(KEY_ESCAPE)
		await _moment()
		if dice.randf() < 0.6:
			while game.screen != null:
				await _tap(KEY_ESCAPE)
				await _frames(1)
		game.shut_all()
		# (whoever is one's own is sold again, and stands there with a ticket on)
		if mine.size() > 2 or r % 5 == 4:
			for id: int in mine:
				var b: Dictionary = w.droid_sell(id)
				if b.get("word", "") != "":
					w.tweak(id, "kill", 1.0)
			mine.clear()
		_tells("showroom")
	for id: int in mine:
		w.tweak(id, "kill", 1.0)


# ------------------------------------------------------------- as fast as it goes

func _quick(rounds: int) -> void:
	var w: BloomWorld = game.world
	await d._outside()
	var some := []
	for i in 4:
		some.append(await made._one({"class": ["nandroid", "fembot", "basic", "labor"][i], "model": i, "grade": 4, "mine": true, "lose": "torso" if i < 2 else ""}))
	for r in rounds:
		var id: int = some[dice.randi() % some.size()]
		var what: String = ["droid", "meet", "person", "droid", "meet", "bag", "pages"][dice.randi() % 7]
		for k in dice.randi_range(3, 12):
			match what:
				"meet": game.open("meet", {"id": id, "talk": true})
				"bag": game.open("bag", {})
				"pages": game.open("pages", {"page": "people"})
				_: game.open(what, {"id": id, "tab": dice.randi() % 5})
			await _frames(dice.randi_range(0, 4))
			if dice.randf() < 0.3:
				w.droid_lift(some[dice.randi() % 2])
			if dice.randf() < 0.3:
				w.droid_down(some[dice.randi() % 2])
			if dice.randf() < 0.7:
				await _tap(KEY_ESCAPE)
			else:
				game.shut_all()
			await _frames(dice.randi_range(0, 2))
		game.shut_all()
		for i in 2:
			w.droid_down(some[i])
		_tells("quick, %s" % what)
	for id: int in some:
		w.tweak(id, "kill", 1.0)
