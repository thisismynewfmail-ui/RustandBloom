extends RefCounted
## A scrap works by itself in a meadow, with its whole clockwork in it and real androids under its dockets (`works_trial.rs`), at so many moments:
## tools/shot.sh /abs/out.png 1400x800 -- mode=works house=metro at=undoer.a try=undoer.a:whole [t=3,8,14] [cols=3] [yaw= pitch= far= high= fov=60]
## `at` is a station of the plan, looked at as `mill one` looks at it, or a place in the house's own room (`at=12,-6,20 to=16,-6,12`: 33 x 37 metres, the street at 0;
## `list=1` says where in it everything stands; `at=ten`: the ten places from which the light is judged, `only=2,9` some of them).
## Several of them with a bar between (`at=undoer.a|header|drain`): a row for each. With `far=` and the like as many numbers as there are places, with bars between.
## `tune=dusk.shaft:1.2,dusk.lamp:4` other numbers for the light (`Dusk` in `bloom_mill/src/hall.rs`); several sets of them with a bar between: a picture with each.
## `walk=x,y,z>x,y,z` in the room of the station: one goes along there from the first moment to the last. `t` are seconds after it has begun, `try` what is done over and over, and by
## whom; `halt=undoer.a:21` stops one in the middle; `alone=1` nothing else goes on; `busy=1` more of it does; `ahead=600` so long it has gone on already; `cost=1` what a frame of it costs.

const STEP := 0.05
## The places from which the light of a house is judged, always the same ones (`at=ten`): a station, or from where one looks and at what, in the room of the house.
const TEN := {
	"metro": ["19,2.65,3.2>13,2.2,6", "10.75,-4.2,20>18,-22,19", "sorter", "undoer.a", "23.4,-11.35,13.4>28.8,-11.0,15.6", "vault", "rebuild", "jaws", "27.5,-44.35,33>12,-42,24", "12.5,-44.35,17.5>17,-12,20"],
	"kuro": ["7.5,2.65,3.2>13.5,2.2,6", "8.75,-4.2,17.5>15,-22,17", "sorter", "undoer.a", "drain", "vault", "rebuild", "cuber", "10,-44.35,6>15,-42,26", "10.2,-44.35,13.5>13.5,-12,17"],
}


