extends Node3D
## Photographs the world for review.
## godot --path godot res://scenes/view.tscn -- biome=meadow hour=9 out=/tmp/x.png

var args := {}


func num(k: String, d: float) -> float:
	return float(args.get(k, str(d)))


func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		var kv := a.split("=", true, 1)
		args[kv[0]] = kv[1] if kv.size() > 1 else "1"
	var w := BloomWorld.new()
	add_child(w)
	w.time_scale = 0.0
	w.budget_ms = 200.0
	var opts := {"seed": int(num("seed", 5)), "view": int(num("view", 6))}
	if not (args.has("place") or args.has("settled") or args.has("lot")):
		opts["wild"] = 1
	for k in ["exhibit", "first", "count", "tier", "vary", "wide", "empty"]:
		if args.has(k):
			opts[k] = int(num(k, 0))
	if args.has("only"):
		opts["only"] = args["only"]
	if args.has("beasts"):
		opts["beasts"] = 1
	w.open(opts)
	_air(w)
	var at := _spot(w)
	var cam := Camera3D.new()
	add_child(cam)
	cam.fov = num("fov", 75.0)
	cam.far = 9000.0
	cam.near = 0.05
	cam.position = at + Vector3(0, num("up", 2.0), 0)
	cam.rotation_degrees = Vector3(num("pitch", -6.0), num("yaw", 30.0), 0)
	cam.current = true
	w.face(-cam.global_basis.z)
	if args.has("exhibit"):
		_frame_exhibit(w, cam)
	if args.has("wheels"):
		_frame_wheels(w, cam)
	var t0 := Time.get_ticks_msec()
	RenderingServer.render_loop_enabled = false # nothing to look at until the ground exists
	var left := 1
	var calm := 0
	while calm < 3 and Time.get_ticks_msec() - t0 < 100000:
		left = w.frame(0.016, cam.position)
		calm = calm + 1 if left == 0 else 0
		await get_tree().process_frame
	print("streamed in %d ms, left %d, at %s, %s" % [Time.get_ticks_msec() - t0, left, at, w.weather_text(at)])
	RenderingServer.render_loop_enabled = true
	if args.has("folk"):
		await _folk(w, cam)
	if args.has("parade"):
		await _parade(w, cam, at)
	if args.has("beasts"):
		await _beasts(w, cam)
	# let particles and clouds take their places
	for i in 4:
		w.frame(1.3 if not (args.has("folk") or args.has("beasts") or args.has("parade")) else 0.001, cam.position)
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	print("%d draw calls, %d k primitives" % [
		RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME),
		RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000])
	if args.has("budget"):
		await _count(w)
	get_viewport().get_texture().get_image().save_png(args.get("out", "user://view.png"))
	if args.has("shots"):
		await _more(w, cam, at)
	if args.has("tour"):
		await _tour(w, cam)
	get_tree().quit()


## The hour, the season and the weather that the words ask for.
func _air(w: BloomWorld) -> void:
	if args.has("stay"):
		w.set_hour(num("hour", 10.0)) # only the light moves on
	else:
		w.set_time(num("hour", 10.0), num("season", 0.8))
	if not args.has("live"):
		w.pin_weather({"cloud": num("cloud", 0.35), "rain": num("rain", 0.0), "temp": num("temp", 14.0), "wind": num("wind", 5.0),
			"fog": num("fog", 0.0), "snow": num("snow", 0.0), "wet": num("wet", 0.0), "thunder": num("thunder", 0.0),
			"dust": num("dust", 0.0), "ash": num("ash", 0.0), "slow": 1 if args.has("slow") else 0})
	w.sky.shadow_distance(num("shadow", 150.0))
	w.sky.dress(int(num("finery", 2)))
	for t in String(args.get("tune", "")).split(",", false):
		w.sky.tune(t.get_slice(":", 0), float(t.get_slice(":", 1)))


