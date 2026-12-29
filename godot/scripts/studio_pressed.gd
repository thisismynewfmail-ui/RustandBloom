extends RefCounted
## Whoever has been pressed, and what does it to them: real bodies and real faces, in the light and with the shaders of the game.
## tools/shot.sh /abs/out.png 1400x800 -- mode=pressed [show=rows] class=nandroid,labor model=0 how=cube,plate,slag
##
## `show=rows` (as it is, unless one says otherwise): one row for each `how`, one of a kind beside the other; `seed=1..6` for as many of the same; `side`, `much`, `lot=417`, `lose=left_arm`,
## `lose=torso`; `lie=1` has them lying about as they fell, `stack=1` in stacks. `show=press`: one of them in the press at so many moments (`k=0,0.3,0.55,0.7,0.85,1`).
## `show=twins`: bent by the card on the left, baked on the right, and how far the two pictures are apart. `show=album`: several of these in one go.
## `view=20` turned so far, `far`, `high`, `night=1` by one lamp, `dark=1` in the works.

const Droids := preload("res://scripts/studio_droids.gd")
const Mill := preload("res://scripts/studio_mill.gd")


static func fill(st: Node3D, a: Dictionary) -> void:
	match String(a.get("show", "rows")):
		"press": await _press(st, a)
		"twins": await _twins(st, a)
		"album": await _album(st, a)
		_: _rows(st, a)


## Several pictures in one go, for it takes longer to open the studio than to look: `show=album into=/abs/folder "plan=one show=rows how=cube; two show=press how=slag; three mode=mill make=cuber"`.
## What stands first is what the file is called.
static func _album(st: Node3D, a: Dictionary) -> void:
	for p in String(a.get("plan", "")).split(";", false):
		var words := p.strip_edges().split(" ", false)
		var b := {}
		for w in words.slice(1):
			var kv := w.split("=", true, 1)
			b[kv[0]] = kv[1] if kv.size() > 1 else "1"
		for c in st.get_children():
			st.remove_child(c)
			c.queue_free()
		st.args = b
		st._stage()
		print("---- ", words[0])
		match String(b.get("mode", "pressed")):
			"mill": Mill.fill(st, b)
			"droids": Droids.fill(st, b)
			"parts", "icons", "lying", "held", "shelf": await load("res://scripts/studio_parts.gd").fill(st, b)
			_: await fill(st, b)
		for _i in 6: await st.get_tree().process_frame
		await RenderingServer.frame_post_draw
		st.get_viewport().get_texture().get_image().save_png("%s/%s.png" % [a.get("into", "/tmp"), words[0]])


static func _look(a: Dictionary, c: String, m: String, seed: String) -> Dictionary:
	var o := {"class": c, "model": m, "grade": a.get("grade", "5"), "seed": a.get("body", "1"), "lose": a.get("lose", ""), "mix": a.get("mix", "")}
	o["wear"] = a.get("wear", "nanuniform:4a66c4,lobecap:f2f0ec" if c == "nandroid" and not a.has("plain") else "")
	o["press_seed"] = seed
	for k in ["side", "much", "lot", "with"]:
		if a.has(k): o[k] = a[k]
	return o


