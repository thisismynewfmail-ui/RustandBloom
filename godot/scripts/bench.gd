extends Node
## What a frame costs. Stands in the town one begins in, looks round, walks, and flies over the land, and says how long the
## frames took and what they went on. Without a screen it is what the processor does; with one, what the graphics card is given.
##   godot --headless --path godot -- play bench=8 seed=5 culture=0          eight seconds of each
##   … bench=8 only=stand,fly hour=21 view=9
##   … bench=8 only=fly hitch=15              and what each frame went on that took longer than fifteen milliseconds

const PARTS := ["stand", "look", "walk", "fly"]

var game: Node


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	Prefs.quiet = true
	_run.call_deferred()


func _run() -> void:
	while not game.playing:
		await get_tree().process_frame
	var secs := float(game.args["bench"])
	if game.args.has("hour"):
		game.world.set_time(float(game.args["hour"]), float(game.args.get("season", "0.8")))
	# (everything round one is there before it begins, and nothing is drawn until it is)
	var t := Time.get_ticks_msec()
	RenderingServer.render_loop_enabled = false
	var calm := 0
	while calm < 20 and Time.get_ticks_msec() - t < 90000:
		game.world.budget_ms = 40.0
		await get_tree().process_frame
		calm = calm + 1 if game.world.frame(0.0, game.player.cam.global_position) == 0 else 0
	game.world.budget_ms = 3.0
	RenderingServer.render_loop_enabled = true
	for i in 4:
		await get_tree().process_frame
	print("begun after %d ms, view %d, %s" % [Time.get_ticks_msec() - t, game.world.terrain.view, game.world.weather_text(game.player.cam.global_position)])
	for p: String in PARTS:
		if not game.args.has("only") or p in String(game.args["only"]).split(","):
			await _part(p, secs)
	if game.args.has("split"):
		await _split()
	if game.args.has("out"):
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png(game.args["out"])
	print("benched")
	get_tree().quit()


func _part(what: String, secs: float) -> void:
	var p = game.player
	if what == "fly":
		# (as the gardener does, through whatever is in the way; first up over the roofs)
		p.fly = true
		p.pitch = 1.2
		_hold("forward", true)
		await get_tree().create_timer(2.0).timeout
		p.pitch = 0.0
	if what in ["walk", "fly"]:
		_hold("forward", true)
	if game.world.has_method("laps"):
		game.world.laps()
	var all: PackedFloat32Array = []
	var work := 0.0
	var gpu := 0.0
	var cpu := 0.0
	var calls := 0.0
	var tris := 0.0
	var vp := get_viewport().get_viewport_rid()
	RenderingServer.viewport_set_measure_render_time(vp, true)
	var t0 := Time.get_ticks_usec()
	var last := t0
	var from: Vector3 = game.world.player_spot()
	while Time.get_ticks_usec() - t0 < secs * 1e6:
		await get_tree().process_frame
		var now := Time.get_ticks_usec()
		all.append((now - last) / 1000.0)
		if game.args.has("hitch"):
			var v: Array = game.world.laps()
			if all[-1] > float(game.args["hitch"]):
				v.sort_custom(func(a, b): return a[1] > b[1])
				print("   %.1f ms, %.1f s in, %.0f m on: %s" % [all[-1], (now - t0) / 1e6, from.distance_to(game.world.player_spot()), ", ".join(v.slice(0, 5).map(func(l): return "%s %.1f" % [l[0], l[1]]))])
		work += Performance.get_monitor(Performance.TIME_PROCESS) * 1000.0
		cpu += RenderingServer.viewport_get_measured_render_time_cpu(vp) + RenderingServer.get_frame_setup_time_cpu()
		last = now
		if what == "look":
			p.yaw += 0.03
		elif what == "walk" and all.size() % 200 == 199:
			p.yaw += 0.8
		gpu += RenderingServer.viewport_get_measured_render_time_gpu(vp)
		calls += RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)
		tris += RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000.0
	for k in ["forward", "sprint"]:
		_hold(k, false)
	var n := all.size()
	var sum := 0.0
	for v in all:
		sum += v
	all.sort()
	print("== %s: %d frames, %.2f ms each; half under %.2f, 95 of 100 under %.2f, 99 under %.2f, the longest %.1f; over 16.7 ms: %d; went %.0f m" % [
		what, n, sum / n, all[n / 2], all[n * 95 / 100], all[n * 99 / 100], all[n - 1], Array(all).filter(func(v): return v > 16.7).size(), from.distance_to(game.world.player_spot())])
	print("   the processor is at work for %.2f ms of each, scripts and world together" % (work / n))
	if calls > 0.0:
		print("   card: %.1f ms and %.2f ms to tell it what to do, %.0f draw calls, %.0f thousand triangles" % [gpu / n, cpu / n, calls / n, tris / n])
	var laps: Array = game.world.laps() if game.world.has_method("laps") else []
	laps.sort_custom(func(a, b): return a[1] > b[1])
	for l in laps:
		print("   %6.3f ms a frame, longest %6.1f, %5.2f times a frame  %s" % [l[1] / n, l[2], float(l[3]) / n, l[0]])
	var v: Dictionary = {}
	while v.is_empty():
		v = game.world.vitals()
	var chores: Array = v["chores"]
	chores.sort_custom(func(a, b): return a["now"] > b["now"])
	print("   on screen %d; the simulation takes %.1f ms for each step of fifty, most of it: %s" % [game.world.cast_size().x, v["ms"], ", ".join(chores.slice(0, 6).map(func(c): return "%s %.2f (%.0f)" % [c["name"], c["now"], c["worst"]]))])