static func fill(st: Node3D, a: Dictionary) -> void:
	var num := func(k: String, d: float) -> float: return float(a.get(k, str(d)))
	for c in st.get_children():
		c.queue_free()
	var w := BloomWorld.new()
	st.add_child(w)
	w.time_scale = 0.0
	w.budget_ms = 400.0
	var opts := {"seed": 5, "view": int(num.call("view", 3)), "wild": 1, "beasts": 1}
	# (`great2` and `great3` are the two great houses; these two are the hall to try such things in: `mill_hall.rs`)
	opts["hall" if ["meridian", "kurogane"].has(str(a.get("house", ""))) else "mill"] = str(a.get("house", "metro"))
	for k in ["try", "halt", "alone", "busy", "ahead", "beat", "every", "falls", "home", "in", "plinths", "out"]:
		if a.has(k): opts[k] = str(a[k])
	var t0 := Time.get_ticks_msec()
	w.open(opts)
	w.set_time(num.call("hour", 23.0), 0.8)
	w.pin_weather({"cloud": 0.3, "temp": 14.0, "wind": 3.0})
	w.sky.dress(int(num.call("finery", 2)))
	w.sky.shadow_distance(80.0)
	# (several of them with a bar between: a picture with each, side by side)
	var tunes := String(a.get("tune", "")).split("|")
	tuned(w, tunes[0])
	print("the house is there after %d ms" % (Time.get_ticks_msec() - t0))
	# ---- where one stands
	var places := places_of(w, a)
	var cam := Camera3D.new()
	st.add_child(cam)
	cam.near = 0.05
	cam.far = 600.0
	cam.fov = num.call("fov", 60.0)
	cam.current = true
	_look(w, cam, places[0][0], places[0][1])
	# ---- the ground, and everybody
	RenderingServer.render_loop_enabled = false
	var times := Array(String(a.get("t", "4")).split(",")).map(func(s): return float(s))
	w.rehearse(cam.position, STEP)
	t0 = Time.get_ticks_msec()
	# (whoever wants to see the nearest first has to have been there)
	for p in places:
		_look(w, cam, p[0], p[1])
		var calm := 0
		while calm < 4 and Time.get_ticks_msec() - t0 < int(num.call("wait", 150)) * 1000:
			var left := w.frame(0.0, cam.position)
			calm = calm + 1 if left == 0 and w.heads_ready()["machines"] > 0 else 0
			await st.get_tree().process_frame
		await dressed(st, w, 60.0)
	_look(w, cam, places[0][0], places[0][1])
	print("it stands after %d ms: %s, bodies %s" % [Time.get_ticks_msec() - t0, w.heads_ready(), w.cast_size()])
	if a.has("live"):
		# it stays open, and does what is written into a file (`studio_live.gd`)
		var step := func() -> void:
			w.rehearse(cam.position, STEP)
			w.frame(STEP, cam.position)
			await st.get_tree().process_frame
		await preload("res://scripts/studio_live.gd").serve(st, w, a, func(from: Vector3, to: Vector3) -> void: _look(w, cam, from, to), step)
		st.get_tree().quit()
		return
	var pics := []
	var now := 0.0
	var n := 0
	w.laps()
	for i in times.size():
		# (whoever turns up meanwhile is dressed on the way)
		while now < times[i] - 0.001:
			var k := now / maxf(times[-1], 0.01)
			if a.has("walk"): _look(w, cam, places[0][0] + places[0][2] * k, places[0][1])
			w.rehearse(cam.position, STEP)
			w.frame(STEP, cam.position)
			now += STEP
			n += 1
			if n % 4 == 0: await st.get_tree().process_frame
		for j_ in places.size() * tunes.size():
			var j := j_ % places.size()
			if tunes.size() > 1 and j == 0: tuned(w, tunes[j_ / places.size()])
			if places.size() > 1: _look(w, cam, places[j][0], places[j][1])
			t0 = Time.get_ticks_msec()
			for k in 8: w.frame(0.0, cam.position)
			await dressed(st, w, 40.0)
			RenderingServer.render_loop_enabled = true
			for k in (4 if pics.is_empty() else 2):
				w.frame(0.0, cam.position)
				await st.get_tree().process_frame
			await RenderingServer.frame_post_draw
			pics.append(st.get_viewport().get_texture().get_image())
			RenderingServer.render_loop_enabled = false
			print("picture %d of %d after %.1f s" % [pics.size(), times.size() * places.size() * tunes.size(), (Time.get_ticks_msec() - t0) / 1000.0])
		if places.size() > 1: _look(w, cam, places[0][0], places[0][1])
	RenderingServer.render_loop_enabled = true
	if a.has("cost"):
		print(w.heads_ready())
		for q in w.laps():
			if String(q[0]).begins_with("works") or String(q[0]).begins_with("mill") or String(q[0]).begins_with("- people"): print("%s: %.3f ms a frame, the longest %.2f" % [q[0], q[1] / maxf(n, 1), q[2]])
	print("%d draw calls, %d k triangles; in the air %s; eye %s" % [RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME), RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000, w.in_the_air(), w.sky.eye()])
	if a.has("out"):
		sheet_of(pics, places.size(), int(num.call("cols", mini(3, pics.size())))).save_png(a["out"])
		st.get_tree().quit()


## Until everybody has been dressed who is on their way, but no longer than so many seconds, and not for somebody who does not come any nearer for four of them.
static func dressed(at: Node, w: BloomWorld, most: float) -> void:
	var t0 := Time.get_ticks_msec()
	var left := w.cast_size().y
	var since := t0
	while left > 0 and Time.get_ticks_msec() - t0 < int(most * 1000.0) and Time.get_ticks_msec() - since < 4000:
		w.frame(0.0, at.get_viewport().get_camera_3d().global_position)
		await at.get_tree().process_frame
		if w.cast_size().y < left:
			left = w.cast_size().y
			since = Time.get_ticks_msec()


## From the own room of the house that is near into the world.
static func room_of(w: BloomWorld) -> Transform3D:
	for e in w.exhibits():
		if e["name"] == "mill":
			return e["rooms"][0] if not e["rooms"].is_empty() else Transform3D(Basis.IDENTITY, e["at"])
	return Transform3D.IDENTITY


