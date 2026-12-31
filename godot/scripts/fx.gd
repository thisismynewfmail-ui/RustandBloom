class_name Fx
extends Node3D
## What happens, made visible: blood, dust, things lying about. (What weapons do is `blaze.gd`.)

var game: Node
var world: BloomWorld

var _bits: Array[CPUParticles3D] = []
var _next := 0
var _stains := []
var _loose := {}
var _loose_t := 0.0
var _light := OmniLight3D.new()
var _light_t := 0.0
var _stain_mat := ShaderMaterial.new()
var _quad := QuadMesh.new()
var _cords: Array[MultiMeshInstance3D] = []
var _cord_lit := Color(0, 0, 0, 1)
## everything weapons do
var blaze: Node3D = preload("res://scripts/blaze.gd").new()


func _ready() -> void:
	_stain_mat.shader = load("res://shaders/stain.gdshader")
	_quad.size = Vector2.ONE
	_quad.material = _stain_mat
	for i in 10:
		var p := CPUParticles3D.new()
		p.emitting = false
		p.one_shot = true
		p.local_coords = false
		var m := BoxMesh.new()
		m.size = Vector3.ONE * 0.035
		var q := ShaderMaterial.new()
		q.shader = preload("res://shaders/mote.gdshader")
		m.material = q
		p.mesh = m
		p.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(p)
		_bits.append(p)
	for k in 2:
		var mm := MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.use_custom_data = true
		var b := BoxMesh.new()
		b.size = Vector3(0.045, 0.045, 1.0) if k == 0 else Vector3(0.075, 0.028, 1.0)
		var m := ShaderMaterial.new()
		m.shader = load("res://shaders/cord.gdshader")
		m.set_shader_parameter("colour", Color(0.66, 0.52, 0.34) if k == 0 else Color(0.42, 0.36, 0.34))
		m.set_shader_parameter("laid", k == 0)
		b.material = m
		mm.mesh = b
		var n := MultiMeshInstance3D.new()
		n.multimesh = mm
		add_child(n)
		_cords.append(n)
	_light.visible = false
	_light.omni_range = 9.0
	_light.light_color = Color(1.0, 0.75, 0.4)
	add_child(_light)
	blaze.setup(self)
	add_child(blaze)


## A handful of cubes thrown from a point.
func burst(at: Vector3, dir: Vector3, n: int, col: Color, speed := 3.0, life := 0.7, grain := 1.0) -> void:
	var p := _bits[_next]
	_next = (_next + 1) % _bits.size()
	p.emitting = false
	p.global_position = at
	p.amount = maxi(n, 1)
	p.lifetime = life
	p.explosiveness = 0.95
	p.direction = dir if dir.length() > 0.01 else Vector3.UP
	p.spread = 48.0
	p.initial_velocity_min = speed * 0.4
	p.initial_velocity_max = speed
	p.gravity = Vector3(0, -12, 0)
	p.scale_amount_min = 0.5 * grain
	p.scale_amount_max = 1.5 * grain
	p.color = col
	p.set_instance_shader_parameter("cell_light", world.light_at(at))
	p.restart()


## Motes drawn after somebody into the hand, or thrown out round them.
func swirl(at: Vector3, inward: bool) -> void:
	var p := CPUParticles3D.new()
	var m := BoxMesh.new()
	m.size = Vector3.ONE * 0.028
	var q := StandardMaterial3D.new()
	q.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	q.vertex_color_use_as_albedo = true
	m.material = q
	p.mesh = m
	p.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	p.one_shot = true
	p.explosiveness = 0.55 if inward else 0.95
	p.amount = 70
	p.lifetime = 0.55 if inward else 0.7
	p.emission_shape = CPUParticles3D.EMISSION_SHAPE_SPHERE
	p.emission_sphere_radius = 0.65 if inward else 0.18
	p.direction = Vector3.UP
	p.spread = 180.0
	p.color_ramp = _petals()
	p.scale_amount_min = 0.6
	p.scale_amount_max = 1.7
	add_child(p)
	if inward:
		var to: Vector3 = game.player.cam.global_transform * Vector3(0.22, -0.18, -0.55)
		p.global_position = at
		p.gravity = (to - at) * 9.0
		p.initial_velocity_min = 0.2
		p.initial_velocity_max = 0.9
	else:
		p.global_position = at + Vector3(0, 0.9, 0)
		p.gravity = Vector3(0, -3.0, 0)
		p.initial_velocity_min = 1.4
		p.initial_velocity_max = 4.2
	p.emitting = true
	get_tree().create_timer(1.6).timeout.connect(p.queue_free)
	_light.global_position = at
	_light.light_color = Color(0.6, 1.0, 0.85)
	_light.light_energy = 3.0
	_light.visible = true
	_light_t = 0.18