## Where the triangles and the calls go: one thing after another is left out of the picture.
func _split() -> void:
	var w: BloomWorld = game.world
	var count := func() -> Array:
		for i in 3:
			await RenderingServer.frame_post_draw
		return [RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME), RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000,
			RenderingServer.viewport_get_measured_render_time_gpu(get_viewport().get_viewport_rid())]
	get_tree().paused = true
	# (kept in a box, or the function below would have a copy of its own)
	var last := [await count.call()]
	print("   all of it: %d calls, %d thousand triangles, %.0f ms" % last[0])
	var without := func(what: String) -> void:
		var now: Array = await count.call()
		var was: Array = last[0]
		print("   %-32s %5d calls, %5d thousand triangles, %5.0f ms" % [what, was[0] - now[0], was[1] - now[1], was[2] - now[2]])
		last[0] = now
	game.hud.visible = false
	await without.call("the interface")
	for n in w.find_children("*", "MultiMeshInstance3D", true, false):
		var m: MultiMesh = n.multimesh
		if m and m.mesh and n.is_visible_in_tree():
			var t := 0
			for i in m.mesh.get_surface_count():
				t += (m.mesh.surface_get_arrays(i)[Mesh.ARRAY_INDEX].size() if m.mesh.surface_get_arrays(i)[Mesh.ARRAY_INDEX] != null else m.mesh.surface_get_arrays(i)[Mesh.ARRAY_VERTEX].size()) / 3
			var shown := m.visible_instance_count if m.visible_instance_count >= 0 else m.instance_count
			var s: Material = n.material_override if n.material_override else m.mesh.surface_get_material(0)
			print("   grains of %s: %d shown of %d, %d triangles each, %d thousand; shadows %d" % [s.shader.resource_path.get_file() if s is ShaderMaterial else str(s), shown, m.instance_count, t, shown * t / 1000, n.cast_shadow])
	var sorts := {}
	for n in w.get_children():
		if n is Node3D and n != w.terrain and n != w.sky and n.visible:
			var k: String = n.get_class() + (" " + n.multimesh.get_class() if n is MultiMeshInstance3D else "")
			sorts[k] = sorts.get(k, []) + [n]
	for k in sorts:
		for n in sorts[k]:
			n.visible = false
		await without.call("%s x%d" % [k, sorts[k].size()])
	w.sky.shadow_distance(0.0)
	await without.call("shadows")
	for n in w.terrain.get_children():
		n.visible = false
	await without.call("far country")
	w.sky.visible = false
	await without.call("sky and clouds")
	print("   ground: %d calls, %d thousand triangles, %.0f ms" % last[0])


func _hold(a: String, on: bool) -> void:
	if on:
		Input.action_press(a)
	else:
		Input.action_release(a)