static func _rows(st: Node3D, a: Dictionary) -> void:
	var kinds := []
	for c in String(a.get("class", "nandroid")).split(",", false):
		for m in String(a.get("model", "0")).split(",", false):
			for s in String(a.get("seed", "1")).split(",", false):
				kinds.append([c, m, s])
	var hows := String(a.get("how", "cube")).split(",", false)
	var gap := float(a.get("gap", "1.15"))
	var turn := deg_to_rad(float(a.get("view", "24")))
	for j in hows.size():
		for i in kinds.size():
			var r: NpcRig = st._rig()
			var o := _look(a, kinds[i][0], kinds[i][1], kinds[i][2])
			o["pressed"] = hows[j]
			var what: Dictionary = r.build_droid(o)
			if kinds.size() * hows.size() <= 24: print(what)
			var at := Vector3(((kinds.size() - 1) * 0.5 - i) * gap, 0.0, float(j) * float(a.get("deep", "1.6")))
			var b := Basis(Vector3.UP, turn + (0.0 if not a.has("lie") else float(i * 37 % 11) * 0.6))
			if hows[j] == "plate" and not a.has("up"): b = b * Basis(Vector3.RIGHT, deg_to_rad(82.0)) if not a.has("lean") else b * Basis(Vector3.RIGHT, deg_to_rad(12.0))
			if a.has("stack"):
				at = Vector3(((kinds.size() - 1) * 0.5 - i / 3) * 0.62, (i % 3) * float(a.get("side", "0.5")), 0.0)
				b = Basis(Vector3.UP, [0.0, 0.06, -0.09, PI * 0.5, 0.04][i * 7 % 5])
			r.lay(Transform3D(b, at))
			_alive(r, a, at)
	var cols := kinds.size() if not a.has("stack") else ceili(kinds.size() / 3.0)
	_from(st, a, maxf(1.3, cols * gap), 0.3 + 0.25 * (hows.size() - 1), (hows.size() - 1) * 0.5)


## They look at whoever looks at them, and are not at ease.
static func _alive(r: NpcRig, a: Dictionary, at: Vector3) -> void:
	var o := {"gaze": at + Vector3(float(a.get("gaze", "0.4")), 1.0, -4.0), "mood": {String(a.get("mood", "fear")): float(a.get("much_mood", "0.7"))}, "dark": 1.0 if a.has("off") else 0.0}
	for _i in 40: r.puppet(1.0 / 30.0, o)


static func _from(st: Node3D, a: Dictionary, wide: float, high: float, deep: float) -> void:
	if a.has("dark"):
		for c in st.get_children():
			if c is DirectionalLight3D: (c as DirectionalLight3D).visible = false
			if c is WorldEnvironment: (c as WorldEnvironment).environment.background_color = Color(0.02, 0.012, 0.008)
		Mill._house(st, 1, 9.0, 1)
	if a.has("night"): Droids._night(st, a)
	var shape: Vector2 = st.get_viewport().get_visible_rect().size
	var fov := float(a.get("fov", "26"))
	var far := float(a.get("far", str(maxf(wide * shape.y / shape.x, 1.0) * 0.5 / tan(deg_to_rad(fov * 0.5)) * 1.25 + deep)))
	var to := Vector3(float(a.get("x", "0")), float(a.get("high", str(high))), deep)
	var pitch := deg_to_rad(float(a.get("pitch", "17")))
	st._camera(to + Vector3(0, sin(pitch), -cos(pitch)) * far, to, fov)


static func _press(st: Node3D, a: Dictionary) -> void:
	var ks := String(a.get("k", "0,0.3,0.55,0.72,0.86,1")).split(",", false)
	var gap := float(a.get("gap", "1.5"))
	var how := String(a.get("how", "cube"))
	for i in ks.size():
		var r: NpcRig = st._rig()
		var o := _look(a, String(a.get("class", "nandroid")), String(a.get("model", "0")), String(a.get("seed", "1")))
		r.build_droid(o)
		_alive(r, a, Vector3.ZERO)
		o["how"] = how
		o["k"] = ks[i]
		var w: Dictionary = r.press_show(o)
		var at := Vector3(((ks.size() - 1) * 0.5 - i) * gap, 0, 0)
		r.position = at
		r.rotation.y = 0.0
		if w.is_empty(): continue
		print(ks[i], " ", w)
		if a.has("walls"): _walls(st, at + w["mid"], w["now"], w["half"])
		if float(w["nip"]) > -8.0: _rolls(st, at + w["mid"], float(w["nip"]), w["half"])
	_from(st, a, gap * ks.size(), float(a.get("high", "0.62")), 0.0)


static func _slab(st: Node3D, at: Vector3, size: Vector3) -> void:
	var m := MeshInstance3D.new()
	var b := BoxMesh.new()
	b.size = size
	var c := StandardMaterial3D.new()
	c.albedo_color = Color(0.20, 0.19, 0.18)
	c.metallic = 0.6
	c.roughness = 0.55
	m.mesh = b
	m.material_override = c
	m.position = at
	st.add_child(m)


