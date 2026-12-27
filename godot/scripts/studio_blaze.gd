extends RefCounted
## Everything weapons do, looked at one at a time and at several moments of it:
## tools/shot.sh /abs/out.png 1400x700 -- mode=blaze what=shock t=0.03,0.15,0.5,1.5 [night=1] [cols=2]
## The same script that does it in the game does it here (`blaze.gd`), told what has happened by hand. Each moment is a
## picture of its own; they are laid out side by side, `cols` to a row.

const STEP := 1.0 / 60.0
const Arms := preload("res://scripts/studio_arms.gd")
const BlazeScript := preload("res://scripts/blaze.gd")
const How := BlazeScript.How
const Harmed := preload("res://scripts/blaze_harm.gd")

var st: Node3D
var args: Dictionary
var blaze: Node3D
var air: BloomBlaze
var cam: Camera3D
## [seconds, what then]
var due := []
## [person, what is done to them each frame, seconds it began]
var folk := []
var clock := 0.0
var harmed: CanvasLayer
## millionths of a second each frame of it has taken
var took: Array[int] = []


static func run(studio: Node3D, a: Dictionary) -> void:
	var s = new()
	s.st = studio
	s.args = a
	await s._run()


func _run() -> void:
	_light()
	blaze = BlazeScript.new()
	st.add_child(blaze)
	blaze.set_process(false)
	air = blaze.air
	air.wall(Vector3(-40, -1, -40), Vector3(40, 0, 40))
	air.weather(Vector3(float(args.get("wind", "0.8")), 0, 0.3), float(args.get("rain", "0")))
	cam = Camera3D.new()
	st.add_child(cam)
	cam.near = 0.05
	cam.current = true
	_look(Vector3(0, 1.4, -4.2), Vector3(0, 1.0, 0), 40.0)
	var what: String = args.get("what", "shock")
	if not has_method("_" + what):
		print("nothing of that name: ", what)
		return
	call("_" + what)
	if args.has("eye"):
		var e: PackedStringArray = args["eye"].split(":")
		var l: PackedStringArray = args.get("at", "0:1:0").split(":")
		_look(Vector3(float(e[0]), float(e[1]), float(e[2])), Vector3(float(l[0]), float(l[1]), float(l[2])), float(args.get("fov", "40")))
	await _moments()


## Let it go on from one moment to the next, and take a picture of each.
func _moments() -> void:
	var at: PackedStringArray = args.get("t", "0.05,0.2,0.6").split(",")
	var pics := []
	for q in at:
		# (nothing is drawn while time only passes; the clock is this script's own)
		while clock < float(q) - 1e-4:
			_step()
		for i in 3:
			await st.get_tree().process_frame
		await RenderingServer.frame_post_draw
		pics.append(st.get_viewport().get_texture().get_image())
	took.sort()
	print("t=", args.get("t", ""), "  ", air.count(), "  half of the frames under ", took[took.size() / 2], " us, nine in ten under ", took[took.size() * 9 / 10])
	if not args.has("out"):
		return
	var cols := int(args.get("cols", str(mini(pics.size(), 2))))
	var size: Vector2i = pics[0].get_size()
	var rows := ceili(float(pics.size()) / cols)
	var all := Image.create(size.x * cols, size.y * rows, false, pics[0].get_format())
	for i in pics.size():
		all.blit_rect(pics[i], Rect2i(Vector2i.ZERO, size), Vector2i(i % cols, i / cols) * size)
	all.save_png(args["out"])
	args.erase("out")
	# (the engine never comes to an end if it is told to while it is still at its shaders)
	var made := -1
	var quiet := 0.0
	while quiet < 2.0:
		await st.get_tree().process_frame
		quiet += st.get_process_delta_time()
		var n := 0
		for k in [RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_CANVAS, RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_MESH, RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_SURFACE, RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_DRAW, RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_SPECIALIZATION]:
			n += RenderingServer.get_rendering_info(k)
		if n != made:
			made = n
			quiet = 0.0
	st.get_tree().quit()


func _step() -> void:
	for f in folk:
		f[1].call(f[0], clock)
	var was := Time.get_ticks_usec()
	for d in due:
		if d[0] >= clock - 1e-5 and d[0] < clock + STEP - 1e-5:
			d[1].call()
	blaze.go(STEP, cam.global_transform)
	took.append(Time.get_ticks_usec() - was)
	clock += STEP


func _then(t: float, f: Callable) -> void:
	due.append([t, f])


func _look(from: Vector3, to: Vector3, fov: float) -> void:
	cam.fov = fov
	cam.look_at_from_position(from, to)


## Light as the game has it, with its glow: noon, or with `night=1` hardly any.
func _light() -> void:
	var night := args.has("night")
	for n in st.get_children():
		if n is WorldEnvironment:
			var e: Environment = n.environment
			e.tonemap_mode = Environment.TONE_MAPPER_ACES
			e.tonemap_white = 7.0
			e.tonemap_exposure = 1.38 if night else 1.04
			e.glow_enabled = true
			e.glow_intensity = 0.62
			e.glow_bloom = 0.015
			e.glow_hdr_threshold = 1.35
			e.ssao_enabled = false
			e.background_color = Color(0.035, 0.05, 0.10) if night else Color(0.50, 0.66, 0.86)
		elif n is DirectionalLight3D:
			n.light_energy = 0.10 if night else 1.5
			if night:
				n.light_color = Color(0.6, 0.72, 1.0)
	RenderingServer.global_shader_parameter_set("sky_ambient", Vector3(0.026, 0.038, 0.082) if night else Vector3(0.27, 0.34, 0.48))
	RenderingServer.global_shader_parameter_set("sun_state", Vector4(0.4, 0.75, -0.5, 0.1 if night else 2.0))