## And the place.
func _spot(w: BloomWorld) -> Vector3:
	var at: Vector3
	if args.has("place"):
		# place=capital culture=1 dx=.. dz=..
		at = w.find_place(int(num("culture", 0)), args["place"]) + Vector3(num("dx", 0), 0, num("dz", 0))
	elif args.has("lot"):
		# lot=eel_house culture=3 settled dx=.. dz=..: the nearest of them, measured from the middle of it
		var l: Dictionary = w.lot_near(String(args["lot"]).replace("_", " "), int(num("culture", -1)))
		print("%s: %s" % [args["lot"], l])
		at = l.get("mid", Vector3.ZERO) + Vector3(num("dx", 0), 0, num("dz", 0))
	elif args.has("at"):
		var p := String(args["at"]).split(",")
		at = Vector3(float(p[0]), 0, float(p[1]))
		at.y = w.terrain.ground_height(at.x, at.z)
	elif args.has("sight"):
		at = w.terrain.find_sight(String(args["sight"]).replace("_", " ")) + Vector3(num("dx", 0), 0, num("dz", 0))
	else:
		at = w.terrain.find_biome(String(args.get("biome", "meadow")).replace("_", " "))
	return at


## Many pictures out of one world: `tour=<file>`, one line to a picture: its name, and then the same words
## as on the command line (those hold where a line says nothing). `go=8` lets eight seconds pass before the
## picture, and with `slow` the weather changes towards what the line says while they do, as it would in the game.
## `stay` leaves the camera and the people where the last picture had them.
func _tour(w: BloomWorld, cam: Camera3D) -> void:
	var base := args.duplicate()
	var dir := String(args.get("out", "user://view.png")).get_base_dir()
	for line in FileAccess.get_file_as_string(args["tour"]).split("\n", false):
		var words := line.strip_edges().split(" ", false)
		if words.is_empty() or words[0].begins_with("#"):
			continue
		args = base.duplicate()
		for i in range(1, words.size()):
			var kv := words[i].split("=", true, 1)
			args[kv[0]] = kv[1] if kv.size() > 1 else "1"
		_air(w)
		cam.fov = num("fov", 75.0)
		if args.has("stay"):
			pass
		elif args.has("exhibit"):
			_frame_exhibit(w, cam) # and the camera with it: `room=kitchen`, or `yaw`, `up`, `back` round the outside
		elif args.has("cam"):
			var c := String(args["cam"]).split_floats(",")
			cam.position = Vector3(c[0], c[1], c[2])
		else:
			var p := _spot(w)
			if args.has("hug"):
				p.y = maxf(w.terrain.ground_height(p.x, p.z), p.y)
			cam.position = p + Vector3(0, num("up", 2.0), 0)
		if not (args.has("stay") or args.has("exhibit")):
			cam.rotation_degrees = Vector3(num("pitch", -6.0), num("yaw", 30.0), 0)
		w.face(-cam.global_basis.z)
		RenderingServer.render_loop_enabled = false
		var calm := 0
		var t0 := Time.get_ticks_msec()
		while calm < 3 and Time.get_ticks_msec() - t0 < 60000:
			calm = calm + 1 if w.frame(0.0 if args.has("slow") else 0.016, cam.position) == 0 else 0
			await get_tree().process_frame
		if args.has("folk") and not args.has("stay"):
			await _folk(w, cam)
			RenderingServer.render_loop_enabled = false
		var herds := (args.has("parade") or args.has("beasts")) and not args.has("stay")
		if herds:
			if args.has("parade"):
				await _parade(w, cam, _spot(w))
			else:
				await _beasts(w, cam)
			RenderingServer.render_loop_enabled = false
		var go := num("go", 0.0 if herds else 5.2)
		while go > 0.0:
			w.frame(minf(go, 0.25), cam.position)
			go -= 0.25
		if args.has("bolt"):
			# bolt=dx,dz: lightning, just now
			var b := String(args["bolt"]).split_floats(",")
			w.sky.strike_at(Vector3(b[0], 0, b[1]))
		RenderingServer.render_loop_enabled = true
		for i in 3:
			w.frame(0.02, cam.position)
			await get_tree().process_frame
		if args.has("tone"):
			# try another way of bringing the light down to what a screen can show
			var e: Environment = w.sky.environment()
			e.tonemap_mode = int(num("tone", 3)) as Environment.ToneMapper
			e.tonemap_exposure *= num("expose", 1.0)
			e.tonemap_white = num("white", 7.0)
			await get_tree().process_frame
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png(dir.path_join(words[0] + ".png"))
		print("%s: %d ms, %s, eye %s, %d draw calls, %d k primitives" % [words[0], Time.get_ticks_msec() - t0, cam.position, w.sky.eye(),
			RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME), RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000])


