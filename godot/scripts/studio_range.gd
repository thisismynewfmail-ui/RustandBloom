extends RefCounted
## A bit of open ground, a few people with weapons, and a camera beside them: for watching a fight without looking for
## one. `range="soldier/2/carbine/union soldier/6/shotgun/cinderlock" for=0.5,1.5,3,5`: who, of which people, with what,
## made by whom; they are set on each other in turn. `smite=3/0.6/-0.9/20` strikes the first of them with something: what,
## how high up, how far to their right, how hard. `keys=attack:0.2-1.1,alt:2-3` are one's own two hands meanwhile, and
## `close=1` stands one in front of the first of them.
##
## Whoever was put together is asked for by class, model and grade, and by what is not there of it: `range=nandroid/0/5
## smite=3/0.62/0/13 eye=3.4/1.3/30 for=0.1,0.6,1.5,4,8,9.5,12,20` is one touch of a baton, through the whole of it. Several blows,
## each at its own second: `smite=3/0.62/0/13@0,8/0.7/0.9/40@14`. `far=2` strikes the second of them, `tell=1` says how they are.

const MADE := ["basic", "fembot", "nandroid", "labor", "misc"]

static func run(game: Node, args: Dictionary) -> void:
	var world: BloomWorld = game.world
	var player: Node = game.player
	var here: Vector3 = world.player_spot()
	var ahead: Vector3 = (player.look_dir() * Vector3(1, 0, 1)).normalized()
	var side := ahead.cross(Vector3.UP)
	var folk := []
	game._blind(false)
	if args.has("bare"):
		game.hud.visible = false
	_run(game)
	var v := String(args["range"]).split(" ", false)
	var roles := BloomWorld.trades()
	var gap := float(args.get("gap", "7"))
	for i in v.size():
		var q := v[i].split("/")
		var at: Vector3 = world.settle(here + ahead * float(args.get("off", "6")) + side * (i - (v.size() - 1) * 0.5) * gap)
		if q[0] in MADE:
			var one := {"class": q[0], "model": q[1] if q.size() > 1 else "0", "grade": q[2] if q.size() > 2 else "5", "lose": q[3].replace("+", ",") if q.size() > 3 else "", "yaw": rad_to_deg(player.yaw) + 180.0 + float(args.get("turned", "0"))}
			var it: int = world.show_droid(one, at)
			print(it, ": ", world.person(it).get("name", "nobody"), ", ", v[i])
			folk.append(it)
			world.wait_here(it)
			continue
		var id: int = world.conjure({"role": q[0], "culture": int(q[1]) if q.size() > 1 else 2, "male": i % 2 == 1, "age": 32.0}, at)
		folk.append(id)
		if q.size() > 2 and q[2] != "none":
			print(id, ": ", world.arm_person(id, {"class": q[2], "maker": q[3] if q.size() > 3 else "", "grade": q[4] if q.size() > 4 else "2", "seed": str(i + 3), "story": q[5].replace("_", " ") if q.size() > 5 else ""}))
		world.wait_here(id)
	if args.has("mine"):
		# `mine=long/union/3` or `mine=///Three_Moons`: what one has in one's own hand
		var q := String(args["mine"]).split("/")
		print("mine: ", world.arm_person(1, {"class": q[0], "maker": q[1] if q.size() > 1 else "", "grade": q[2] if q.size() > 2 else "2", "seed": args.get("seed", "1"), "story": q[3].replace("_", " ") if q.size() > 3 else ""}))
		world.belt(0)
	await _wait(game, 0.6)
	if args.has("close"):
		world.wait_here(folk[0])
		var at: Vector3 = world.feet_of(folk[0])
		print("stood at %.1v, they are at %.1v" % [here, at])
		world.player_at(at - ahead * float(args["close"]))
		await _wait(game, 0.4)
		player.look_at_point(at + Vector3(0, float(args.get("aim", "1.2")), 0))
	if args.has("eye"):
		# `eye=3.5/1.5/40`: from outside, so far off, so high up, so far round to the right of facing them; `of=1` only the
		# second of them, and not the middle of them all
		var q := String(args["eye"]).split("/")
		var c := Camera3D.new()
		c.fov = float(args.get("fov", "50"))
		c.cull_mask = 1 | 2 | 4
		game.add_child(c)
		c.make_current()
		# (one's own arms, as one sees them oneself, are nobody else's business)
		player.third = 1
		_film(game, c, folk if not args.has("of") else [folk[int(args["of"])]], (-ahead).rotated(Vector3.UP, deg_to_rad(float(q[2]) if q.size() > 2 else 0.0)) * float(q[0]) + Vector3.UP * float(q[1]))
	_press(game, args)
	var fight: bool = not args.has("peace")
	if fight:
		for i in folk.size():
			if v[i].split("/").size() > 2 and not v[i].split("/")[0] in MADE:
				world.set_on(folk[i], folk[(i + 1) % folk.size()] if folk.size() > 1 else 1)
	var shots := []
	var t := 0.0
	# `smite=3/0.6/-0.9/20`: how, how high, how far to their right, how hard; and with `@2` at which second
	var ways := []
	for q in String(args.get("smite", "")).split(",", false):
		var w := q.get_slice("@", 0).split("/", false)
		ways.append([float(q.get_slice("@", 1)) if q.contains("@") else -1.0, w])
	var whom: int = folk[clampi(int(args.get("far", "1")) - 1, 0, folk.size() - 1)]
	var strike := func(w: PackedStringArray) -> void:
		world.smite(whom, int(w[0]), float(w[1]), float(w[2]), float(w[3]), side if w.size() < 5 else -ahead)
	# (nobody looks at what is in between, so it is not drawn either)
	game._blind(true)
	for s in String(args.get("for", "0.5,1.5,3.0")).split(","):
		while ways.size() > 0 and ways[0][0] >= 0.0 and ways[0][0] <= float(s):
			await _wait(game, ways[0][0] - t)
			t = maxf(t, ways[0][0])
			strike.call(ways.pop_front()[1])
		await _wait(game, float(s) - t)
		if ways.size() > 0 and ways[0][0] < 0.0:
			strike.call(ways.pop_front()[1])
		t = float(s)
		if args.has("tell"):
			for id in folk:
				print("%.2f s: %d %s" % [t, id, world.how_is(id)])
		game._blind(false)
		await RenderingServer.frame_post_draw
		await RenderingServer.frame_post_draw
		shots.append(game.get_viewport().get_texture().get_image())
		game._blind(true)
		_sheet(shots, args)
	print(roles.size(), " trades; done")