# ------------------------------------------------------------- people, walls, words

func _person(at: Vector3, turn: float, id: int, who := 0) -> NpcRig:
	var r: NpcRig = st._rig()
	if who > 0:
		r.build_random(who, who % 2 == 0, "metro", 0.5, 30.0)
	else:
		r.build_reference()
	r.position = at
	r.rotation.y = deg_to_rad(turn)
	for i in 40:
		r.puppet(STEP, {})
	air.guest(id, r, {})
	return r


func _armed(r: NpcRig, kind: String, maker: String, deed: String, story := "") -> void:
	r.take_arms({"story": story, "maker": maker, "class": kind, "grade": args.get("grade", "2"), "seed": args.get("seed", "1")})
	Arms.pose(r, deed, args)
	r.show_arms(Vector2(1, 0))


## A block or so of something, to shoot at.
func _wall(a: Vector3, b: Vector3, col: Color) -> void:
	var m := MeshInstance3D.new()
	var x := BoxMesh.new()
	x.size = (b - a).abs()
	m.mesh = x
	var q := ShaderMaterial.new()
	q.shader = load("res://shaders/wall_test.gdshader")
	q.set_shader_parameter("col", col)
	m.material_override = q
	m.position = (a + b) * 0.5
	st.add_child(m)
	air.wall(a, b)


func _word(t: String, at: Vector3) -> void:
	if args.has("mute"):
		return
	var l := Label3D.new()
	l.text = t
	l.font_size = 28
	l.pixel_size = 0.0045
	l.outline_size = 8
	l.position = at
	l.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	st.add_child(l)


## A block of the world with a name, by what it is made of: for the marks.
func _some(kind: String) -> int:
	for i in range(1, 900):
		if BloomBlaze.made_of(i) == kind:
			return i
	return 1


func _weapon(kind: String, maker: String, more := {}) -> Dictionary:
	var r := NpcRig.new()
	st.add_child(r)
	r.take_arms({"class": kind, "maker": maker, "grade": args.get("grade", "2"), "seed": args.get("seed", "1")})
	var w: Dictionary = r.what_arms()
	r.queue_free()
	for k in more:
		w[k] = more[k]
	if args.has("hue"):
		w["hue"] = Color(args["hue"])
	return w


# ------------------------------------------------------------- current

func _charge() -> float:
	return float(args.get("charge", "0.9"))


## Between two points, as between the prongs of a stick, at four charges.
func _prongs() -> void:
	_look(Vector3(0, 1.25, -1.1), Vector3(0, 1.2, 0), 36.0)
	for i in 4:
		var x := (1.5 - i) * 0.21
		_wall(Vector3(x - 0.055, 1.02, 0.0), Vector3(x - 0.035, 1.20, 0.02), Color("7a7a84"))
		_wall(Vector3(x + 0.035, 1.02, 0.0), Vector3(x + 0.055, 1.20, 0.02), Color("7a7a84"))
		folk.append([null, func(_r, _t): air.gap(100 + i, Vector3(x - 0.045, 1.205, 0.01), Vector3(x + 0.045, 1.205, 0.01), [0.15, 0.4, 0.7, 1.0][i], BlazeScript.ELECTRIC)])


## Somebody holding one out in front of them.
func _stick() -> void:
	_look(Vector3(-1.2, 1.5, -2.1), Vector3(0.1, 1.15, -0.5), 42.0)
	var r := _person(Vector3.ZERO, 0, 2)
	_armed(r, args.get("class", "stick"), args.get("maker", "raijin"), "warn")
	folk.append([r, func(q: NpcRig, t: float):
		q.wield({"what": "warn", "t": 1.0 + t, "at": Vector3(0, 1.2, -4), "charge": _charge(), "sure": 0.95})
		q.puppet(STEP, {"gaze": Vector3(0, 1.4, -4)})
		q.show_arms(Vector2(1, 0))])


## And somebody touched with it.
func _shock() -> void:
	var part: String = args.get("part", "chest")
	var force := float(args.get("force", "0.7"))
	var bone: String = {"chest": "Chest", "head": "Head", "left forearm": "FArmL", "right thigh": "ThighR"}.get(part, "Chest")
	_look(Vector3(-1.3, 1.45, -2.5), Vector3(0, 0.95, 0), 42.0)
	var r := _person(Vector3.ZERO, float(args.get("turn", "10")), 2)
	var hit := {"t": -1.0}
	_then(0.0, func():
		hit["t"] = 0.0
		r.strike(bone, Vector3(0, 0, 1), 9.0)
		var at := r.global_transform * Vector3(0.05, {"head": 1.5, "left forearm": 0.95, "right thigh": 0.62}.get(part, 1.18), -0.17)
		blaze.take({"kind": "strike", "who": 2, "part": part, "dir": r.global_basis * Vector3(0, 0, 1), "force": force, "how": How.SHOCK, "at": at}))
	folk.append([r, func(q: NpcRig, t: float):
		q.puppet(STEP, {"mood": {"pain": 0.9, "surprise": 0.8}, "shock": clampf(1.1 - t * 0.7, 0.0, 1.0)})
		if hit["t"] >= 0.0:
			q.blown(How.SHOCK, force, hit["t"], {})
			hit["t"] += STEP])