## Several pictures of one place: `shots=<file>:dx,up,dz,yaw,pitch[,hour[,cloud,rain,temp,snow,wet,fog]];<file>:...`.
## The files go beside `out`, and the ground is only waited for once.
func _more(w: BloomWorld, cam: Camera3D, at: Vector3) -> void:
	var dir := String(args.get("out", "user://view.png")).get_base_dir()
	for s in String(args["shots"]).split(";", false):
		var kv := s.split(":")
		var v := kv[1].split_floats(",")
		if v.size() > 5:
			w.set_time(v[5], num("season", 0.8))
		if v.size() > 6:
			v.resize(12)
			w.pin_weather({"cloud": v[6], "rain": v[7], "temp": v[8], "wind": num("wind", 5.0), "snow": v[9], "wet": v[10], "fog": v[11], "thunder": 0.0})
		var p := at + Vector3(v[0], 0, v[2])
		if args.has("hug"):
			p.y = maxf(w.terrain.ground_height(p.x, p.z), p.y)
		cam.position = p + Vector3(0, v[1], 0)
		cam.rotation_degrees = Vector3(v[4], v[3], 0)
		w.face(-cam.global_basis.z)
		RenderingServer.render_loop_enabled = false
		var calm := 0
		var t0 := Time.get_ticks_msec()
		while calm < 3 and Time.get_ticks_msec() - t0 < 60000:
			calm = calm + 1 if w.frame(0.016, cam.position) == 0 else 0
			await get_tree().process_frame
		RenderingServer.render_loop_enabled = true
		for i in 4:
			w.frame(1.3, cam.position)
			await get_tree().process_frame
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png(dir.path_join(kv[0] + ".png"))


## `parade` stands one of each animal in rows before the camera: see `BloomWorld.parade` for the words that go with
## it (`names`, `first`, `count`, `doing`, `gait`, `age`, `sex`...), `dist`, `rise`, `swing`, `aim` for the camera, and
## `lamp=dx,dz` for a lantern on a post beside them.
func _parade(w: BloomWorld, cam: Camera3D, at: Vector3) -> void:
	var opts := {}
	for k: String in args:
		opts[k] = float(args[k]) if String(args[k]).is_valid_float() else args[k]
	var all: Array = w.parade(at, opts)
	var lo := Vector3.INF
	var hi := -Vector3.INF
	for v in all:
		lo = lo.min(v["at"])
		hi = hi.max(v["at"] + Vector3(0, v["tall"], 0))
	var mid := (lo + hi) * 0.5
	var a := deg_to_rad(num("swing", 0.0))
	var d := num("dist", maxf(hi.x - lo.x, 3.0) * 0.75 + (hi.z - lo.z) * 0.6)
	cam.position = mid + Vector3(sin(a) * d, num("rise", d * 0.3), cos(a) * d)
	cam.position.y = maxf(cam.position.y, w.terrain.ground_height(cam.position.x, cam.position.z) + 0.5)
	cam.look_at(mid + Vector3(0, num("aim", 0.0), 0))
	w.face(-cam.global_basis.z)
	if args.has("lamp"):
		# lamp=dx,dz from the middle of them: a lantern on a post
		var l := String(args["lamp"]).split_floats(",")
		var x := int(floor(mid.x + l[0]))
		var z := int(floor(mid.z + l[1]))
		var y := int(round(w.terrain.ground_height(x + 0.5, z + 0.5)))
		w.terrain.set_block(x, y, z, BloomWorld.block_id("oak log"))
		w.terrain.set_block(x, y + 1, z, BloomWorld.block_id("lantern"))
	RenderingServer.render_loop_enabled = false
	for i in 600:
		w.frame(1.0 / 60.0, cam.position)
		await get_tree().process_frame
		if w.herd_size().y == 0 and i > int(num("frames", 90)):
			break
	RenderingServer.render_loop_enabled = true
	print("%d of them, %s hides wet" % [all.size(), w.herd_size().y])