static func _walls(st: Node3D, mid: Vector3, now: Vector3, half: Vector3) -> void:
	var n := Vector3(minf(now.x, half.x * 1.3), minf(now.y, half.y * 1.3), minf(now.z, half.z * 1.3))
	const T := 0.03
	for s in [-1.0, 1.0]:
		_slab(st, mid + Vector3(s * (n.x + T), 0, 0), Vector3(T * 2.0, n.y * 2.0, n.z * 2.0))
		_slab(st, mid + Vector3(0, s * (n.y + T), 0), Vector3(n.x * 2.0 + T * 4.0, T * 2.0, n.z * 2.0))
	_slab(st, mid + Vector3(0, 0, n.z + T), Vector3(n.x * 2.0 + T * 4.0, n.y * 2.0 + T * 4.0, T * 2.0))


static func _rolls(st: Node3D, mid: Vector3, nip: float, half: Vector3) -> void:
	for s in [-1.0, 1.0]:
		var m := MeshInstance3D.new()
		var b := CylinderMesh.new()
		b.top_radius = 0.10
		b.bottom_radius = 0.10
		b.height = half.x * 2.0 + 0.3
		var c := StandardMaterial3D.new()
		c.albedo_color = Color(0.20, 0.19, 0.18)
		c.metallic = 0.6
		c.roughness = 0.5
		m.mesh = b
		m.material_override = c
		m.rotation.z = PI * 0.5
		m.position = mid + Vector3(0, nip, s * 0.115)
		st.add_child(m)


## The same person twice: as the card bends them at the very end, and as they are from then on.
static func _twins(st: Node3D, a: Dictionary) -> void:
	var how := String(a.get("how", "cube"))
	var gap := float(a.get("gap", "1.0"))
	for i in 2:
		var r: NpcRig = st._rig()
		var o := _look(a, String(a.get("class", "nandroid")), String(a.get("model", "0")), String(a.get("seed", "1")))
		if i == 1: o["pressed"] = how
		r.build_droid(o)
		var at := Vector3((0.5 - i) * gap, 0, 0)
		if i == 0:
			for _i in 20: r.puppet(1.0 / 30.0, {"gaze": Vector3(0, 0.3, -30.0)})
			o["how"] = how
			o["k"] = "1"
			var w: Dictionary = r.press_show(o)
			var mid: Vector3 = w.get("mid", Vector3.ZERO)
			var now: Vector3 = w.get("now", Vector3.ZERO)
			var turned := Basis(Vector3.UP, deg_to_rad(float(a.get("view", "24"))))
			r.transform = Transform3D(turned, at + turned * Vector3(0, minf(now.y, float(a.get("low", "9"))) - mid.y, 0))
		else:
			# (and looks the same way, seen from itself)
			var turned := Basis(Vector3.UP, deg_to_rad(float(a.get("view", "24"))))
			r.lay(Transform3D(turned, at))
			for _i in 20: r.puppet(1.0 / 30.0, {"gaze": at + turned * Vector3(0, 0.3, -30.0)})
	_from(st, a, gap * 2.0, float(a.get("high", "0.25")), 0.0)
	for _i in 6: await st.get_tree().process_frame
	await RenderingServer.frame_post_draw
	print("the two pictures are %.2f apart, of 100" % _apart(st.get_viewport().get_texture().get_image()))


## How far the left half of a picture is from the right half, in tiles of eight points: what is only a hair to one side does not count.
static func _apart(p: Image) -> float:
	const N := 8
	var w := p.get_width() / 2
	var sum := 0.0
	var n := 0
	for y in range(0, p.get_height() - N, N):
		for x in range(0, w - N, N):
			var l := Vector3.ZERO
			var r := Vector3.ZERO
			for v in N:
				for u in N:
					var c := p.get_pixel(x + u, y + v)
					var d := p.get_pixel(w + x + u, y + v)
					l += Vector3(c.r, c.g, c.b)
					r += Vector3(d.r, d.g, d.b)
			sum += (l - r).length() / (N * N)
			n += 1
	return 100.0 * sum / maxf(n, 1.0)