## The camera keeps up with them.
static func _film(game: Node, c: Camera3D, folk: Array, off: Vector3) -> void:
	while is_instance_valid(c):
		var mid := Vector3.ZERO
		for id in folk:
			mid += game.world.feet_of(id) / folk.size()
		c.look_at_from_position(mid + off, mid + Vector3.UP * 0.95)
		await game.get_tree().process_frame


static func _sheet(shots: Array, args: Dictionary) -> void:
	var w: int = shots[0].get_width()
	var h: int = shots[0].get_height()
	var cols := mini(shots.size(), int(args.get("cols", "3")))
	var sheet := Image.create(w * cols, h * ceili(shots.size() / float(cols)), false, shots[0].get_format())
	for i in shots.size():
		sheet.blit_rect(shots[i], Rect2i(0, 0, w, h), Vector2i((i % cols) * w, (i / cols) * h))
	sheet.save_png(args["shot"])


## Fingers on the buttons, when the clock says so.
static func _press(game: Node, args: Dictionary) -> void:
	for k in String(args.get("keys", "")).split(",", false):
		var q := k.split(":")
		var span := q[1].split("-")
		_hold(game, q[0], float(span[0]), float(span[1]))


static func _hold(game: Node, action: String, from: float, till: float) -> void:
	await _wait(game, from)
	Input.action_press(action)
	await _wait(game, till - from)
	Input.action_release(action)


## So many seconds, twenty pictures to each and a step of the simulation to every one (`SHOT_FPS=20`): on a slow machine
## it all takes longer, and nothing is missed.
static func _wait(game: Node, secs: float) -> void:
	for i in roundi(secs * 20.0):
		await game.get_tree().process_frame


static func _run(game: Node) -> void:
	while is_instance_valid(game) and game.is_inside_tree():
		await game.get_tree().process_frame
		game.world.live(false, 1.0)
		game.world.live_on(0.05)