## Animals in their own country, with nobody else in the world: `beasts=<seconds to let them live first>`, `beast=<name>` to
## stand before the nearest of a kind (`off`, `orbit`, `lift`, `aim`), `act=<part of what it is doing>` to choose among them,
## `herd=<name>` to look over the most of them that stand together.
func _beasts(w: BloomWorld, cam: Camera3D) -> void:
	w.face(-cam.global_basis.z)
	RenderingServer.render_loop_enabled = false
	w.rehearse(cam.position, num("beasts", 20.0))
	var all: Array = w.beasts()
	all.sort_custom(func(a, b): return a["at"].distance_to(cam.position) < b["at"].distance_to(cam.position))
	var names := {}
	for b in all:
		names[b["name"]] = names.get(b["name"], 0) + 1
	print("about: ", names)
	var pick := {}
	if args.has("beast"):
		# (several names between commas: whichever of them is here, the first first)
		for k in String(args["beast"]).replace("_", " ").split(","):
			for b in all:
				if pick.is_empty() and b["name"] == k and (not args.has("act") or String(args["act"]).to_lower() in String(b["doing"]).to_lower()) and b["age"] > 0.9:
					pick = b
		if pick.is_empty():
			print("there is no %s here" % args["beast"])
		else:
			print("%s, %s [%s] at %s" % [pick["name"], pick["doing"], pick["urge"], pick["at"]])
	if args.has("herd"):
		_overlook(w, cam, all)
	# the ground where they are has to be there, and their hides dry
	var way := Vector2(deg_to_rad(num("orbit", 40.0)), num("lift", 0.25))
	for i in 900:
		if i % 3 == 0:
			w.rehearse(cam.position, 0.05)
		if pick.size() > 0:
			for b in w.beasts():
				if b["id"] == pick["id"]:
					var d := num("off", 1.6) * maxf(b["long"], b["tall"]) + 0.4
					var eye: Vector3 = b["at"] + Vector3(0, b["tall"] * num("eye", 0.55), 0)
					if i < 40:
						way = _clear_way(w, eye, b["yaw"], d)
					var a: float = b["yaw"] + way.x
					cam.position = eye + Vector3(-sin(a) * d, way.y * d, -cos(a) * d)
					cam.position.y = maxf(cam.position.y, w.terrain.ground_height(cam.position.x, cam.position.z) + 0.4)
					cam.look_at(eye + Vector3(0, num("aim", 0.0), 0))
					w.face(-cam.global_basis.z)
		var left: int = w.frame(0.05 / 3.0, cam.position)
		await get_tree().process_frame
		if i > 60 and w.herd_size().y == 0 and left == 0:
			break
	# and what it costs to draw them, once everything is there
	w.herd_cost()
	for i in 60:
		w.frame(1.0 / 60.0, cam.position)
		await get_tree().process_frame
	RenderingServer.render_loop_enabled = true
	var ms: Vector2 = w.herd_cost()
	print("%s drawn, still wet %s; a frame of them takes %.2f ms, %.2f at worst" % [w.herd_size().x, w.herd_size().y, ms.x, ms.y])


## `herd=<name>`: the most of a kind that stand together, seen from a little way off and above (`off`, `lift`).
func _overlook(w: BloomWorld, cam: Camera3D, all: Array) -> void:
	var best := []
	for k in String(args["herd"]).replace("_", " ").split(","):
		if best.size() > 1:
			break
		for a in all:
			if a["name"] != k:
				continue
			var by: Array = all.filter(func(b): return b["name"] == k and b["at"].distance_to(a["at"]) < 22.0)
			if by.size() > best.size():
				best = by
	if best.is_empty():
		print("there is no %s here" % args["herd"])
		return
	var mid := Vector3.ZERO
	for b in best:
		mid += b["at"]
	mid /= best.size()
	var wide := 2.0
	for b in best:
		wide = maxf(wide, b["at"].distance_to(mid) + b["long"])
	var d := num("off", 1.5) * wide + 2.0
	var eye := mid + Vector3(0, num("eye", 1.0), 0)
	var way := _clear_way(w, eye, 0.0, d)
	cam.position = eye + Vector3(-sin(way.x) * d, way.y * d, -cos(way.x) * d)
	cam.position.y = maxf(cam.position.y, w.terrain.ground_height(cam.position.x, cam.position.z) + 0.6)
	cam.look_at(mid + Vector3(0, num("aim", 0.4), 0))
	w.face(-cam.global_basis.z)
	print("%d %s round %s" % [best.size(), best[0]["name"], mid])