## From one to the next.
func _chain() -> void:
	_look(Vector3(0, 1.8, -5.2), Vector3(0, 1.0, 0.4), 44.0)
	var at := [Vector3(1.9, 0, -0.6), Vector3(0, 0, 0.6), Vector3(-1.9, 0, -0.1)]
	for i in 3:
		_person(at[i], 0, 2 + i, 0 if i == 0 else 3 + i)
	_then(0.0, func():
		blaze.take({"kind": "arced", "by": 0, "path": PackedVector3Array([Vector3(3.4, 1.3, -1.4), at[0] + Vector3(0, 1.1, 0), at[1] + Vector3(0, 1.1, 0), at[2] + Vector3(0, 1.1, 0)]), "force": 1.6, "weapon": _weapon("arc", "raijin")})
		for i in 3:
			blaze.take({"kind": "strike", "who": 2 + i, "part": "chest", "dir": Vector3(-1, 0, 0), "force": 0.5, "how": How.SHOCK, "at": at[i] + Vector3(0.1, 1.1, -0.15)}))


## Wet ground, or iron: it does not stay where it was put.
func _rain() -> void:
	air.weather(Vector3(0.5, 0, 0), 0.8)
	_look(Vector3(-0.8, 1.7, -2.6), Vector3(0, 0.45, 0), 46.0)
	_shock_at(_person(Vector3.ZERO, 10, 2), 2)


func _shock_at(r: NpcRig, id: int) -> void:
	_then(0.0, func(): blaze.take({"kind": "strike", "who": id, "part": "belly", "dir": r.global_basis * Vector3(0, 0, 1), "force": 0.7, "how": How.SHOCK, "at": r.global_transform * Vector3(0.05, 1.05, -0.17)}))


# ------------------------------------------------------------- flashes

## One of each maker, at once, from the side; `class` and `hue` for all of them.
func _flashes() -> void:
	_look(Vector3(0, 0, -5.4), Vector3(0, 0, 0), 38.0)
	cam.position += Vector3(0, 40, 0)
	for i in 16:
		var at := Vector3((1.5 - i % 4) * 1.55 + 0.35, 40.0 + (1.5 - i / 4) * 0.92, 0)
		var w := _weapon(args.get("class", "carbine"), BlazeScript.MAKERS[i])
		w["action"] = int(args.get("action", str(w["action"])))
		w["maker"] = i
		_word(BlazeScript.MAKERS[i], at + Vector3(0.1, -0.36, 0))
		_then(0.0, func(): blaze._flash(w, at, Vector3(-1, 0, float(args.get("toward", "0"))), 0))


## One of them close to, from three sides at once.
func _flash() -> void:
	_look(Vector3(0, 40.0, -2.6), Vector3(0, 40, 0), 34.0)
	var w := _weapon(args.get("class", "rifle"), args.get("maker", "union"))
	for q in [[Vector3(0.75, 40.0, 0), Vector3(-1, 0, 0)], [Vector3(-0.35, 40.0, 0), Vector3(-0.6, 0, -0.8)], [Vector3(-1.0, 40.0, 0.4), Vector3(0, 0, -1)]]:
		_then(0.0, func(): blaze._flash(w, q[0], q[1], 0))


## Black powder.
func _powder() -> void:
	_look(Vector3(1.6, 1.7, -3.8), Vector3(-0.6, 1.2, 0), 48.0)
	var r := _person(Vector3(0.9, 0, 0), 90, 2)
	_armed(r, "scatter", args.get("maker", "hob"), "aim")
	_then(0.0, func():
		var at := r.global_transform * Vector3(0.02, 1.32, -0.85)
		blaze._flash(_weapon("scatter", args.get("maker", "hob")), at, Vector3(-1, 0, 0), 0))


