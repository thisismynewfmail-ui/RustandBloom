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
	w.open({"seed": int(num("seed", 5)), "view": int(num("view", 6))})
	w.set_time(num("hour", 10.0), num("season", 0.8))
	if not args.has("live"):
		w.pin_weather({"cloud": num("cloud", 0.35), "rain": num("rain", 0.0), "temp": num("temp", 14.0), "wind": num("wind", 5.0),
			"fog": num("fog", 0.0), "snow": num("snow", 0.0), "wet": num("wet", 0.0), "thunder": num("thunder", 0.0)})
	w.sky.shadow_distance(num("shadow", 150.0))
	var at: Vector3
	if args.has("at"):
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
	if args.has("count"):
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
