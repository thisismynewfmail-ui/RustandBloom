extends RefCounted
## A scrap works in a real town, as it goes on, from places in its own room or before its machines. (On foot it is a long way down.)
## tools/shot.sh /abs/out.png 960x540 res://scenes/main.tscn -- shot=/abs/out.png play seed=5 culture=2 hour=14 tour at=undoer.a t=0,5,10 cols=3
## `at`, `to`, `yaw`, `far`, `walk`, `tune`, `list` and all of that as in `studio_works.gd`; `settle=20`: so many seconds it has gone on by then, with somebody looking on; `hud=1` with what one
## sees besides. `culture=2` is the municipal one, `culture=3` the black one; `of=` a town of that people wherever one began.
##
## `descent`: down through all of it on foot instead, for what that costs and sounds like (`studio_descent.gd`).
## `follow=front` goes along with one of them, from the counter to wherever their letter sends them: somebody of the town brings theirs in, now (`follow=last`: whoever was given up last; a number: whoever
## has that number). `pics=12` of them at the most, `gap=30` seconds between two on the Line; `long=1500` seconds it goes on at the most; `slow=1` in steps of a twentieth of a second all the way. What is
## seen on each is printed: when, where, and in the middle of what.
##
## Run it with `SHOT_FPS=20`: every frame is a twentieth of a second, however long it takes to draw, and the world goes on by hand, so much with every frame.

const Works := preload("res://scripts/studio_works.gd")
const STEP := 0.05


static func run(game: Node, a: Dictionary) -> void:
	var world: BloomWorld = game.world
	var l := {}
	for n in ["recycling centre", "reclamation yard"]:
		if l.is_empty():
			l = world.lot_near(n, int(a.get("of", a.get("culture", "-1"))))
	if l.is_empty():
		print("there is none")
		return
	print("\"%s\" in %s" % [l["name"], l["place"]])
	world.garden(false)
	world.god(true)
	world.live(false, 1.0)
	game.hud.visible = a.has("hud")
	var eye: Viewport = game.get_viewport()
	eye.disable_3d = true
	# ---- before its door, until it has been seen there; and until the ground under it is there
	var t0 := Time.get_ticks_msec()
	world.player_at(l["entry"] + Vector3(0, 0.6, 0))
	var n := 0
	while Time.get_ticks_msec() - t0 < int(a.get("wait", "240")) * 1000:
		world.player_at(l["entry"] + Vector3(0, 0.6, 0))
		if n % 4 == 0:
			world.live_on(STEP)
		await game.get_tree().process_frame
		n += 1
		if world.exhibits().size() > 1 and world.frame(0.0, game.player.cam.global_position) == 0:
			break
	if world.exhibits().size() < 2:
		print("nobody has seen anything of it")
		return
	if a.has("descent"):
		Works.tuned(world, String(a.get("tune", "")))
		await preload("res://scripts/studio_descent.gd").run(game, world, l, a)
		return
	var places := Works.places_of(world, a)
	print("one stands before it after %d ms" % (Time.get_ticks_msec() - t0))
	Works.tuned(world, String(a.get("tune", "")))
	# ---- so long it has gone on with somebody there
	var now := 0.0
	var long := float(a.get("settle", "20"))
	while now < long:
		_stand(game, places[0][0], places[0][1])
		world.live_on(STEP)
		await game.get_tree().process_frame
		now += STEP
	t0 = Time.get_ticks_msec()
	while Time.get_ticks_msec() - t0 < 90000 and (world.frame(0.0, game.player.cam.global_position) > 0 or world.cast_size().y > 0):
		_stand(game, places[0][0], places[0][1])
		await game.get_tree().process_frame
	print("%s, bodies %s" % [world.heads_ready(), world.cast_size()])
	if a.has("live"):
		# it goes on, and does what is written into a file (`studio_live.gd`)
		var step := func() -> void:
			world.live_on(STEP)
			await game.get_tree().process_frame
		RenderingServer.render_loop_enabled = false
		await preload("res://scripts/studio_live.gd").serve(game, world, a, func(from: Vector3, to: Vector3) -> void: _stand(game, from, to), step, Callable())
		return
	if a.has("follow"):
		await _follow(game, a, l, eye)
		return
	# ---- and now
	var times := Array(String(a.get("t", "0")).split(",")).map(func(s): return float(s))
	var pics := []
	now = 0.0
	world.laps()
	n = 0
	for i in times.size():
		eye.disable_3d = true
		while now < times[i] - 0.001:
			_stand(game, places[0][0] + places[0][2] * (now / maxf(times[-1], 0.01)), places[0][1])
			world.live_on(STEP)
			await game.get_tree().process_frame
			now += STEP
			n += 1
		for j in places.size():
			eye.disable_3d = false
			for k in 6:
				_stand(game, places[j][0] + places[j][2] * (now / maxf(times[-1], 0.01)), places[j][1])
				await game.get_tree().process_frame
			await RenderingServer.frame_post_draw
			pics.append(eye.get_texture().get_image())
	if a.has("cost"):
		for q in world.laps():
			if q[1] / maxf(n, 1) > 0.02:
				print("%s: %.3f ms a frame, the longest %.2f" % [q[0], q[1] / maxf(n, 1), q[2]])
	Works.sheet_of(pics, places.size(), int(a.get("cols", str(mini(3, pics.size()))))).save_png(a["shot"])