## Somebody firing whatever is asked for, again and again.
func _fire() -> void:
	_look(Vector3(1.2, 1.55, -2.7), Vector3(-0.35, 1.15, 0), 48.0)
	var r := _person(Vector3(0.7, 0, 0), 90, 2)
	_armed(r, args.get("class", "rifle"), args.get("maker", "cinderlock"), "aim", args.get("story", ""))
	_wall(Vector3(-5.2, 0, -2), Vector3(-5, 3, 2), Color("8a8078"))
	var w: Dictionary = r.what_arms()
	var pace := float(args.get("pace", "0.5"))
	var shots := int(args.get("shots", "1"))
	for i in shots:
		_then(i * pace, func():
			var p: Dictionary = r.arm_points()
			var at: Vector3 = r.global_transform * p.get("muzzle", Vector3(0, 1.3, -0.8))
			var way := Vector3(-1, randf_range(-0.02, 0.02), randf_range(-0.02, 0.02)).normalized()
			var ends := []
			for k in int(w["pellets"]):
				var d := (way + Vector3(0, randf_range(-0.05, 0.05), randf_range(-0.05, 0.05)) * (1.0 if w["pellets"] > 1 else 0.0)).normalized()
				var to := at + d * ((at.x + 5.0) / -d.x)
				ends.append({"at": to, "normal": Vector3(1, 0, 0), "on": 1, "who": 0})
				blaze.take({"kind": "scar", "at": to, "normal": Vector3(1, 0, 0), "on": _some(args.get("on", "stone")), "how": w["how"], "size": 0.6})
			blaze.take({"kind": "fired", "by": 2, "from": at, "ends": ends, "charge": 0.0, "weapon": w})
			if int(w["action"]) in [BlazeScript.Act.BOLT, BlazeScript.Act.PUMP, BlazeScript.Act.LEVER]:
				_then(clock + 0.3, func(): blaze.take({"kind": "worked", "by": 2, "cue": BlazeScript.Cue.BOLT_BACK, "name": "", "at": at, "weapon": w})))
	if args.has("mag"):
		_then(0.0, func(): blaze.take({"kind": "worked", "by": 2, "cue": BlazeScript.Cue.MAG_OUT, "name": "", "at": Vector3.ZERO, "weapon": w}))
	folk.append([r, func(q: NpcRig, t: float):
		var since := fmod(t, pace) if t < pace * shots else 1.0
		q.wield({"what": "fire" if since < 0.4 else "aim", "t": since, "of": 0.0, "at": Vector3(0, 1.3, -9), "sure": 0.95, "shots": int(t / pace) + 1})
		q.puppet(STEP, {"gaze": Vector3(0, 1.3, -9)})
		q.show_arms(Vector2(1, 0))])


## What lies about afterwards: each kind of case, thrown on a floor.
func _cases() -> void:
	_look(Vector3(0, 0.75, -1.5), Vector3(0, 0.10, 0), 40.0)
	var kinds := ["case_short", "case_long", "case_large", "case_belt", "hull", "hull_blue", "hull_green", "bomb_case"]
	for i in kinds.size():
		for k in 6:
			_then(k * 0.05, func(): blaze._toss(kinds[i], Vector3((3.5 - i) * 0.24, 0.55, 0), Vector3(0.0, 0.8, -0.25)))


# ------------------------------------------------------------- on its way

## `look`: how it hurts, by name; it flies from the right to a wall on the left.
func _fly() -> void:
	var how: int = How[String(args.get("how", "plasma")).to_upper()]
	_look(Vector3(0, 1.6, -4.6), Vector3(0, 1.15, 0), 48.0)
	_wall(Vector3(-2.7, 0, -1.6), Vector3(-2.5, 3, 1.6), Color("8a8078"))
	var w := _weapon({How.BOW: "bow", How.BLAST: "thumper", How.FIRE: "flamer"}.get(how, "ray"), "visitor")
	w["how"] = how
	if not args.has("hue"):
		w["hue"] = {How.SHOCK: Color("8fd0ff"), How.FIRE: Color("ff8a2c"), How.COLD: Color("a8e4ff"), How.ACID: Color("a8dc28"), How.TOXIN: Color("9a58c8"), How.FORCE: Color("c0b8ff"), How.SONIC: Color("9affec")}.get(how, w["hue"])
	var speed := float(args.get("speed", {How.BOW: "20", How.BLAST: "12", How.FIRE: "15"}.get(how, "16")))
	var n := int(args.get("shots", "14" if how == How.FIRE else "1"))
	for i in n:
		_then(i * 0.08, func():
			var from := Vector3(2.4, 1.2, 0)
			var vel := Vector3(-1, randf_range(-0.03, 0.05), randf_range(-0.04, 0.04)).normalized() * speed
			var fall: float = {How.BOW: 7.0, How.BLAST: 13.0, How.FIRE: 2.4}.get(how, 0.0) if not args.has("flat") else 0.0
			blaze.take({"kind": "loosed", "id": 50 + i, "by": 0, "from": from, "vel": vel, "fall": fall, "weapon": w})
			if how != How.FIRE:
				blaze._flash(w, from, vel.normalized(), 0)
			var t := 4.9 / speed
			var to := from + vel * t + Vector3.DOWN * 0.5 * fall * t * t
			_then(clock + t, func():
				if how == How.BLAST:
					blaze.take({"kind": "landed", "id": 50 + i, "at": to, "normal": Vector3(1, 0, 0), "on": 1, "who": 0})
					blaze.take({"kind": "burst", "at": Vector3(to.x + 0.1, maxf(to.y, 0.2), to.z), "how": how, "size": 3.0})
				else:
					blaze.take({"kind": "landed", "id": 50 + i, "at": to, "normal": Vector3(1, 0, 0), "on": 1, "who": 0})
					blaze.take({"kind": "scar", "at": to, "normal": Vector3(1, 0, 0), "on": _some("stone"), "how": how, "size": 0.8})))


