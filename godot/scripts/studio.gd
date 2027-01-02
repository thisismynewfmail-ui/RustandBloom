extends Node3D
## Turntable and contact-sheet renderer for judging characters.
## Run: godot --path godot res://scenes/studio.tscn -- mode=turn out=/tmp/x.png

const Cards := preload("res://scripts/studio_cards.gd")
const Strip := preload("res://scripts/studio_strip.gd")
const Arms := preload("res://scripts/studio_arms.gd")
const Reels := preload("res://scripts/studio_reels.gd")
const Droids := preload("res://scripts/studio_droids.gd")
const Mill := preload("res://scripts/studio_mill.gd")

var args := {}
var shots := 0


func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		var kv := a.split("=", true, 1)
		args[kv[0]] = kv[1] if kv.size() > 1 else "1"
	# real=1: everybody the way they are in the realism mode (real=street: as finely as in a street full of them)
	if args.has("real"):
		NpcRig.realism(true, 0 if args["real"] == "street" else 2)
	_stage()
	match args.get("mode", "turn"):
		"turn": _turn()
		"crowd": _crowd()
		"face": _face()
		"hats": _hats()
		"match": _match()
		"strip": _strip()
		"acts": _acts()
		"moods": _moods()
		"ages": _ages()
		"marks": _marks()
		"cards": await Cards.fill(self, args)
		"hud": await Cards.hud(self, args)
		"dresses": _dresses()
		"arms": Arms.fill(self, args)
		"own": Arms.own(self, args)
		"blaze": await preload("res://scripts/studio_blaze.gd").run(self, args)
		"reels": Reels.fill(self, args)
		"watch": _watch()
		"droids": Droids.fill(self, args)
		"mill": Mill.fill(self, args)
		"pressed": await preload("res://scripts/studio_pressed.gd").fill(self, args)
		"noise": await preload("res://scripts/studio_noise.gd").run(self, args)
		"hall": await preload("res://scripts/studio_hall.gd").fill(self, args)
		"works": await preload("res://scripts/studio_works.gd").fill(self, args)
		"parts", "icons", "lying", "held", "goods", "shelf": await preload("res://scripts/studio_parts.gd").fill(self, args)
	for i in 6:
		await get_tree().process_frame
	if args.has("out"):
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png(args["out"])
		get_tree().quit()


func _stage() -> void:
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.67, 0.79, 0.98)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_DISABLED
	env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	env.ssao_enabled = true
	env.ssao_radius = 0.35
	env.ssao_intensity = 1.6
	env.ssao_light_affect = 0.4
	var we := WorldEnvironment.new()
	we.environment = env
	add_child(we)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-46, float(args.get("sun", "152")), 0)
	sun.light_energy = 0.72
	sun.light_color = Color(1.0, 0.96, 0.88)
	sun.shadow_enabled = true
	sun.directional_shadow_max_distance = 30
	add_child(sun)
	var g := MeshInstance3D.new()
	var pm := PlaneMesh.new()
	pm.size = Vector2(60, 60)
	g.mesh = pm
	var gm := ShaderMaterial.new()
	gm.shader = load("res://shaders/ground_test.gdshader")
	g.material_override = gm
	add_child(g)


func _rig() -> NpcRig:
	var r := NpcRig.new()
	var m := ShaderMaterial.new()
	m.shader = load("res://shaders/person.gdshader")
	m.set_shader_parameter("shadow_relief", 0.30)
	r.body_material = m
	var f: ShaderMaterial = m.duplicate()
	f.set_shader_parameter("shadow_relief", 0.72)
	r.face_material = f
	add_child(r)
	return r


func _camera(pos: Vector3, look: Vector3, fov: float) -> void:
	var c := Camera3D.new()
	add_child(c)
	c.fov = fov
	c.look_at_from_position(pos, look)
	c.current = true