## From which side something can be seen with nothing in between: round it by so much, and so steep.
func _clear_way(w: BloomWorld, eye: Vector3, yaw: float, d: float) -> Vector2:
	for lift: float in [num("lift", 0.25), 0.4, 0.6, 0.9]:
		for turn: float in [num("orbit", 40.0), -num("orbit", 40.0), 75.0, -75.0, 110.0, -110.0, 20.0, 150.0, -150.0]:
			var a := yaw + deg_to_rad(turn)
			var by := Vector3(-sin(a) * d, lift * d, -cos(a) * d)
			var open := true
			for k in range(1, 9):
				var p := eye + by * k / 8.0
				if w.terrain.ground_height(p.x, p.z) > p.y - 0.15:
					open = false
					break
			if open:
				return Vector2(deg_to_rad(turn), lift)
	return Vector2(deg_to_rad(num("orbit", 40.0)), 1.0)


## People the stage: `folk=<seconds to rehearse>`, `near=<n>` to stand before the nth nearest,
## `who=<part of status, act or role>` to look for someone in particular.
func _folk(w: BloomWorld, cam: Camera3D) -> void:
	w.face(-cam.global_basis.z)
	w.rehearse(cam.position, num("folk", 10.0))
	var t0 := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t0 < 60000:
		w.frame(0.02, cam.position)
		await get_tree().process_frame
		var c: Vector2i = w.cast_size()
		if c.y == 0 and c.x > 0:
			break
	var all: Array = w.people()
	all.sort_custom(func(a, b): return a["at"].distance_to(cam.position) < b["at"].distance_to(cam.position))
	if args.has("who"):
		var k := String(args["who"]).replace("_", " ")
		all = all.filter(func(p): return k in p["status"] or k in p["act"] or k in p["role"] or k in p["name"] or k in p["stance"])
	print("%d people on screen after %d ms" % [w.cast_size().x, Time.get_ticks_msec() - t0])
	for p in all.slice(0, int(num("list", 6))):
		print("  %s, %s, %s [%s %s] at %s" % [p["name"], p["role"], p["status"], p["stance"], p["act"], p["at"]])
	if args.has("near") and all.size() > 0:
		var p: Dictionary = all[mini(int(num("near", 0)), all.size() - 1)]
		var a: float = p["yaw"] + deg_to_rad(num("orbit", 25.0))
		var d := num("off", 2.6)
		var eye: Vector3 = p["at"] + Vector3(0, p["tall"] * num("eye", 0.8), 0)
		cam.position = eye + Vector3(-sin(a) * d, num("lift", 0.15), -cos(a) * d)
		cam.look_at(eye + Vector3(0, num("aim", -0.25), 0))
		w.face(-cam.global_basis.z)
	# let everyone find their feet, simulation and animation in step
	RenderingServer.render_loop_enabled = false
	for i in 50:
		w.rehearse(cam.position, 0.05)
		w.frame(0.05, cam.position)
		if args.has("near") and all.size() > 0 and i == 49:
			for p in w.people():
				if p["id"] == all[mini(int(num("near", 0)), all.size() - 1)]["id"]:
					var a: float = p["yaw"] + deg_to_rad(num("orbit", 25.0))
					var d := num("off", 2.6)
					var eye: Vector3 = p["at"] + Vector3(0, p["tall"] * num("eye", 0.8), 0)
					cam.position = eye + Vector3(-sin(a) * d, num("lift", 0.15), -cos(a) * d)
					cam.look_at(eye + Vector3(0, num("aim", -0.25), 0))
					print("photographing %s, %s [%s %s]" % [p["name"], p["status"], p["stance"], p["act"]])
	RenderingServer.render_loop_enabled = true


## Where do the triangles go?
func _count(w: BloomWorld) -> void:
	var prims := func() -> int:
		await RenderingServer.frame_post_draw
		await RenderingServer.frame_post_draw
		return RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000
	var all: int = await prims.call()
	w.sky.shadow_distance(0.0)
	var flat: int = await prims.call()
	var far := 0
	var near := 0
	for n in w.terrain.get_children():
		if n is MeshInstance3D and n.position.y == 0.0 and n.get_aabb().size.x > 40.0:
			n.visible = false
	near = await prims.call()
	w.sky.visible = false
	var bare: int = await prims.call()
	print("total %dk | shadows %dk | horizon %dk | sky %dk | near %dk" % [all, all - flat, flat - near, near - bare, bare])
	w.sky.visible = true