static var _ramp: Gradient


static func _petals() -> Gradient:
	if _ramp == null:
		_ramp = Gradient.new()
		_ramp.set_color(0, Color(0.75, 1.0, 0.92, 1.0))
		_ramp.set_color(1, Color(0.95, 0.55, 0.72, 1.0))
	return _ramp


## One's own weapon goes off: what it is, where the end of it is, which way it looks.
func flash(weapon: Dictionary, at: Vector3, way: Vector3) -> void:
	blaze.flash(weapon, at, way)


func take(v: Array) -> void:
	for e in v:
		if blaze.take(e):
			continue
		match e["kind"]:
			"say":
				game.hud.said(e)
				game.ears.speak(e)
			"sound":
				game.ears.at(e["name"], e["at"], e["loud"])
				if e["name"] == "flesh":
					# (small, and as dark as it is; and for whoever has turned blood down there is less of it)
					if Prefs.v["blood"] > 0.0:
						burst(e["at"], Vector3.UP, ceili(8.0 * Prefs.v["blood"]), TINTS["flesh"], 2.4, 0.6, 1.0)
				elif e["name"] in ["soil", "stone", "wood", "metal", "glass", "leaves"]:
					burst(e["at"], Vector3.UP, 14, TINTS[e["name"]], 2.6, 0.6, 2.0)
			"step":
				game.ears.at("stone_step", e["at"], clampf(e["loud"], 0.1, 0.6) * 0.5)
				if e["heavy"] > 20.0:
					# a leg that weighs as much as a child is felt before it is heard, and raises whatever lies there
					game.ears.at("thud", e["at"], clampf(e["heavy"] / 60.0, 0.35, 0.9))
					burst(e["at"], Vector3.UP, 7, Color(0.56, 0.51, 0.45), 1.2, 0.45, 0.7)
			"blood":
				var k: float = Prefs.v["blood"]
				if k > 0.0:
					burst(e["at"], e["dir"], int((4 + 26 * e["amount"]) * k), Color(0.30, 0.008, 0.012), 2.0 + 2.5 * e["amount"], 0.8)
					for l in e["lands"]:
						_bleeds(l["at"], l["normal"], l["size"], l["seed"])
			"leak":
				# (oil is not blood: whoever has turned that down has to walk round it all the same)
				for l in e["lands"]:
					_pool(l["at"], l["normal"], l["size"] * 0.75, l["seed"], e["hue"])
			"thrown":
				game.hud.hurt(clampf(e["force"] * 0.06, 0.2, 0.9))
				game.player.jolt(e["force"])
			"jolt":
				game.player.jolt(e["force"])
			"sucked":
				swirl(e["at"], true)
			"popped":
				swirl(e["at"], false)
			"toast":
				game.hud.toast(e["text"], e["tone"])
			"taken":
				game.taken(e["works"])
			"jailed":
				game.jailed(e["hours"])
			"hurt":
				game.hud.hurt(0.3 + e["force"])
				game.sound("flesh", 0.7)


const TINTS := {
	"soil": Color(0.42, 0.28, 0.17), "stone": Color(0.52, 0.52, 0.55), "wood": Color(0.62, 0.44, 0.25), "metal": Color(0.60, 0.42, 0.30), "glass": Color(0.80, 0.92, 0.96), "leaves": Color(0.33, 0.55, 0.24),
	"flesh": Color(0.27, 0.022, 0.026),
}


## Whatever has a colour of its own runs together where it falls, and what has fallen before is that much wider.
func _pool(at: Vector3, n: Vector3, s: float, seed_value: float, hue: Color) -> void:
	for q in _stains:
		if q.size() > 2 and q[2] == hue and q[0].global_position.distance_to(at) < 0.10 + 0.30 * float(q[3]):
			var wide := minf(sqrt(float(q[3]) * float(q[3]) + 0.10 * s * s), 1.3)
			q[0].scale = q[0].scale * (wide / float(q[3]))
			q[3] = wide
			q[1] = minf(q[1], 4.0)
			return
	_stain(at, n, s, seed_value)
	var q: Array = _stains[-1]
	q[0].set_instance_shader_parameter("tint", Color(hue.r, hue.g, hue.b, 1.0))
	q.append(hue)
	q.append(s)