## Front, three-quarter, side and back of the reference woman.
func _turn() -> void:
	var angles := [0.0, 38.0, 90.0, 180.0]
	for i in angles.size():
		var r := _rig()
		r.build_reference()
		r.rest_pose(0.16)
		r.position = Vector3((i - 1.5) * 1.02, 0, 0)
		# rigs face -Z; the camera sits at -Z looking back
		r.rotation_degrees.y = angles[i]
		if i == 0:
			print("triangles: ", r.triangles())
	var z := float(args.get("zoom", "1"))
	if args.has("head"):
		_camera(Vector3(0.0, 1.50, -4.6), Vector3(0, 1.36, 0), 17.0 if not args.has("narrow") else 9.0)
	else:
		_camera(Vector3(0, 1.35, -5.6 / z), Vector3(0, 0.86, 0), 26.0)


## Same framing as NPC_refs/front495.png and sides.jpg, for overlaying.
func _match() -> void:
	for i in 3:
		var r := _rig()
		r.build_reference()
		r.rest_pose(0.16)
		r.position.x = (1 - i) * 1.55
		r.rotation_degrees.y = [0.0, -90.0, 180.0][i]
	_camera(Vector3(0, 2.15, -5.4), Vector3(0, 0.80, 0), 24.0)


## Portraits: one face, many moods.
func _face() -> void:
	var r := _rig()
	r.build_reference()
	r.rest_pose(0.16)
	r.rotation_degrees.y = float(args.get("yaw", "0"))
	_camera(Vector3(0, 1.45, -3.0), Vector3(0, 1.40, 0), 14.0)


## Every kind of hat over three ways of wearing hair.
func _hats() -> void:
	var names := ["beret", "strawhat", "fedora", "tophat", "ballcap", "beanie", "bonnet", "coif", "kettlehelm"]
	var first := int(args.get("cut", "0"))
	for i in names.size() * 2:
		var r := _rig()
		var col := i % names.size()
		var row := i / names.size()
		r.build_hatted(names[col], first + row)
		r.rest_pose(0.16)
		r.position = Vector3((col - 4) * 0.80, (1 - row) * 0.84, (1 - row) * 0.9)
		r.rotation_degrees.y = -18.0
	_camera(Vector3(0, 1.98, -8.6), Vector3(0, 1.93, 0), 27.0)


func _crowd() -> void:
	var tags := ["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu"]
	var s := int(args.get("seed", "1"))
	for i in 18:
		var r := _rig()
		var col := i % 9
		var row := i / 9
		var t: String = args.get("tag", tags[col])
		r.build_random(s * 100 + i, row == 1, t, randf_range(0.1, 0.95) if not args.has("wealth") else float(args["wealth"]), 20.0 + (i * 13) % 45)
		r.rest_pose(0.16)
		r.position = Vector3((col - 4) * 1.0, 0, row * 2.3)
		r.rotation_degrees.y = -14.0 + (i * 37) % 28
	_camera(Vector3(0, 2.3, -7.4), Vector3(0, 0.92, 0.6), 40.0)


