extends RefCounted
## A hall of the works out of real blocks, to try fire, air and light in (`mill_hall.rs`, `mill_air.rs`):
## tools/shot.sh /abs/out.png 1400x800 -- mode=hall [makes=undoer,cuber t0=20 t1=8] [go=4] [finery=2] [hour=23] [pours=1] [cam=x,y,z:x,y,z:fov;..] [cols=2] [nobody=1]
## `cam` is from where to where in metres of the hall itself: 33 wide, 19 high, 37 deep, the mouth of the furnace at the far end (16.5 2.9 27). Several of them, and
## each is a picture of the same moment; `beat=0.5` lets so much time pass between one and the next. `cost=300` counts what so many frames of it cost.

const VIEWS := "15.5,3.4,3.0:16.5,5.2,22:72;9.5,2.7,15.0:21.5,3.2,15.5:62;20.5,2.6,24.5:7.0,2.0,20.0:66;2.0,8.7,30.0:20,4.0,12:70"


static func fill(st: Node3D, a: Dictionary) -> void:
	var num := func(k: String, d: float) -> float: return float(a.get(k, str(d)))
	for c in st.get_children():
		c.queue_free()
	var w := BloomWorld.new()
	st.add_child(w)
	w.time_scale = 0.0
	w.budget_ms = 400.0
	var opts := {"seed": 5, "view": int(num.call("view", 3)), "wild": 1, "hall": 1}
	for k in ["makes"]:
		if a.has(k): opts[k] = a[k]
	for k in ["t", "t0", "t1", "t2", "t3", "option", "house", "pours", "seed_of"]:
		if a.has(k): opts[k] = float(a[k])
	w.open(opts)
	w.set_time(num.call("hour", 23.0), 0.8)
	w.pin_weather({"cloud": 0.3, "temp": 14.0, "wind": 3.0})
	w.sky.dress(int(num.call("finery", 2)))
	w.sky.shadow_distance(80.0)
	for q in String(a.get("tune", "")).split(",", false):
		w.sky.tune(q.get_slice(":", 0), float(q.get_slice(":", 1)))
	var mid: Vector3 = w.exhibits()[0]["at"]
	var o := mid - Vector3(16.5, 1.0, 18.5)
	var cam := Camera3D.new()
	st.add_child(cam)
	cam.near = 0.05
	cam.far = 600.0
	cam.current = true
	var views := String(a.get("cam", VIEWS)).split(";", false)
	_look(w, cam, o, views[0])
	RenderingServer.render_loop_enabled = false # nothing to look at until the ground exists
	var calm := 0
	var t0 := Time.get_ticks_msec()
	while calm < 3 and Time.get_ticks_msec() - t0 < 120000:
		calm = calm + 1 if w.frame(0.0, cam.position) == 0 else 0
		await st.get_tree().process_frame
	print("the hall stands after %d ms" % (Time.get_ticks_msec() - t0))
	# somebody in the first machine, and somebody who has to look on
	var folk := []
	if not a.has("nobody"):
		folk = [_droid(st, "nandroid", 0, 1), _droid(st, "basic", 3, 2), _droid(st, "labor", 1, 3)]
	# time for smoke to get to where it hangs, and for an eye to get used to the dark
	var go: float = num.call("go", 9.0)
	w.laps()
	var n := 0
	while go > 0.0:
		_stand(w, o, folk, 0.04)
		w.frame(0.04, cam.position)
		go -= 0.04
		n += 1
	if a.has("cost"):
		for q in w.laps():
			if String(q[0]).begins_with("mill"): print("%s: %.2f ms a frame, the longest %.2f" % [q[0], q[1] / n, q[2]])
	print("in the air: ", w.in_the_air(), ", eye ", w.sky.eye())
	RenderingServer.render_loop_enabled = true
	var pics := []
	for i in views.size():
		_look(w, cam, o, views[i])
		var beat: float = num.call("beat", 0.0)
		while beat > 0.0:
			_stand(w, o, folk, 0.04)
			w.frame(0.04, cam.position)
			beat -= 0.04
		for k in (6 if i == 0 else 3):
			w.frame(0.0, cam.position)
			await st.get_tree().process_frame
		await RenderingServer.frame_post_draw
		pics.append(st.get_viewport().get_texture().get_image())
	var cols := int(num.call("cols", mini(2, pics.size())))
	var size: Vector2i = pics[0].get_size()
	var all := Image.create(size.x * cols, size.y * ceili(float(pics.size()) / cols), false, pics[0].get_format())
	for i in pics.size():
		all.blit_rect(pics[i], Rect2i(Vector2i.ZERO, size), Vector2i(i % cols, i / cols) * size)
	print("%d draw calls, %d k triangles" % [RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME), RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000])
	if a.has("out"):
		all.save_png(a["out"])
		st.get_tree().quit()


static func _look(w: BloomWorld, cam: Camera3D, o: Vector3, words: String) -> void:
	var v := words.split(":")
	var p := v[0].split_floats(",")
	var q := v[1].split_floats(",")
	cam.fov = float(v[2]) if v.size() > 2 else 70.0
	cam.look_at_from_position(o + Vector3(p[0], p[1], p[2]), o + Vector3(q[0], q[1], q[2]))
	w.face(-cam.global_basis.z)


static func _droid(st: Node3D, kind: String, model: int, number: int) -> NpcRig:
	var r: NpcRig = st._rig()
	r.build_droid({"class": kind, "model": str(model), "grade": "4", "seed": str(number), "lose": "", "mix": "", "wear": "nanuniform:4a66c4,lobecap:f2f0ec" if kind == "nandroid" else ""})
	return r


static func _stand(w: BloomWorld, o: Vector3, folk: Array, dt: float) -> void:
	for i in folk.size():
		var r: NpcRig = folk[i]
		if i == 0:
			var s: Transform3D = w.hall_seat(0)
			r.transform = Transform3D(s.basis, s.origin - s.basis.y * 0.77)
			r.puppet(dt, {"stance": "hang", "mood": {"fear": 0.9}})
		else:
			r.position = o + [Vector3(14.2, 1.0, 14.5), Vector3(27.4, 1.0, 23.6)][i - 1]
			r.rotation.y = [deg_to_rad(-70.0), deg_to_rad(65.0)][i - 1]
			r.puppet(dt, {"mood": {"fear": 0.8} if i == 1 else {}})
		var l: Vector4 = w.light_at(r.position + Vector3(0, 1.2, 0))
		for c in r.get_children():
			if c is MeshInstance3D: c.set_instance_shader_parameter("cell_light", l)