## Arrows in somebody who walks on.
func _arrows() -> void:
	_look(Vector3(-1.4, 1.4, -2.4), Vector3(0, 1.0, 0), 42.0)
	var r := _person(Vector3.ZERO, 0, 2)
	var w := _weapon("bow", "hob")
	for i in 4:
		var at: Vector3 = [Vector3(0.1, 1.15, -0.22), Vector3(-0.18, 1.30, -0.2), Vector3(0.12, 0.55, -0.2), Vector3(0.0, 1.62, -0.24)][i]
		_then(i * 0.05, func():
			blaze.take({"kind": "loosed", "id": 70 + i, "by": 0, "from": at + Vector3(0.6 - i * 0.3, 0.2, -2.5), "vel": Vector3(-0.6 + i * 0.3, -0.2, 2.5).normalized() * 40.0, "fall": 7.0, "weapon": w}))
		_then(i * 0.05 + 0.06, func(): blaze.take({"kind": "landed", "id": 70 + i, "at": at, "normal": Vector3(0, 0, -1), "on": 0, "who": 2}))
	folk.append([r, func(q: NpcRig, _t: float): q.puppet(STEP, {"vel": Vector3(0, 0, -1.2), "mood": {"pain": 0.6}})])


## A beam that is held on something and moved.
func _beam() -> void:
	_look(Vector3(0, 1.6, -4.6), Vector3(0, 1.1, 0), 48.0)
	_wall(Vector3(-2.7, 0, -1.6), Vector3(-2.5, 3, 1.6), Color("8a8078"))
	var w := _weapon("emitter", args.get("maker", "husbandry"))
	for i in 40:
		_then(i * 0.1, func():
			var from := Vector3(2.4, 1.2, 0)
			var to := Vector3(-2.5, 1.0 + i * 0.02, 0.4 * sin(i * 0.3))
			blaze.take({"kind": "scar", "at": to, "normal": Vector3(1, 0, 0), "on": _some("stone"), "how": How.BEAM, "size": 0.3})
			blaze.take({"kind": "fired", "by": 9, "from": from, "ends": [{"at": to, "normal": Vector3(1, 0, 0), "on": 1, "who": 0}], "charge": 0.0, "weapon": w}))


func _rail() -> void:
	_look(Vector3(0, 1.7, -5.2), Vector3(0, 1.2, 0), 50.0)
	_wall(Vector3(-3.2, 0, -1.6), Vector3(-3.0, 3, 1.6), Color("8a8078"))
	var w := _weapon("rail", "visitor")
	_then(0.0, func():
		var to := Vector3(-3.0, 1.3, 0)
		blaze.take({"kind": "scar", "at": to, "normal": Vector3(1, 0, 0), "on": _some("stone"), "how": w["how"], "size": 1.5})
		blaze.take({"kind": "fired", "by": 9, "from": Vector3(2.8, 1.2, 0), "ends": [{"at": to, "normal": Vector3(1, 0, 0), "on": 1, "who": 0}], "charge": 0.0, "weapon": w}))


# ------------------------------------------------------------- where it arrives

func _blast() -> void:
	_look(Vector3(0, 2.6, -8.5), Vector3(0, 1.0, 0), 50.0)
	_person(Vector3(2.6, 0, 0.4), 20, 2)
	_then(0.0, func():
		blaze.take({"kind": "burst", "at": Vector3(0, 0.25, 0), "how": How.BLAST, "size": float(args.get("size", "3"))})
		blaze.take({"kind": "scar", "at": Vector3(0, 0, 0), "normal": Vector3.UP, "on": _some("soil"), "how": How.BLAST, "size": float(args.get("size", "3")) * 0.5}))


## A bullet in each kind of block.
func _hits() -> void:
	_look(Vector3(0, 1.0, -3.4), Vector3(0, 1.0, 0), 50.0)
	var kinds := ["stone", "wood", "metal", "glass", "soil", "leaves", "water"]
	for i in kinds.size():
		var x := (3 - i) * 0.62
		_wall(Vector3(x - 0.28, 0.4, 0), Vector3(x + 0.28, 1.6, 0.3), BloomBlaze.tone(_some(kinds[i])))
		_word(kinds[i], Vector3(x, 0.25, 0))
		_then(0.0, func(): blaze.take({"kind": "scar", "at": Vector3(x, 1.0, 0), "normal": Vector3(0, 0, -1), "on": _some(kinds[i]), "how": How[String(args.get("how", "gun")).to_upper()], "size": float(args.get("size", "0.7"))}))


## Everything that can be left on a wall.
func _scars() -> void:
	_look(Vector3(0, 1.45, -4.0), Vector3(0, 1.45, 0), 50.0)
	_wall(Vector3(-3, 0, 0), Vector3(3, 3, 0.3), Color(args.get("wall", "8a8078")))
	var hows := ["GUN", "HEAVY", "SHOT", "EDGE", "CLUB", "CRUSH", "WHIP", "SHOCK", "FIRE", "COLD", "ACID", "PLASMA", "BEAM", "SONIC", "FORCE", "TOXIN", "BLAST"]
	var on := _some(args.get("on", "stone"))
	for i in hows.size():
		var at := Vector3((2.5 - i % 6) * 0.86, 2.35 - (i / 6) * 0.95, 0)
		_word(hows[i].to_lower(), at + Vector3(0, -0.42, -0.02))
		_then(0.0, func(): blaze.take({"kind": "scar", "at": at, "normal": Vector3(0, 0, -1), "on": on, "how": How[hows[i]], "size": 0.5 if hows[i] == "BLAST" else 0.8}))