const STRIPS := {
	"walk": [{"speed": 1.35, "span": 1.05, "view": 90.0}, {"speed": 1.35, "span": 1.05, "view": 0.0}, {"speed": 1.35, "span": 1.05, "view": 180.0}],
	"run": [{"speed": 4.2, "span": 0.72, "view": 90.0}, {"speed": 4.2, "span": 0.72, "view": 25.0}, {"speed": 4.2, "span": 0.72, "view": 180.0}],
	"low": [{"stance": "crouch", "speed": 0.9, "span": 1.1, "view": 70.0}, {"stance": "crawl", "speed": 0.7, "span": 1.1, "view": 70.0}, {"stance": "climb", "span": 1.3, "view": 140.0, "warm": 1.5}],
	"hurt": [{"strike": "Chest", "dir": Vector3(0.2, 0, 1), "force": 40.0, "span": 1.2, "view": 35.0, "mood": {"pain": 0.8}}, {"strike": "Head", "dir": Vector3(0.1, 0, 1), "force": 26.0, "span": 1.2, "view": 35.0, "mood": {"pain": 0.9}, "ruined_r": 1.0}, {"speed": 0.8, "hurt_lleg": 0.8, "span": 1.3, "view": 40.0, "mood": {"pain": 0.6}}],
	"rest": [{"stance": "sit", "view": 60.0, "span": 3.0}, {"stance": "floor", "view": 60.0, "span": 3.0}, {"stance": "side", "seat": 0.0, "view": 60.0, "span": 3.0}],
	"air": [{"stance": "swim", "speed": 1.0, "view": 80.0, "span": 1.6, "lift": 0.6}, {"stance": "hang", "view": 30.0, "span": 2.4, "lift": 0.5}, {"stance": "fall", "view": 40.0, "span": 1.4, "lift": 0.6}],
	# feelings let out with the whole body (`passion.rs`), three to a picture
	"joy": [{"act": "Bounce", "mood": {"joy": 0.7}, "span": 0.8, "view": 30.0}, {"act": "Leap", "mood": {"joy": 1.0}, "span": 2.3, "view": 30.0, "warm": 0.05}, {"act": "Twirl", "mood": {"joy": 0.8}, "span": 1.5, "view": 20.0, "warm": 0.05}],
	"love": [{"act": "Coy", "mood": {"love": 0.8}, "span": 3.0, "view": 25.0}, {"act": "Swoon", "mood": {"love": 0.9}, "span": 3.4, "view": 25.0, "warm": 0.05}, {"act": "Preen", "mood": {"pride": 0.8}, "span": 4.0, "view": 25.0}],
	"sad": [{"act": "Droop", "mood": {"sadness": 0.7}, "span": 4.0, "view": 40.0}, {"act": "WipeTears", "mood": {"sadness": 0.8}, "span": 2.4, "view": 25.0, "warm": 0.05}, {"act": "Wail", "stance": "kneel", "mood": {"grief": 0.9}, "span": 2.6, "view": 40.0}],
	"despair": [{"act": "Despair", "stance": "crawl", "mood": {"sadness": 1.0}, "span": 3.2, "view": 60.0}, {"act": "HoldHead", "stance": "floor", "mood": {"sadness": 0.9}, "span": 3.0, "view": 40.0}, {"act": "HugSelf", "stance": "side", "seat": 0.0, "mood": {"sadness": 1.0}, "span": 3.0, "view": 60.0}],
	"rage": [{"act": "Stomp", "mood": {"anger": 0.8}, "span": 2.0, "view": 35.0, "warm": 0.05}, {"act": "Rage", "mood": {"anger": 1.0}, "span": 2.2, "view": 35.0, "warm": 0.05}, {"act": "TearHair", "mood": {"anger": 0.9}, "span": 2.0, "view": 25.0}],
	"cross": [{"act": "Tap", "mood": {"anger": 0.5}, "span": 1.2, "view": 30.0}, {"act": "Fume", "mood": {"anger": 0.7}, "span": 2.0, "view": 30.0}, {"act": "KickDirt", "mood": {"anger": 0.6}, "span": 1.3, "view": 60.0, "warm": 0.05}],
	"fear": [{"act": "Tremble", "mood": {"fear": 0.8}, "span": 1.0, "view": 25.0}, {"act": "BackOff", "mood": {"fear": 0.8}, "span": 2.0, "view": 60.0, "warm": 0.05}, {"act": "Rock", "stance": "floor", "mood": {"fear": 1.0}, "span": 2.4, "view": 50.0}],
	"shame": [{"act": "HideFace", "mood": {"shame": 0.9}, "span": 3.0, "view": 25.0}, {"act": "Gasp", "mood": {"surprise": 1.0}, "span": 1.6, "view": 25.0, "warm": 0.05}, {"act": "Retch", "mood": {"disgust": 0.9}, "span": 2.4, "view": 60.0, "warm": 0.05}],
	"dull": [{"act": "Slouch", "mood": {"boredom": 0.7}, "span": 6.0, "view": 25.0}, {"act": "Sigh", "mood": {"boredom": 0.6}, "span": 2.8, "view": 25.0, "warm": 0.05}, {"act": "Fidget", "mood": {"shame": 0.5}, "span": 3.0, "view": 25.0}],
	"glad": [{"act": "FistPump", "mood": {"joy": 0.8, "pride": 0.6}, "span": 1.0, "view": 25.0, "warm": 0.05}, {"act": "Cheer", "mood": {"joy": 0.9}, "span": 1.0, "view": 25.0}, {"act": "Laugh", "mood": {"joy": 0.9}, "span": 0.7, "view": 25.0}],
	"held": [{"act": "Pound", "mood": {"fear": 0.7}, "span": 1.0, "view": 60.0, "reach": Vector3(0, 1.2, -0.55)}, {"act": "Beg", "stance": "kneel", "mood": {"fear": 0.8}, "span": 2.4, "view": 40.0}, {"act": "Claw", "mood": {"fear": 0.8}, "span": 1.4, "view": 60.0, "reach": Vector3(0, 0.8, -0.5)}],
	"iron": [{"act": "Collar", "mood": {"surprise": 0.6, "fear": 0.4}, "span": 2.0, "view": 25.0}, {"act": "Heave", "mood": {"anger": 0.7}, "span": 1.4, "view": 60.0, "reach": Vector3(0, 1.15, -0.45)}, {"act": "Dizzy", "mood": {"surprise": 0.4}, "span": 2.4, "view": 25.0}],
	# the same walk in four states of mind
	"gait": [{"speed": 1.3, "span": 1.05, "view": 80.0, "mood": {"joy": 0.95}}, {"speed": 0.8, "span": 1.3, "view": 80.0, "mood": {"sadness": 0.95}}, {"speed": 1.7, "span": 0.95, "view": 80.0, "mood": {"anger": 0.95}}],
	"gait2": [{"speed": 1.2, "span": 1.05, "view": 80.0, "mood": {"fear": 0.95}}, {"speed": 0.9, "span": 1.2, "view": 80.0, "mood": {"shame": 0.95}}, {"speed": 1.2, "span": 1.05, "view": 80.0, "mood": {"pride": 0.95}}],
	"down": [{"stance": "kneel", "view": 50.0, "span": 3.0}, {"stance": "lie", "seat": 0.0, "view": 60.0, "span": 3.0}, {"stance": "down", "seat": 0.0, "view": 60.0, "span": 3.0}],
	# what androids do, and people may (`droid=nandroid lose=left_leg` for whoever is to do it)
	"service": [{"act": "Curtsy", "span": 2.4, "view": 25.0, "warm": 0.05}, {"act": "Shelve", "span": 3.0, "view": 40.0, "warm": 0.05, "reach": Vector3(0.1, 1.3, -0.55)}, {"act": "Dust", "span": 2.0, "view": 40.0, "reach": Vector3(0.1, 1.2, -0.5)}],
	"parts": [{"act": "SeeHand", "span": 4.2, "view": 25.0, "warm": 0.05}, {"act": "TryArm", "span": 5.4, "view": 25.0, "warm": 0.05}, {"act": "OffArm", "span": 3.7, "view": 25.0, "warm": 0.05}],
	"head": [{"act": "TakeUp", "span": 2.3, "view": 50.0, "warm": 0.05, "reach": Vector3(0, 0.22, -0.55)}, {"act": "Behold", "span": 4.0, "view": 40.0}, {"act": "Punt", "span": 1.1, "view": 60.0, "warm": 0.05}],
	"check": [{"act": "Scan", "span": 4.6, "view": 25.0, "warm": 0.05}, {"act": "SelfTest", "span": 5.0, "view": 25.0, "warm": 0.05}, {"act": "Wring", "mood": {"fear": 0.5}, "span": 1.8, "view": 25.0}],
	# on whatever there is to go by: walk, hop, crawl or roll, as `lose` and `mix` leave them
	"goes": [{"speed": 0.45, "span": 1.6, "view": 90.0}, {"speed": 0.45, "span": 1.6, "view": 35.0}, {"speed": 0.0, "span": 4.0, "view": 25.0}],
}