## One of them, from the counter on. A picture whenever something new is being done to them, one more in the middle of it, and now and then one on the way.
static func _follow(game: Node, a: Dictionary, l: Dictionary, eye: Viewport) -> void:
	var world: BloomWorld = game.world
	var lot := Vector2i(l["town"], l["lot"])
	var no := int(a["follow"]) if String(a["follow"]).is_valid_int() else 0
	if a["follow"] == "front":
		print("on the way there: ", world.works_bring(lot))
	var pics := []
	var most := int(a.get("pics", "12"))
	var gap := float(a.get("gap", "30"))
	var long := float(a.get("long", "1500"))
	var now := 0.0
	var since := 1e9
	var was := ""
	var due := []
	while pics.size() < most and now < long:
		var f: Dictionary = world.works_follow(lot, no)
		if f.is_empty() or (no != 0 and not f["there"]):
			print("%s %s" % [f.get("clock", ""), f.get("words", "there is nobody")])
			break
		# (whoever it is one goes along with from now on)
		if no == 0 and f["there"] and (a["follow"] != "front" or now > 20.0 or f["words"].contains("hall")):
			no = f["lot"]
			print("lot %d: %s" % [no, f["name"]])
		_stand(game, f["from"], f["to"])
		if f["at"] != was:
			was = f["at"]
			due = [now + 1.5]
			if was != "":
				var d: Dictionary = world.works_desk(lot, was)
				due = [now + 2.0, now + 0.45 * float(d.get("long", 20.0)), now + 0.8 * float(d.get("long", 20.0))]
		elif was == "" and since > gap and due.is_empty():
			due = [now]
		if not due.is_empty() and now >= due[0]:
			due.pop_front()
			since = 0.0
			eye.disable_3d = false
			for k in 6:
				_stand(game, f["from"], f["to"])
				await game.get_tree().process_frame
			await RenderingServer.frame_post_draw
			pics.append(eye.get_texture().get_image())
			eye.disable_3d = true
			var what := ""
			if was != "":
				var d: Dictionary = world.works_desk(lot, was)
				what = " \"%s\" %d of %d s; %s" % [d.get("option", ""), int(d.get("t", 0)), int(d.get("long", 0)), d.get("say", "")]
			print("%2d  %s  %s: %s%s" % [pics.size(), f["clock"], f["name"], f["words"], what])
		# (as long as nothing is about to be looked at it goes by half seconds)
		var step := STEP if a.has("slow") or (not due.is_empty() and due[0] - now < 1.6) else 0.5
		world.live_on(step)
		await game.get_tree().process_frame
		now += step
		since += step
	if pics.is_empty():
		print("nothing was to be seen")
		return
	Works.sheet_of(pics, 1, int(a.get("cols", "4"))).save_png(a["shot"])


## With one's eyes there, looking at that.
static func _stand(game: Node, from: Vector3, to: Vector3) -> void:
	var cam: Camera3D = game.player.cam
	game.world.player_at(from - Vector3.UP * clampf(cam.global_position.y - game.world.player_spot().y, 0.4, 2.2))
	game.player.look_at_point(to)