## Blood runs together as well, where there is more and more of it: under whoever lies there it is a pool in the end.
func _bleeds(at: Vector3, n: Vector3, s: float, seed_value: float) -> void:
	for q in _stains:
		if q.size() == 2 and q[1] < 40.0 and q[0].global_basis.z.normalized().dot(n) > 0.9 and q[0].global_position.distance_to(at) < 0.06 + 0.26 * q[0].scale.x:
			var was: float = q[0].scale.x
			var wide := minf(sqrt(was * was + 0.16 * s * s), 1.6)
			q[0].scale = q[0].scale * (wide / was)
			q[1] = minf(q[1], 3.0)
			return
	_stain(at, n, s, seed_value)


func _stain(at: Vector3, n: Vector3, s: float, seed_value: float) -> void:
	var m := MeshInstance3D.new()
	m.mesh = _quad
	m.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(m)
	var up := Vector3.FORWARD if absf(n.y) > 0.9 else Vector3.UP
	m.global_transform = Transform3D(Basis.looking_at(-n, up).rotated(n, seed_value * TAU).scaled(Vector3.ONE * s), at + n * (0.006 + 0.004 * seed_value))
	m.set_instance_shader_parameter("seed", seed_value)
	m.set_instance_shader_parameter("cell_light", world.light_at(at + n * 0.3))
	_stains.append([m, 0.0])
	if _stains.size() > 160:
		_stains.pop_front()[0].queue_free()


func _process(dt: float) -> void:
	_storm(dt)
	_light_t -= dt
	if _light_t <= 0.0:
		_light.visible = false
	var i := 0
	for s in _stains:
		s[1] += dt
		if (Engine.get_process_frames() + i) % 40 == 0:
			s[0].set_instance_shader_parameter("age", s[1])
		i += 1
	_loose_t -= dt
	if _loose_t <= 0.0:
		_loose_t = 0.05
		_things()
	_ropes()
	var t := Time.get_ticks_msec() * 0.001
	for k in _loose:
		var q: Dictionary = _loose[k]
		var n: MeshInstance3D = q["node"]
		if q.has("pose"):
			_lie(q, dt)
			continue
		q["at"] = (q["at"] as Vector3).lerp(q["to"], 1.0 - exp(-dt * 18.0))
		n.global_position = q["at"] + Vector3(0, 0.05 + 0.05 * sin(t * 2.4 + k), 0)
		n.rotation.y = t * 1.1 + k


## Loose items turn slowly where they lie. A weapon is no such thing, and neither is an arm or a leg: it lies on its side, as long as it
## is, and nobody has it until they bend down for it.
func _things() -> void:
	var all = world.loose_things()
	if all == null:
		# (the simulation is in the middle of a thought: everything is where it was)
		return
	var here := {}
	for e: Dictionary in all:
		var k: int = e["id"]
		here[k] = true
		var q: Dictionary = _loose.get(k, {})
		if not q.is_empty():
			q["to"] = e["at"]
			if e.has("pose"):
				q["pose"] = e["pose"]
				q["rest"] = e["rest"]
				q["quick"] = float(e.get("quick", 0.0))
				if q["quick"] > 0.0 and q["node"] != null and not q.has("shut"):
					_wakes(q, e["look"])
				if q["node"] == null or q["look"] != e["look"]:
					# (what has been trodden on, or shot, does not look as it did)
					_put(q, e)
				elif (Engine.get_process_frames() + k) % 40 < 2:
					_glint(q)
			continue
		if e.has("pose"):
			q = {"node": null, "look": 0, "at": e["at"], "to": e["at"], "pose": e["pose"], "rest": e["rest"], "was": e["pose"], "tumbles": not e.has("part"), "roll": 0.0 if e["rest"] or e.has("part") else 1.0}
			_loose[k] = q
			_put(q, e)
			continue
		var m := MeshInstance3D.new()
		m.mesh = world.item_mesh(e["item"])
		add_child(m)
		var big := m.mesh.get_aabb().get_longest_axis_size()
		m.scale = Vector3.ONE * (0.30 / maxf(big, 0.30))
		m.set_instance_shader_parameter("cell_light", world.light_at(e["at"]))
		_loose[k] = {"node": m, "at": e["at"], "to": e["at"]}
	for k in _loose.keys():
		if not here.has(k):
			if _loose[k]["node"] != null:
				_loose[k]["node"].queue_free()
			_loose.erase(k)