func _strip() -> void:
	var rows: Array = STRIPS[args.get("set", "walk")]
	var n := 9
	for j in rows.size():
		var rigs := []
		for i in n:
			var r := _rig()
			if args.has("droid"):
				r.build_droid({"class": args["droid"], "model": args.get("model", "0"), "grade": args.get("grade", "5"), "lose": args.get("lose", ""), "mix": args.get("mix", "")})
			else:
				r.build_reference()
			rigs.append(r)
		Strip.fill(rigs, rows[j], 1.12, j * 3.4)
	_camera(Vector3(0, 5.2, -11.0), Vector3(0, 0.25, 2.4), 30.0)


## Every action mid-performance.
func _acts() -> void:
	var names := NpcRig.acts()
	var per := 13
	var from := int(args.get("from", "0"))
	for i in range(from, mini(names.size(), from + per * 3)):
		var r := _rig()
		r.build_reference()
		var c := (i - from) % per
		var row := (i - from) / per
		Strip.fill([r], {"act": names[i], "warm": float(args.get("t", "0.75")), "reach": Vector3(0.05, 0.95, -0.5), "look": Vector3(0.0, 1.2, -2.0)}, 1.0, 0.0)
		r.position = Vector3((c - per * 0.5 + 0.5) * 1.12, 0, row * 2.7)
		r.rotation.y = deg_to_rad(-28)
	_camera(Vector3(0, 5.0, -13.6), Vector3(0, 0.45, 2.0), 33.0)