## Somebody for each kind of harm, struck at once.
func _struck() -> void:
	var hows: PackedStringArray = String(args.get("how", "blunt,edge,point,gun,whip,crush")).to_upper().split(",")
	var n := hows.size()
	_look(Vector3(0, 1.4, -1.6 - n * 0.62), Vector3(0, 0.95, 0), 48.0)
	for i in n:
		var x := ((n - 1) * 0.5 - i) * 0.95
		var r := _person(Vector3(x, 0, 0), 12, 2 + i)
		_word(hows[i].to_lower(), Vector3(x, 0.05, -0.5))
		var how: int = How[hows[i]]
		_then(0.0, func():
			r.strike("Chest", Vector3(0, 0, 1), 16.0)
			blaze.take({"kind": "strike", "who": 2 + i, "part": "chest", "dir": Vector3(0.2, 0, 1).normalized(), "force": 0.6, "how": how, "at": Vector3(x - 0.03, 1.15, -0.2)}))
		folk.append([r, func(q: NpcRig, t: float):
			q.puppet(STEP, {"mood": {"pain": 0.7}})
			q.blown(how, 0.6, t, {})])


## Burning, frozen, being eaten through, numb: what goes on.
func _woe() -> void:
	_look(Vector3(0, 1.35, -4.4), Vector3(0, 0.95, 0), 44.0)
	var all := [{"alight": 1.0}, {"alight": 0.35}, {"chill": 1.0}, {"acid": 1.0}, {"limp": 1.0}]
	if args.has("only"):
		all = [{String(args["only"]): float(args.get("v", "1"))}]
		_look(Vector3(0, 1.35, -3.0), Vector3(0, 1.05, 0), 44.0)
	for i in all.size():
		var x := ((all.size() - 1) * 0.5 - i) * 0.95
		var r := _person(Vector3(x, 0, 0), 12, 2 + i)
		air.guest(2 + i, r, all[i])
		_word(str(all[i]), Vector3(x, 0.05, -0.5))
		folk.append([r, func(q: NpcRig, _t: float):
			q.puppet(STEP, {"mood": {"pain": 0.8}, "act": "Tremble"})
			q.blown(-1, 0.0, 9.0, all[i])])


## Those who were put together, one of each class (`class=nandroid,labor`), struck at once by `how=club` (and `off=1`: an arm goes with
## it), as the simulation would say it: what they are cased in first, and then the blow.
func _iron() -> void:
	var v: PackedStringArray = String(args.get("class", "nandroid,fembot,basic,labor,misc")).split(",")
	var hows: PackedStringArray = String(args.get("how", "club")).to_upper().split(",")
	var n := v.size()
	_look(Vector3(0, 1.4, -1.8 - n * 0.70), Vector3(0, 0.95, 0), 48.0)
	const OF := {"nandroid": [0, "f4ece0", "d8b868"], "fembot": [1, "d8b8a8", "c58a34"], "basic": [2, "c8c4b8", "2e2219"], "labor": [3, "c89030", "a8701c"], "misc": [4, "6a8a6a", "3a3a20"]}
	for i in n:
		var x := ((n - 1) * 0.5 - i) * 1.15
		var q: Array = OF[v[i]]
		var how: int = How[hows[mini(i, hows.size() - 1)]]
		var off := args.has("off")
		var r := _droid(Vector3(x, 0, 0), 14, 2 + i, v[i], "right_arm" if off else "")
		_word(v[i], Vector3(x, 0.05, -0.6))
		var at := Vector3(x - 0.03, 1.12, -0.2)
		var way := Vector3(0.2, 0, 1).normalized()
		_then(0.0, func():
			var e := {"kind": "rent", "who": 2 + i, "part": "chest", "at": at, "dir": way, "force": 0.6, "how": how, "skin": q[0], "hue": Color(q[1]), "gives": true, "off": false}
			blaze.take(e)
			blaze.take({"kind": "leak", "at": at, "dir": -way, "amount": 0.6, "hue": Color(q[2]), "lands": []})
			blaze.take({"kind": "strike", "who": 2 + i, "part": "chest", "dir": way, "force": 0.6, "how": how, "at": at})
			if off:
				blaze.take(e.merged({"off": true, "at": r.global_transform * Vector3(0.2, 1.3, 0)}, true)))
		var woe := {"torn_ar": 1.0} if off else {}
		air.guest(2 + i, r, woe)
		folk.append([r, func(p: NpcRig, t: float):
			p.puppet(STEP, {"mood": {"pain": 0.7}})
			p.blown(how, 0.6, t, woe)])