## The weapon itself, as soon as the gunsmith has finished it; and a piece of somebody, as soon as the fitter has.
func _put(q: Dictionary, e: Dictionary) -> void:
	var mesh = world.part_mesh(e["look"]) if e.has("part") else world.arm_mesh(e["look"])
	if mesh == null:
		return
	if q["node"] != null:
		q["node"].queue_free()
	q["look"] = e["look"]
	q.erase("shut")
	var m := MeshInstance3D.new()
	m.mesh = mesh
	add_child(m)
	q["node"] = m
	m.global_transform = q["was"]
	_glint(q)


## It has not stopped yet: from now on it is one with a second shape to it, the same with its hand shut (`BloomWorld.part_restless`).
func _wakes(q: Dictionary, look: int) -> void:
	var mesh = world.part_restless(look)
	if mesh != null:
		q["node"].mesh = mesh
		q["shut"] = 0.0
		q["for"] = randf() * 9.0


## And that one opens and shuts. Nobody has told it. In fits, each a little less than the last; and then it stays as it is.
func _stir(q: Dictionary, dt: float) -> void:
	q["for"] += dt
	var t: float = q["for"]
	var left: float = q["quick"]
	var fit := clampf(sin(t * 1.9) + sin(t * 0.73) + 0.9, 0.0, 1.0) * clampf(left * 2.5, 0.0, 1.0)
	var want := 0.30 + fit * (0.45 * sin(t * 5.3) + 0.25 * sin(t * 13.7) + 0.12 * sin(t * 31.0))
	q["shut"] = lerpf(q["shut"], clampf(want, 0.0, 1.0), 1.0 - exp(-dt * 22.0))
	q["node"].set_blend_shape_value(0, q["shut"])


## The light it lies in.
func _glint(q: Dictionary) -> void:
	var l: Vector4 = world.light_at(q["to"] + Vector3(0, 0.25, 0))
	q["node"].set_instance_shader_parameter("cell_light", l)
	q["node"].set_instance_shader_parameter("lamp_from", Vector4(0.0, 0.0, 0.0, 1.0 if l.w > 0.96 else 0.0)) # is the sun on it


## Falling, it turns over; lying, it lies.
func _lie(q: Dictionary, dt: float) -> void:
	if q["node"] == null:
		return
	if q.has("shut") and (q["quick"] > 0.0 or absf(q["shut"] - 0.30) > 0.01):
		_stir(q, dt)
	var k := 1.0 - exp(-dt * 18.0)
	q["was"] = (q["was"] as Transform3D).interpolate_with(q["pose"], k)
	# (a weapon is turned over in the air for the look of it. A piece of somebody falls as such a thing does, corner by corner: how it is
	# turned at every moment is known already)
	q["roll"] = move_toward(q["roll"], 0.0 if q["rest"] or not q["tumbles"] else 1.0, dt * (7.0 if q["rest"] else 3.0))
	var at: Transform3D = q["was"]
	if q["roll"] > 0.0:
		q["turn"] = float(q.get("turn", 0.0)) + dt * 7.0 * q["roll"]
		# (about its own middle, and not about its grip)
		var mid: Vector3 = at * q["node"].mesh.get_aabb().get_center()
		var spin := Basis(Vector3(0.36, 0.1, 0.93).normalized(), sin(q["turn"]) * 0.9 * q["roll"])
		at = Transform3D(Basis.IDENTITY, mid) * Transform3D(spin, Vector3.ZERO) * Transform3D(Basis.IDENTITY, -mid) * at
	q["node"].global_transform = at