func _moods() -> void:
	var moods := [{}, {"joy": 0.9}, {"love": 0.9}, {"sadness": 0.95}, {"anger": 0.95}, {"fear": 0.95}, {"surprise": 0.95}, {"disgust": 0.9}, {"shame": 0.95}, {"pain": 0.95}]
	for i in moods.size():
		var r := _rig()
		r.build_reference()
		Strip.fill([r], {"mood": moods[i], "warm": 1.25}, 1.0, 0.0)
		r.position = Vector3((i % 5 - 2) * 0.72, (1 - i / 5) * 0.86, (1 - i / 5) * 0.9)
		r.rotation.y = deg_to_rad(-8)
	_camera(Vector3(0, 1.88, -6.2), Vector3(0, 1.83, 0), 21.0)


## The same two people from the cradle to the end.
func _ages() -> void:
	var years := [3.0, 6.0, 9.0, 12.0, 15.0, 18.0, 28.0, 45.0, 62.0, 80.0]
	for row in 2:
		for i in years.size():
			var r := _rig()
			r.build_random(int(args.get("seed", "4")) + row, row == 1, args.get("tag", "hearth"), 0.5, years[i])
			r.rest_pose(0.16)
			r.position = Vector3((4.5 - i) * 0.95, 0, row * 2.4)
			r.rotation_degrees.y = -10
	_camera(Vector3(0, 2.6, -8.4), Vector3(0, 0.85, 0.7), 38.0)


## Every kind of wound, through clothes and on skin, fresh and healed. `how=shock` shows one kind by itself: when it has just
## happened, a week later and healed, on skin (`bare=1`) or through what they had on, from in front, or from `view`.
func _marks() -> void:
	if args.has("how"):
		var days := String(args.get("days", "0,7,60")).split(",")
		var hows := String(args["how"]).split(",")
		var n := days.size() * hows.size()
		for i in n:
			var r := _rig()
			r.build_wounded(hows[i / days.size()], float(args.get("deep", "0.6")), float(days[i % days.size()]), args.get("bare", "0") == "1", args.get("male", "0") == "1")
			r.rest_pose(0.30)
			r.position = Vector3(((n - 1) * 0.5 - i) * 0.95, 0, 0)
			r.rotation_degrees.y = float(args.get("view", "-14"))
		var up := float(args.get("up", "0.86"))
		_camera(Vector3(0, up + 0.3, -maxf(n * 0.95 * 0.92, 2.6) / float(args.get("zoom", "1"))), Vector3(0, up, 0), 30.0)
		return
	for i in 4:
		var r := _rig()
		r.build_marked(0.0 if i < 2 else 1.0, i % 2 == 1)
		r.rest_pose(0.16)
		r.position = Vector3((1.5 - i) * 1.05, 0, 0)
		r.rotation_degrees.y = -12
	_camera(Vector3(0, 1.35, -5.4), Vector3(0, 0.84, 0), 26.0)