## Current that has hold of each of them and is not letting go.
func _seize() -> void:
	var v: PackedStringArray = String(args.get("class", "nandroid,fembot,basic,labor,misc")).split(",")
	var n := v.size()
	_look(Vector3(0, 1.4, -1.8 - n * 0.70), Vector3(0, 0.95, 0), 48.0)
	var woe := {"fit": float(args.get("fit", "0.9")), "smoke": float(args.get("smoke", "0.3"))}
	for i in n:
		var x := ((n - 1) * 0.5 - i) * 1.15
		var r := _droid(Vector3(x, 0, 0), 14, 2 + i, v[i], "")
		_word(v[i], Vector3(x, 0.05, -0.6))
		air.guest(2 + i, r, woe)
		r.suffer(woe)
		folk.append([r, func(p: NpcRig, t: float):
			p.puppet(STEP, {"mood": {"pain": 0.9, "fear": 0.8}, "shock": 0.8})
			p.blown(How.SHOCK, 0.8, t, woe)])


func _droid(at: Vector3, turn: float, id: int, of: String, lose: String) -> NpcRig:
	var r: NpcRig = st._rig()
	r.build_droid({"class": of, "model": args.get("model", "0"), "grade": args.get("grade", "4"), "seed": "1", "lose": lose, "wear": "nanuniform,lobecap" if of == "nandroid" else ""})
	r.position = at
	r.rotation.y = deg_to_rad(turn)
	for i in 40:
		r.puppet(STEP, {})
	air.guest(id, r, {})
	return r


## Ten people at one another, with one of each kind: how long does a frame of all that take?
func _fight() -> void:
	_look(Vector3(0, 3.4, -8.6), Vector3(0, 0.9, 0), 58.0)
	var all := [["rifle", "union", 0.25], ["smg", "hob", 0.085], ["rotary", "eisenbart", 0.05], ["shotgun", "cinderlock", 0.7], ["arc", "raijin", 0.10], ["flamer", "gutter", 0.10], ["emitter", "husbandry", 0.10], ["ray", "visitor", 0.3], ["scatter", "hob", 1.4], ["thumper", "tarnish", 1.1]]
	for i in 10:
		var side: float = 1.0 if i % 2 == 0 else -1.0
		var r := _person(Vector3(3.0 * side, 0, (i / 2 - 1.5) * 1.15), 90.0 * side, 2 + i, 0 if i == 0 else 3 + i)
		_armed(r, all[i][0], all[i][1], "aim")
		air.guest(2 + i, r, {"alight": 0.8} if i == 3 else ({"chill": 0.8} if i == 4 else {}))
		for k in int(6.0 / all[i][2]):
			_then(k * float(all[i][2]) + i * 0.03, _fires.bind(r, i, k, side))
		folk.append([r, func(q: NpcRig, t: float):
			q.wield({"what": "aim", "t": 1.0 + t, "at": Vector3(-3.0 * side, 1.2, q.position.z), "sure": 0.9})
			q.puppet(STEP, {"gaze": Vector3(-3.0 * side, 1.4, q.position.z)})
			q.show_arms(Vector2(1, 0))])


func _fires(r: NpcRig, i: int, k: int, side: float) -> void:
	var w: Dictionary = r.what_arms()
	var how: int = w["how"]
	var other: int = 2 + (i + 1 if i % 2 == 0 else i - 1)
	var at: Vector3 = r.global_transform * (r.arm_points().get("muzzle", Vector3(0, 1.3, -0.8)) as Vector3)
	var to := Vector3(-2.8 * side, randf_range(0.6, 1.5), r.position.z + randf_range(-0.2, 0.2))
	var vel := (to - at).normalized() * 17.0
	var hit := {"kind": "strike", "who": other, "part": "chest", "dir": vel.normalized(), "force": 0.4, "how": how, "at": to}
	var c: int = w["class"]
	if c == BlazeScript.Kind.ARC:
		blaze.take({"kind": "arced", "by": 2 + i, "path": PackedVector3Array([at, to, to + Vector3(0, 0, 1.1)]), "force": 1.0, "weapon": w})
	elif c in [BlazeScript.Kind.FLAMER, BlazeScript.Kind.RAY, BlazeScript.Kind.THUMPER]:
		var id := 1000 * i + k
		blaze.take({"kind": "loosed", "id": id, "by": 2 + i, "from": at, "vel": vel, "fall": 0.0, "weapon": w})
		blaze._flash(w, at, vel.normalized(), 2 + i)
		_then(clock + at.distance_to(to) / 17.0, blaze.take.bind({"kind": "landed", "id": id, "at": to, "normal": -vel.normalized(), "on": 0, "who": other}))
		if how == How.BLAST:
			_then(clock + at.distance_to(to) / 17.0, blaze.take.bind({"kind": "burst", "at": to, "how": how, "size": 2.0}))
	else:
		var ends := []
		for q in int(w["pellets"]):
			var end := to + Vector3(-0.4 * side, randf_range(-0.3, 0.3), randf_range(-0.3, 0.3))
			ends.append({"at": end, "normal": Vector3(side, 0, 0), "on": 1, "who": 0})
			blaze.take({"kind": "scar", "at": Vector3(to.x, 0, end.z), "normal": Vector3.UP, "on": _some("stone"), "how": how, "size": 0.5})
		blaze.take({"kind": "fired", "by": 2 + i, "from": at, "ends": ends, "charge": 0.0, "weapon": w})
	blaze.take(hit)


# ------------------------------------------------------------- from inside