## Ropes are rows of short rods; chains the same, with every other link turned.
func _ropes() -> void:
	var all = world.ropes()
	if all == null:
		return
	var n := [0, 0]
	for r in all:
		n[1 if r["chain"] else 0] += r["pts"].size() - 1 + r["tails"].size() / 2 * TAIL
	for k in 2:
		if _cords[k].multimesh.instance_count < n[k]:
			_cords[k].multimesh.instance_count = n[k] + 32
		_cords[k].multimesh.visible_instance_count = n[k]
	var at := [0, 0]
	for r in all:
		var k := 1 if r["chain"] else 0
		var p: PackedVector3Array = r["pts"]
		# (a fishing line is a thin one with a cork at the end)
		var thin: float = r.get("thin", 1.0)
		for i in p.size() - 1:
			_link(k, at, p[i], p[i + 1], i, thin if thin == 1.0 or i < p.size() - 2 else 3.6)
		# split at the end, one tail to each wrist
		var q: PackedVector3Array = r["tails"]
		for j in q.size() / 2:
			for i in TAIL:
				_link(k, at, q[j * 2].lerp(q[j * 2 + 1], float(i) / TAIL), q[j * 2].lerp(q[j * 2 + 1], float(i + 1) / TAIL), i)


const TAIL := 3


func _link(k: int, at: Array, a: Vector3, b: Vector3, i: int, wide := 1.0) -> void:
	var d := b - a
	var l := maxf(d.length(), 0.001)
	var t := Basis.looking_at(d / l, Vector3.UP if absf(d.y / l) < 0.98 else Vector3.RIGHT)
	if k == 1 and i % 2 == 1:
		t = t.rotated(d / l, PI * 0.5)
	_cords[k].multimesh.set_instance_transform(at[k], Transform3D(t.scaled_local(Vector3(wide, wide, l * 1.06)), (a + b) * 0.5))
	# (light is asked for now and then along it: it changes slowly, and there may be hundreds of links)
	if at[k] % 5 == 0:
		var v: Vector4 = world.light_at((a + b) * 0.5 + Vector3(0, 0.1, 0))
		_cord_lit = Color(v.x, v.y, v.z, v.w)
	_cords[k].multimesh.set_instance_custom_data(at[k], _cord_lit)
	at[k] += 1


# ------------------------------------------------------------- storms

var _bolts := []  # mesh, life
var _claps := []  # seconds until heard, how loud


## A bolt comes down out there; the sound of it follows when it can.
func strike(off: Vector3, lasts := 0.22) -> void:
	var cam: Vector3 = game.player.cam.global_position
	var far := off.length()
	_claps.append([far / 340.0, clampf(1.25 - far / 900.0, 0.25, 1.1)])
	var im := ImmediateMesh.new()
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.albedo_color = Color(0.86, 0.90, 1.0)
	m.emission_enabled = true
	m.emission = Color(0.75, 0.82, 1.0)
	m.emission_energy_multiplier = 6.0
	im.surface_begin(Mesh.PRIMITIVE_TRIANGLES, m)
	var wide := maxf(far * 0.0035, 0.35)
	var p := Vector3(0, 190, 0)
	var side := Vector3(-off.z, 0, off.x).normalized()
	var forks := [[p, Vector3.ZERO, wide]]
	while not forks.is_empty():
		var f: Array = forks.pop_back()
		var a: Vector3 = f[0]
		var lean: Vector3 = f[1]
		var w: float = f[2]
		while a.y > -30.0 and w > wide * 0.18:
			var b: Vector3 = a + Vector3(0, -randf_range(9, 20), 0) + side * randf_range(-10, 10) + lean
			# square strokes, one block after another
			for k in 2:
				var q := side * w if k == 0 else off.normalized() * w
				for v in [a - q, a + q, b + q, a - q, b + q, b - q]:
					im.surface_add_vertex(v)
			if randf() < 0.16 and w > wide * 0.5:
				forks.append([b, side * randf_range(-9, 9), w * 0.5])
			if lean != Vector3.ZERO:
				w *= 0.86
			a = b
	im.surface_end()
	var n := MeshInstance3D.new()
	n.mesh = im
	n.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(n)
	n.global_position = Vector3(cam.x + off.x, 60.0, cam.z + off.z)
	_bolts.append([n, lasts])


func _storm(dt: float) -> void:
	for o in world.sky.lightning():
		strike(o)
	for b in _bolts:
		b[1] -= dt
		b[0].visible = b[1] > 0.0 and fposmod(b[1], 0.09) > 0.02
	for i in range(_bolts.size() - 1, -1, -1):
		if _bolts[i][1] <= 0.0:
			_bolts[i][0].queue_free()
			_bolts.remove_at(i)
	for i in range(_claps.size() - 1, -1, -1):
		_claps[i][0] -= dt
		if _claps[i][0] <= 0.0:
			game.sound("thunder", _claps[i][1])
			_claps.remove_at(i)