func _in_room(cam: Camera3D, b: AABB) -> void:
	var c := int(num("corner", 0))
	var q := Vector2(1 if c in [1, 2] else 0, 1 if c in [2, 3] else 0)
	var m := num("in", 0.35)
	var from := Vector3(lerpf(b.position.x + m, b.end.x - m, q.x), b.position.y + num("up", 1.95), lerpf(b.position.z + m, b.end.z - m, q.y))
	var to := Vector3(lerpf(b.end.x - m, b.position.x + m, q.x), b.position.y + num("low", 0.6), lerpf(b.end.z - m, b.position.z + m, q.y))
	cam.position = from
	cam.look_at(from.lerp(to, 1.0))


## `wheels=1` stands one of each cart, bicycle and boat before the exhibit: see `BloomWorld.line_up` for the words
## that go with it, and `dist`, `rise`, `swing`, `aim` for the camera.
func _frame_wheels(w: BloomWorld, cam: Camera3D) -> void:
	var opts := {}
	for k: String in args:
		opts[k] = float(args[k]) if String(args[k]).is_valid_float() else args[k]
	var front: Dictionary = w.exhibits()[0]
	var from: Vector3 = front["at"] + Vector3(num("ox", -11.0), 0.0, front["size"].z * 0.5 + num("oz", 8.0))
	var all := w.line_up(from, opts)
	var mid := Vector3.ZERO
	for v in all:
		mid += v["at"]
	mid /= maxf(all.size(), 1.0)
	var a := deg_to_rad(num("swing", 0.0))
	var d := num("dist", 16.0)
	cam.position = mid + Vector3(sin(a) * d, num("rise", 5.0), cos(a) * d)
	cam.look_at(mid + Vector3(0, num("aim", 0.8), 0))
	print("%d of them before %s, from %s" % [all.size(), front, cam.position])


## Look at the exhibition, or at one building in it.
func _frame_exhibit(w: BloomWorld, cam: Camera3D) -> void:
	var lo := Vector3.INF
	var hi := -Vector3.INF
	var all := w.exhibits()
	var pick := int(num("pick", -1))
	for i in all.size():
		if pick >= 0 and i != pick:
			continue
		var e: Dictionary = all[i]
		var half: Vector3 = e["size"] * 0.5
		lo = lo.min(e["at"] - Vector3(half.x, 0, half.z))
		hi = hi.max(e["at"] + Vector3(half.x, e["size"].y, half.z))
	var mid := (lo + hi) * 0.5
	var size := hi - lo
	if args.has("room"):
		# room=bedroom: from the emptiest corner of it, looking across; or corner=0..3. `nth=1` for the second
		var n := int(num("nth", 0))
		for e in all:
			for r in e["rooms"]:
				if args["room"] == "list":
					print(r["kind"], " ", r["box"])
				elif r["kind"] == String(args["room"]).replace("_", " "):
					if n == 0:
						if args.has("corner"):
							_in_room(cam, r["box"])
						else:
							cam.position = r["eye"] + Vector3.UP * num("up", 1.95)
							cam.look_at(r["to"] + Vector3.UP * num("low", 0.6))
						return
					n -= 1
		push_warning("there is no such room here")
		return
	if args.has("inside"):
		# stand just within the door, or wherever `off` says
		var o := String(args.get("off", "0,1.6,0")).split(",")
		cam.position = Vector3(mid.x + float(o[0]), lo.y + float(o[1]), hi.z + float(o[2]))
		return
	var back := maxf(size.x * 0.62, size.z * 0.9 + size.y * 0.5) * num("back", 1.0)
	var a := deg_to_rad(num("yaw", 24.0))
	var rise := num("up", 0.55)
	cam.position = mid + Vector3(sin(a) * back, size.y * 0.1 + back * rise, cos(a) * back)
	cam.look_at(Vector3(mid.x, lo.y + size.y * 0.32, mid.z))