## One's own weapon, as one sees it: `do=fire` (shots, pace) or `do=warn` and `charge`.
func _own() -> void:
	var lens := Vector2(1.45, 0.92)
	var eye := 1.52
	var r: NpcRig = st._rig()
	r.build_reference()
	r.only_arms(lens)
	print(r.take_arms({"story": args.get("story", ""), "maker": args.get("maker", "cinderlock"), "class": args.get("class", "rifle"), "grade": args.get("grade", "2"), "seed": args.get("seed", "1")}))
	cam.fov = 90.0
	cam.transform = Transform3D(Basis.IDENTITY, Vector3(0, eye, 0))
	_wall(Vector3(-3, 0, -9), Vector3(3, 3.4, -8.5), Color("8a8078"))
	_person(Vector3(0.9, 0, -5.5), 180, 2)
	var w: Dictionary = r.what_arms()
	var what: String = args.get("do", "fire")
	var pace := float(args.get("pace", "0.5"))
	var shots := int(args.get("shots", "1"))
	var before := 0.6
	var show := func(q: NpcRig, t: float) -> void:
		var since := fmod(t, pace) if t < pace * shots else 9.0
		var g := {"what": what if what != "fire" else ("fire" if since < 0.45 else "aim"), "t": since if what == "fire" else before + t, "at": Vector3(0, eye, -9), "eye": Vector3(0, eye, 0), "sight": float(args.get("sight", "0")), "sure": 0.95, "charge": _charge() if what != "fire" else 0.0, "shots": int(t / pace) + 1}
		q.wield(g)
		q.puppet(STEP, {"gaze": Vector3(0, eye, -9)})
		q.show_arms(lens)
		var p: Dictionary = q.arm_points()
		air.own(cam.global_transform, Transform3D(Basis.IDENTITY, Vector3(0, -eye, 0)), false, p.merged({"charge": g["charge"], "load": 9}))
	for i in 40:
		r.wield({"what": "aim" if what == "fire" else "ready", "t": i * STEP, "at": Vector3(0, eye, -9), "eye": Vector3(0, eye, 0), "sight": float(args.get("sight", "0")), "sure": 0.95})
		r.puppet(STEP, {"gaze": Vector3(0, eye, -9)})
	folk.append([r, show])
	if what == "fire":
		for i in shots:
			_then(i * pace, func():
				show.call(r, i * pace)
				var e: Array = air.ends(null, 1)
				blaze.flash(w, e[0], e[1])
				blaze.take({"kind": "fired", "by": 1, "from": e[0], "ends": [{"at": Vector3(0.05, 1.5, -8.5), "normal": Vector3(0, 0, 1), "on": 1, "who": 0}], "charge": 0.0, "weapon": w})
				blaze.take({"kind": "scar", "at": Vector3(0.05, 1.5, -8.5), "normal": Vector3(0, 0, 1), "on": _some("stone"), "how": w["how"], "size": 0.8}))

## What one sees of it oneself: `of` current, fire, frost, sour, blast, sonic, venom, knock; `v` how much.
func _screen() -> void:
	_look(Vector3(0, 1.55, -3.4), Vector3(0, 1.2, 0), 75.0)
	_wall(Vector3(-4, 0, 2.5), Vector3(-1.2, 2.6, 3), Color("8a8078"))
	_wall(Vector3(1.4, 0, 2.0), Vector3(4, 3.2, 3), Color("8a6238"))
	_person(Vector3(0.3, 0, 0), 5, 2)
	_person(Vector3(-1.2, 0, 1.0), -20, 3, 4)
	var h: CanvasLayer = Harmed.new()
	st.add_child(h)
	h.set_process(false)
	# (several of them, one for each moment that is asked for)
	var of: PackedStringArray = String(args.get("of", "current")).split(",")
	var each := float(args.get("each", "0.1"))
	folk.append([null, func(_r, t: float):
		for k in Harmed.LEFT:
			h.hold(k, 0.0, t + 3.0)
		h.hold(of[clampi(int(t / each), 0, of.size() - 1)], float(args.get("v", "0.7")), t + 3.0)])


## Any of the mixtures by its name, by itself: `name`, `k`, `hue`, `lean` up from the side it is thrown to.
func _mix() -> void:
	_look(Vector3(0, 1.3, -2.4), Vector3(0, 1.2, 0), 46.0)
	var v: PackedStringArray = String(args.get("name", "touch")).split(",")
	for i in v.size():
		var at := Vector3(((v.size() - 1) * 0.5 - i) * float(args.get("gap", "0.8")), 1.1, 0)
		_word(v[i], at + Vector3(0, -0.45, 0))
		_then(0.0, func(): blaze._toss(v[i], at, Vector3(-cos(deg_to_rad(float(args.get("lean", "60")))), sin(deg_to_rad(float(args.get("lean", "60")))), 0), Color(args.get("hue", "ffd890")), float(args.get("k", "1")), 0, _some("stone")))


## One mark by itself.
func _mark() -> void:
	_wall(Vector3(-2, 0, 0), Vector3(2, 3, 0.3), Color("8a8078"))
	_look(Vector3(0, 1.3, -1.6), Vector3(0, 1.3, 0), 40.0)
	_then(0.0, func(): air.mark(null, args.get("name", "hole"), Vector3(0, 1.3, 0), Vector3(0, 0, -1), 1, float(args.get("size", "0.5")), Color("8a8078"), 60.0))