## The watch of all nine peoples in the order of their numbers, and at the end whoever puts out fires: from the front, and behind
## them from the side.
func _watch() -> void:
	for row in 2:
		for i in 10:
			var r := _rig()
			r.build_watch(i, (i + row) % 2 == 0, int(args.get("seed", "4")) + i * 7 + row * 100)
			r.rest_pose(0.16)
			r.position = Vector3((4.5 - i) * 1.0, 0, row * 2.6)
			r.rotation_degrees.y = -10 if row == 0 else 60
	_camera(Vector3(0, 2.7, -8.8), Vector3(0, 0.9, 0.8), 38.0)


## Everything that hangs from the hips. `how=stand` shows all of it from the front, the side and
## behind; any other of `HOW` shows it moving, or sat upon.
const DRESSES := [["blouse", "pleated"], ["blouse", "longskirt"], ["blouse", "pencil"], ["sundress"], ["gown"], ["maiddress"], ["kimono"], ["robe"], ["tshirt", "slacks", "longcoat"]]
const HOW := {
	"stand": [{"view": 0.0}, {"view": 50.0}, {"view": 180.0}],
	"walk": [{"speed": 1.35, "view": 90.0}, {"speed": 1.35, "view": 20.0}, {"speed": 1.35, "view": 180.0}],
	"run": [{"speed": 4.0, "view": 90.0}, {"speed": 4.0, "view": 20.0}, {"speed": 4.0, "view": 180.0}],
	"sit": [{"stance": "sit", "view": 60.0}, {"stance": "floor", "view": 50.0}, {"stance": "kneel", "view": 50.0}],
	"low": [{"stance": "crouch", "view": 50.0}, {"stance": "crawl", "speed": 0.6, "view": 70.0}, {"stance": "lie", "seat": 0.0, "view": 60.0}],
	"lively": [{"act": "Dance", "view": 20.0}, {"act": "Twirl", "warm": 0.6, "view": 20.0}, {"view": 0.0, "wind": Vector3(7, 0, 0)}],
}


func _dresses() -> void:
	var tones := [Color("a03a48"), Color("4a5a8c"), Color("3a3a44"), Color("d8a050"), Color("6a2f6e"), Color("2c3a4a"), Color("b8505c"), Color("7a6a4a"), Color("4a5248")]
	var how: Array = HOW[args.get("how", "stand")]
	# `pick=3` follows one of them through a stride, closer to; `round` shows one moment of it
	# from six sides
	var pick := int(args.get("pick", "-1"))
	var row := int(args.get("row", "0"))
	for j in how.size() if pick < 0 else 1:
		for i in DRESSES.size() if pick < 0 else 6:
			var r := _rig()
			var k := i if pick < 0 else pick
			r.build_dressed(PackedStringArray(DRESSES[k]), tones[k], int(args.get("worn", "1")))
			var spec: Dictionary = how[j if pick < 0 else row].duplicate()
			if args.has("round"):
				spec["view"] = i * 60.0
			spec["warm"] = float(spec.get("warm", 2.0)) + (0.0 if args.has("round") else i * (0.09 if pick < 0 else float(args.get("every", "0.17"))))
			spec["span"] = 0.0
			Strip.fill([r], spec, 1.0, 0.0)
			r.position = Vector3((i - (4.0 if pick < 0 else 2.5)) * 1.16, 0, j * 3.4)
	if pick < 0:
		_camera(Vector3(0, 5.2, -11.0), Vector3(0, 0.25, 2.4), 30.0)
	else:
		_camera(Vector3(0, 0.95, -7.0), Vector3(0, 0.62, 0), 34.0)
