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
	if not (args.has("place") or args.has("settled")):
		opts["wild"] = 1
	for k in ["exhibit", "first", "count", "tier", "vary", "wide"]:
		if args.has(k):
			opts[k] = int(num(k, 0))
	if args.has("only"):
		opts["only"] = args["only"]
	w.open(opts)
	w.set_time(num("hour", 10.0), num("season", 0.8))
	if not args.has("live"):
		w.pin_weather({"cloud": num("cloud", 0.35), "rain": num("rain", 0.0), "temp": num("temp", 14.0), "wind": num("wind", 5.0),
			"fog": num("fog", 0.0), "snow": num("snow", 0.0), "wet": num("wet", 0.0), "thunder": num("thunder", 0.0)})
	w.sky.shadow_distance(num("shadow", 150.0))
	var at: Vector3
	if args.has("place"):
		# place=capital culture=1 dx=.. dz=..
		at = w.find_place(int(num("culture", 0)), args["place"]) + Vector3(num("dx", 0), 0, num("dz", 0))
	elif args.has("at"):
		var p := String(args["at"]).split(",")
		at = Vector3(float(p[0]), 0, float(p[1]))
		at.y = w.terrain.ground_height(at.x, at.z)
	else:
		at = w.terrain.find_biome(String(args.get("biome", "meadow")).replace("_", " "))
	var cam := Camera3D.new()
	add_child(cam)
	cam.fov = num("fov", 75.0)
	cam.far = 9000.0
	cam.near = 0.05
	cam.position = at + Vector3(0, num("up", 2.0), 0)
	cam.rotation_degrees = Vector3(num("pitch", -6.0), num("yaw", 30.0), 0)
	cam.current = true
	if args.has("exhibit"):
		_frame_exhibit(w, cam)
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
	# let particles and clouds take their places
	for i in 4:
		w.frame(1.3, cam.position)
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	print("%d draw calls, %d k primitives" % [
		RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME),
		RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000])
	if args.has("budget"):
		await _count(w)
	get_viewport().get_texture().get_image().save_png(args.get("out", "user://view.png"))
	get_tree().quit()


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