## For each place that is asked for (`at`): from where, at what, and how far one goes meanwhile. All of it in the world, wherever the house stands and whichever way it looks.
static func places_of(w: BloomWorld, a: Dictionary) -> Array:
	var all := {}
	for e in w.exhibits():
		all[String(e["name"]).get_slice("/", 0)] = e
	var room := room_of(w)
	if a.has("list"):
		for e in w.exhibits():
			print("%s at %s, looks %s" % [e["name"], (room.affine_inverse() * Vector3(e["at"])).snapped(Vector3.ONE * 0.1), (room.basis.inverse() * Vector3(e["size"])).round()])
	var v := []
	# (the great views of the great houses have names: `studio_hall.gd`)
	var names := Array(String(a.get("at", "undoer.a")).split("|")).map(func(q): return load("res://scripts/studio_hall.gd").VIEWS.get(q, q))
	if names[0] == "ten":
		names = TEN["kuro" if String(a.get("house", "")) == "kuro" or String(a.get("culture", "")) == "3" else "metro"]
		if a.has("only"):
			names = Array(String(a["only"]).split(",")).map(func(q): return names[int(q) - 1])
	# (what is looked at is said for places only: the first of `to` belongs to the first place that is not a station)
	var aims := String(a.get("to", "16,-6,18")).split("|")
	var aim := 0
	for i in names.size():
		var one := func(k: String, d: float) -> float:
			var q := String(a.get(k, "")).split("|")
			return float(q[mini(i, q.size() - 1)]) if a.has(k) else d
		if not all.has(names[i]):
			var q: PackedStringArray = String(names[i]).split(">")
			if q.size() < 2:
				q.append(aims[mini(aim, aims.size() - 1)])
				aim += 1
			var goes := Vector3.ZERO
			if a.has("walk"):
				var w2 := String(a["walk"]).split(">")
				goes = room.basis * (_v(w2[1]) - _v(w2[0]))
			v.append([room * _v(q[0]), room * _v(q[1]), goes])
			continue
		var e: Dictionary = all[names[i]]
		var foot: Vector3 = e["at"]
		var way: Vector3 = e["size"]
		var b := Basis(Vector3.UP.cross(-way), Vector3.UP, -way)
		var m: Vector4 = MillShow.view(String(e["name"]).get_slice("/", 1))
		var yaw := deg_to_rad(one.call("yaw", m.y))
		var pitch := deg_to_rad(one.call("pitch", m.z))
		var to: Vector3 = foot + b * Vector3(one.call("side", 0.0), one.call("high", m.x), one.call("deep", 0.0))
		var from: Vector3 = to + b * Vector3(sin(yaw) * cos(pitch), sin(pitch), -cos(yaw) * cos(pitch)) * float(one.call("far", m.w))
		var goes := Vector3.ZERO
		if a.has("walk"):
			var q := String(a["walk"]).split(">")
			from = foot + b * _v(q[0])
			goes = b * (_v(q[1]) - _v(q[0]))
		v.append([from, to, goes])
	return v


## Pictures of the same size on one sheet; `rows` places, for each of which they are to stand in a row of their own (if there is more than one of each).
static func sheet_of(pics: Array, rows: int, cols: int) -> Image:
	if rows > 1 and pics.size() > rows:
		var v := []
		cols = pics.size() / rows
		for j in rows:
			for i in cols:
				v.append(pics[i * rows + j])
		pics = v
	var size: Vector2i = pics[0].get_size()
	var sheet := Image.create(size.x * cols, size.y * ceili(float(pics.size()) / cols), false, pics[0].get_format())
	for i in pics.size():
		sheet.blit_rect(pics[i], Rect2i(Vector2i.ZERO, size), Vector2i(i % cols, i / cols) * size)
	return sheet


static func _v(s: String) -> Vector3:
	var p := s.split_floats(",")
	return Vector3(p[0], p[1], p[2])


## Numbers somebody tries out: `dusk.shaft:1.2,dusk.lamp:4,expo:1.1` (`Dusk::knob` in `bloom_mill/src/hall.rs`, and those of the sky).
static func tuned(w: BloomWorld, words: String) -> void:
	for q in words.split(",", false):
		w.sky.tune(q.get_slice(":", 0), float(q.get_slice(":", 1)))


static func _look(w: BloomWorld, cam: Camera3D, from: Vector3, to: Vector3) -> void:
	cam.look_at_from_position(from, to)
	w.face(-cam.global_basis.z)
