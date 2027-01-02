class_name Game
extends Node
## What the program is doing right now: the title, a world being made, or a life.

## Which compiled library these scripts belong to: `rust/crates/bloom_core/tests/bridge.rs` says what it has to be.
const EDITION := "bloom-bridge-e984c1e5"
const SCREENS := {
	"title": "res://scripts/ui/title.gd", "bag": "res://scripts/ui/bag.gd", "meet": "res://scripts/ui/meet.gd", "person": "res://scripts/ui/person.gd", "pages": "res://scripts/ui/pages.gd",
	"pause": "res://scripts/ui/pause.gd", "settings": "res://scripts/ui/settings.gd", "map": "res://scripts/ui/map.gd", "market": "res://scripts/ui/market.gd", "admin": "res://scripts/ui/admin.gd",
	"sleep": "res://scripts/ui/rest.gd", "death": "res://scripts/ui/death.gd", "eyes": "res://scripts/ui/eyes.gd", "help": "res://scripts/ui/help.gd", "say": "res://scripts/ui/say.gd",
	"droid": "res://scripts/ui/droid.gd", "works": "res://scripts/ui/works.gd", "showroom": "res://scripts/ui/showroom.gd", "another": "res://scripts/ui/another.gd",
	"works_desk": "res://scripts/ui/works_desk.gd", "works_intake": "res://scripts/ui/works_intake.gd", "works_store": "res://scripts/ui/works_store.gd", "works_tally": "res://scripts/ui/works_tally.gd",
	"stand": "res://scripts/ui/stand.gd",
	"nest_desk": "res://scripts/ui/nest_desk.gd",
}

var world: BloomWorld
var player: Player
var hud: Hud
var fx: Fx
var ears: Sounds
var screen: Screen
var under := []  # screens waiting beneath the open one
var layer := CanvasLayer.new()
var senses := ColorRect.new()
var overlay: Control
var args := {}
var making := false
var playing := false
var newborn := {}
var folder := ""
var lore := false
var _mind_t := 0.0
var _kept := 0.0
var _keeping := false
var _wrong := ""     # what went wrong when the world was last written down
var _warned := -60000
var _marks := []
var _marks_t := 0.0
var _ails := {}  # what the picture shows of the body's troubles
var troubles := {}  # whose those are, if one looks out of somebody else (`ui/eyes.gd`)
var wants := 0  # how much of the country is still being made
## what is drawn, and whether that is more than this machine can keep up with
var smooth: Node = preload("res://scripts/smooth.gd").new()


func _ready() -> void:
	if String(BloomWorld.edition()) != EDITION:
		push_error("The library in godot/bin is %s and these scripts belong to %s: build it with tools/build.sh." % [BloomWorld.edition(), EDITION])
	for a in OS.get_cmdline_user_args():
		var kv := a.split("=", true, 1)
		args[kv[0]] = kv[1] if kv.size() > 1 else "1"
	get_tree().auto_accept_quit = false
	if args.has("realism"):
		# (for this run only)
		Prefs.v["realism"] = true
	_how_drawn()
	Prefs.changed.connect(_how_drawn)
	if not args.has("shot"):
		BlackBox.begin()
	smooth.game = self
	add_child(smooth)
	var under_layer := CanvasLayer.new()
	under_layer.layer = 0
	add_child(under_layer)
	senses.set_anchors_preset(Control.PRESET_FULL_RECT)
	senses.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var m := ShaderMaterial.new()
	m.shader = load("res://shaders/senses.gdshader")
	senses.material = m
	senses.visible = false
	under_layer.add_child(senses)
	layer.layer = 2
	add_child(layer)
	ears = Sounds.new()
	ears.game = self
	add_child(ears)
	var under: Node3D = preload("res://scripts/nest_noise.gd").new()
	under.game = self
	add_child(under)
	if args.has("knobs"):
		# numbers of the light that are turned while one plays (`knobs.gd`)
		var n: Node = load("res://scripts/knobs.gd").new()
		n.game = self
		n.path = String(args["knobs"])
		add_child(n)
	add_child(preload("res://scripts/pad.gd").new(self))
	if args.has("by"):
		# (somebody else's hands: a script of whoever works on the game, from anywhere on the disk, that does in it what it likes. `by=/abs/mine.gd`, a Node with a `game`)
		var n: Node = load(String(args["by"])).new()
		n.game = self
		add_child(n)
	if args.has("title") and args.has("drill"):
		# (from the front door: `drill.gd` presses the keys)
		open("title")
		var k: Node = load("res://scripts/drill.gd").new()
		k.game = self
		add_child(k)
	elif args.has("title"):
		open("title")
		_photograph_title()
	elif args.has("play") or args.has("shot"):
		Prefs.quiet = args.has("shot")
		if args.has("shot"):
			_blind(true)
		var opts := {"seed": int(args.get("seed", "5")), "view": int(args.get("view", "5"))}
		for k in args:
			# (`size=14000 shape=isles crowd=0.5 with_pace=2`: what sort of world it is to be; `before=1`: one as they were made before anybody was asked)
			if k in ["size", "shape", "preset", "peoples", "plans", "crowd", "before"] or k.begins_with("with_"):
				opts[k] = args[k]
		if args.has("mind"):
			# talk to a model at this address, for this run only
			for k in ["llm_on", "llm_all"]:
				Prefs.v[k] = true
			Prefs.v["llm_url"] = args["mind"]
		if args.has("lore"):
			opts["lore"] = 1
		if args.has("drill"):
			var k: Node = load("res://scripts/drill.gd").new()
			k.game = self
			add_child(k)
		if args.has("bench"):
			var k: Node = load("res://scripts/bench.gd").new()
			k.game = self
			add_child(k)
		if args.has("soak"):
			var k: Node = load("res://scripts/soak.gd").new()
			k.game = self
			k.left = float(args["soak"])
			args["name"] = Worlds.free_name("Soak %d" % opts["seed"])
			opts["name"] = args["name"]
			add_child(k)
		if args.has("open"):
			# a world put away earlier, by the name of its folder
			resume(args["open"])
		else:
			start(opts, {"culture": int(args.get("culture", "0")), "male": args.has("male"), "given": "Ash", "place": args.get("place", "")})
	else:
		open("title")


## In which of its two modes the game draws whoever is in it. (Whoever is there already is made anew by the world itself, the nearest first.)
func _how_drawn() -> void:
	NpcRig.realism(Prefs.v["realism"], 0)


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST:
		leave()
	elif what == NOTIFICATION_APPLICATION_FOCUS_OUT and playing and not busy() and not args.has("shot"):
		open("pause")


func leave() -> void:
	if playing and world.travelling().get("on", false):
		# nobody is written down as being on the road
		world.travel_off()
	if playing and folder != "" and not await put_away():
		return
	get_tree().quit()


## Write the world down before one goes. If that cannot be done one is told, and stays; whoever says so a second time goes all the
## same. (A full disk is no reason to be shut in.)
func put_away() -> bool:
	var e: String = await keep(true)
	if e == "" or Time.get_ticks_msec() - _warned < 20000:
		return true
	_warned = Time.get_ticks_msec()
	hud.toast("%s Leave again to go without it." % e, "warn")
	return false


## What has become of the last writing down: `busy`, `idle`, `done`, or what went wrong. (It is said once, so there is one place that asks.)
func _saved() -> String:
	var s: String = world.saving()
	if s != "busy" and s != "idle":
		_wrong = "" if s == "done" else s
	return s


## Put the world away. It goes on living while it is written down. With `wait` one hears what went wrong, if anything did.
func keep(wait := false) -> String:
	if not playing or folder == "" or (args.has("shot") and not args.has("trip")):
		return ""
	if world.travelling().get("on", false):
		# nobody is anywhere just now: when they get there
		return ""
	_kept = 0.0
	while _saved() == "busy":
		await get_tree().process_frame
	var dir := ProjectSettings.globalize_path("%s/%s" % [Worlds.ROOT, folder])
	DirAccess.make_dir_recursive_absolute(dir)
	_wrong = ""
	world.save(dir, folder, lore)
	_keeping = true
	var i := await view_of(Vector2i(480, 270))
	if i:
		i.save_png(dir + "/picture.png")
	while wait and _saved() == "busy":
		await get_tree().process_frame
	return _wrong


func _photo() -> void:
	DirAccess.make_dir_recursive_absolute("user://photos")
	var i := await view_of(get_window().size)
	if i:
		i.save_png("user://photos/%d.png" % Time.get_unix_time_from_system())
		sound("tick", 0.6)
		hud.toast("Kept a picture, in the photos folder.", "word", "tick")


## What the player sees, without the interface in front of it.
func view_of(px: Vector2i) -> Image:
	if player == null or DisplayServer.get_name() == "headless":
		return null
	var v := SubViewport.new()
	v.size = px
	v.msaa_3d = Viewport.MSAA_4X
	v.world_3d = get_viewport().world_3d
	v.render_target_update_mode = SubViewport.UPDATE_ONCE
	var c := Camera3D.new()
	var from := player.cam
	c.fov = from.fov
	c.near = from.near
	c.far = from.far
	c.cull_mask = from.cull_mask
	c.environment = from.environment
	c.attributes = from.attributes
	v.add_child(c)
	add_child(v)
	c.global_transform = from.global_transform
	await RenderingServer.frame_post_draw
	await RenderingServer.frame_post_draw
	var i := v.get_texture().get_image()
	v.queue_free()
	return i


## Open a world that was put away.
func resume(f: String) -> void:
	start({"load": ProjectSettings.globalize_path("%s/%s" % [Worlds.ROOT, f]), "name": f}, {})


# ------------------------------------------------------------- worlds

## Make a world in the background, then step into it as somebody.
func start(opts: Dictionary, who: Dictionary) -> void:
	drop_world()
	newborn = who
	folder = opts.get("name", "")
	lore = opts.has("lore")
	if lore:
		# whoever tells the past begins with the people one is born among
		opts["lore"] = Prefs.mind().merged({"first": int(who.get("culture", 0))})
	world = BloomWorld.new()
	add_child(world)
	move_child(world, 0)
	opts["view"] = opts.get("view", int(Prefs.v["view"]))
	opts["pace"] = 1440.0 / (maxf(Prefs.v["day"], 1.0) * 60.0)
	opts["minds"] = ProjectSettings.globalize_path(Worlds.MINDS)
	world.begin(opts)
	making = true


## Leave off making a world. Whatever is still at work on it finishes by itself.
func abandon() -> void:
	# (also while one is being set down in it, which goes on for a while after the world itself is made)
	if world and not playing:
		world.give_up()
		drop_world()


func drop_world() -> void:
	playing = false
	making = false
	# (no window looks into a world that is not there any more)
	while screen and screen.name != "title":
		shut(screen)
	if player:
		player.alive = false
	for n in [overlay, player, hud, fx, world]:
		if is_instance_valid(n):
			n.queue_free()
	overlay = null
	player = null
	hud = null
	fx = null
	world = null
	senses.visible = false


## Draw nothing of the world until there is something to photograph. (Frames still go by: an
## engine that draws none at all never gets back what it uploads with, and waits every time.)
func _blind(on: bool) -> void:
	get_viewport().disable_3d = on


## Let that many seconds go by, and as many more as the land needs to be there.
func _linger(secs: float) -> void:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < secs * 1000.0 or world.frame(0.0, player.cam.global_position) > 0 and Time.get_ticks_msec() - t < secs * 1000.0 + 40000.0:
		await get_tree().process_frame


func _walk_round(stops: PackedStringArray) -> void:
	world.god(true)
	world.garden(not args.has("live"))
	world.belt(8)
	for i in stops.size():
		var s := stops[i].split("@")
		var ends := s[0].split(">")
		var a := ends[0].split_floats(",")
		var b := ends[1].split_floats(",")
		if s.size() > 1:
			world.set_time(float(s[1]), float(args.get("season", "0.8")))
		var t := Time.get_ticks_msec()
		while Time.get_ticks_msec() - t < float(args.get("after", "7")) * 1000.0 or world.frame(0.0, player.cam.global_position) > 0 and Time.get_ticks_msec() - t < 90000:
			world.player_at(Vector3(a[0], a[1], a[2]))
			player.look_at_point(Vector3(b[0], b[1], b[2]))
			await get_tree().process_frame
		_blind(false)
		hud.visible = not args.has("bare")
		# (and nothing in one's hands before the lens)
		player.set_process(false)
		player.hand.visible = false
		for k in 4:
			await RenderingServer.frame_post_draw
		player.set_process(true)
		get_viewport().get_texture().get_image().save_png(String(args["shot"]).replace(".png", "_%d.png" % i))
		_blind(true)
		_tick("view %d, %d people in it" % [i, world.cast_size().x])


## While being photographed: how long everything took.
func _tick(what: String) -> void:
	if args.has("shot"):
		print("%5.1f s  %s" % [Time.get_ticks_msec() * 0.001, what])


func _arrive() -> void:
	_tick("the world is made")
	making = false
	world.sky.shadow_distance(float(Prefs.v["shadows"]))
	hud = Hud.new()
	hud.game = self
	hud.world = world
	player = Player.new()
	player.game = self
	add_child(player)
	fx = Fx.new()
	fx.game = self
	fx.world = world
	add_child(fx)
	layer.add_child(hud)
	layer.move_child(hud, 0)
	hud.visible = false
	var at: Vector3
	if newborn.is_empty():
		at = world.player_resume()
		player.yaw = world.player_yaw()
	else:
		at = world.player_make(newborn)
	player.inhabit(world)
	prefer()
	if not Prefs.changed.is_connected(prefer):
		Prefs.changed.connect(prefer)
	hud.portrait = player.portrait.get_texture()
	# wait for ground to stand on
	var w := world
	var t0 := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t0 < 90000:
		world.budget_ms = 40.0
		var left: int = world.frame(0.016, at)
		if world.player_ready() and (left < 60 or Time.get_ticks_msec() - t0 > 25000):
			break
		await get_tree().process_frame
		if not is_instance_valid(w) or w != world:
			# somebody has thought better of it, or has begun another
			return
	_tick("there is ground to stand on")
	world.player_at(world.settle(at))
	world.budget_ms = 3.0
	hud.visible = true
	playing = true
	while screen:
		shut(screen)
	world.life(true)
	free_mouse(false)
	var slip: String = world.slip()
	if slip != "":
		print(slip)
		hud.toast(slip, "warn")
	if args.has("shot"):
		_photograph()


func _process(dt: float) -> void:
	if making and world.poll():
		_arrive()
	elif making and world.trouble() != "":
		push_error(world.trouble())
		making = false
		if screen and screen.name == "title":
			screen.failed(world.trouble())
	if not playing:
		return
	_kept += dt
	if _kept > 300.0:
		keep()
	if _keeping:
		var s := _saved()
		if s != "busy":
			_keeping = false
			if s in ["done", "idle"]:
				hud.toast("The world is written down.", "word", "tick")
			else:
				hud.toast(s, "warn")
	BlackBox.beat(dt, _where)
	wants = world.frame(dt, player.cam.global_position)
	fx.take(world.happenings())
	_senses(dt)
	_mind_t -= dt
	if _mind_t <= 0.0:
		_mind_t = 1.0
		# (or it may be somebody's mind, whatever the settings say about everybody else)
		if Prefs.v["llm_on"] or Prefs.v["llm_all"] or world.true_minds().any(func(m): return m["on"]):
			var t: String = world.mind_state().get("trouble", "")
			if t != "":
				hud.toast("The language model is silent, so people speak for themselves. %s" % t, "warn")
	_marks_t -= dt
	if _marks_t <= 0.0:
		_marks_t = 1.0
		_marks = world.landmarks()
	if not hud.me.get("alive", true) and screen == null and not args.has("shot"):
		open("death")


## The body's troubles, laid over the picture.
func _senses(dt: float) -> void:
	var me := hud.me if troubles.is_empty() else troubles
	if me.is_empty():
		return
	var m: ShaderMaterial = senses.material
	var ease := 1.0 - exp(-dt * 4.0)
	var eyes: Vector2 = me["eyes"]
	var ails := {
		"pale": clampf((0.80 - me["blood"]) * 2.4, 0.0, 1.0), "pain": clampf(me["pain"] * 0.8, 0.0, 1.0), "drunk": me["drunk"] + me["nausea"] * 0.5,
		"faint": clampf(1.0 - me["wits"], 0.0, 1.0) if me["alive"] else 1.0, "shock": me["shock"], "cold": clampf((35.8 - me["heat"]) * 0.4, 0.0, 1.0),
		"sleepy": clampf((0.12 - me["needs"][2]) * 7.0, 0.0, 1.0), "fear": clampf(me["foes"] * 0.35, 0.0, 1.0), "left_eye": eyes.x, "right_eye": eyes.y,
	}
	var worst := 0.0
	for k: String in ails:
		var was: float = _ails.get(k, 0.0)
		var v := lerpf(was, ails[k], ease)
		if absf(v - ails[k]) < 0.002:
			v = ails[k]
		worst = maxf(worst, 1.0 - v if k.ends_with("eye") else v)
		if v != was or not _ails.has(k):
			_ails[k] = v
			m.set_shader_parameter(k, v)
	# (it wants a copy of the whole picture, and smaller ones of that: not for somebody who is well)
	senses.visible = worst > 0.004


## See the world with somebody else's eyes, for as long as one likes. (F6 there, and one is back.)
func look_out_of(id: int) -> bool:
	var e: String = world.look_out_of(id)
	if e != "":
		hud.toast(e, "warn")
		sound("tick", 0.4)
		return false
	var from := player.cam.global_transform
	shut_all()
	open("eyes", {"id": id, "from": from})
	return true


## Tell the world what the settings page wants of it.
func prefer() -> void:
	if world == null or world.sky == null:
		return
	world.prefer({"aging": Prefs.v["aging"], "oldest": Prefs.v["stop_aging"], "season": Prefs.v["season"], "day": Prefs.v["day"], "folk": int(smooth.now("folk")), "works": smooth.now("works"), "bright": Prefs.v["bright_night"], "gore": Prefs.v["blood"] > 0.0})
	world.mind_set(Prefs.mind())
	world.sky.shadow_distance(smooth.now("shadows"))
	world.sky.dress(int(smooth.now("finery")))
	world.terrain.view = int(smooth.now("view"))
	# fewer dots, and sharp all the same: half as many each way are simply larger, and anything between is drawn out along its edges.
	# (What is done otherwise is to blur them into one another, and that is the end of every texel)
	var dots := clampf(smooth.now("scale"), 0.5, 1.5)
	var half: int = 5 if ClassDB.class_has_integer_constant("Viewport", "SCALING_3D_MODE_NEAREST") else Viewport.SCALING_3D_MODE_FSR
	get_viewport().scaling_3d_mode = (Viewport.SCALING_3D_MODE_BILINEAR if dots >= 1.0 else half if dots <= 0.5 else Viewport.SCALING_3D_MODE_FSR) as Viewport.Scaling3DMode
	get_viewport().scaling_3d_scale = dots


func marks() -> Array:
	return _marks


# ------------------------------------------------------------- screens

func busy() -> bool:
	return screen != null


func open(n: String, o := {}) -> void:
	var s: Screen = load(SCREENS[n]).new()
	s.name = n
	s.game = self
	s.world = world
	if screen:
		screen.visible = false
		screen.set_process(false)
		under.append(screen)
	screen = s
	BlackBox.note("opens %s %s" % [n, _of_whom(o)])
	layer.add_child(s)
	s.begin(o)
	free_mouse(s.frees)
	if world and playing:
		world.life(not s.stops)
	sound("open", 0.5)


func shut(s: Screen) -> void:
	BlackBox.note("shuts %s" % s.name)
	s.finish()
	# (it is there until the end of the frame, and what it shows may be gone before that; nor may
	# it keep its name from the next one)
	s.visible = false
	s.name = "shut"
	s.set_process(false)
	s.queue_free()
	if s != screen:
		under.erase(s)
		return
	screen = under.pop_back() if under.size() > 0 else null
	if screen:
		screen.visible = true
		screen.set_process(true)
		free_mouse(screen.frees)
	else:
		# (whoever holds the key for it down still wants the pointer)
		free_mouse(not playing or Input.is_action_pressed("pointer"))
	if world and playing:
		world.life(screen == null or not screen.stops)
	sound("close", 0.4)


## What a page is about, for `black_box.gd`: numbers only.
static func _of_whom(o: Dictionary) -> String:
	var v := PackedStringArray()
	for k in ["id", "lot", "tab", "page", "box", "bench", "station", "st"]:
		if o.has(k):
			v.append("%s=%s" % [k, o[k]])
	return " ".join(v)


## Where one is, for `black_box.gd`.
func _where() -> String:
	var p := player.cam.global_position if player and player.is_inside_tree() else Vector3.ZERO
	return "%d %d %d, %s" % [p.x, p.y, p.z, screen.name if screen else "no page"]


func _exit_tree() -> void:
	BlackBox.farewell()


func shut_all() -> void:
	while screen:
		shut(screen)


func free_mouse(on: bool) -> void:
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE if on else Input.MOUSE_MODE_CAPTURED


func _input(e: InputEvent) -> void:
	if playing and not busy():
		if e.is_action("pointer"):
			# held down, it lends one the pointer: everything at the edges can be pressed
			if not e.is_echo():
				free_mouse(e.is_pressed())
			get_viewport().set_input_as_handled()
			return
		if e is InputEventMouseButton and Input.mouse_mode != Input.MOUSE_MODE_CAPTURED:
			var hit: bool = e.button_index == MOUSE_BUTTON_LEFT and hud.press(hud.get_local_mouse_position(), e.pressed)
			if not hit and e.pressed and not Input.is_action_pressed("pointer"):
				free_mouse(false)
			get_viewport().set_input_as_handled()
			return
	if not (e is InputEventKey and e.pressed and not e.echo):
		return
	if screen:
		var typing := get_viewport().gui_get_focus_owner() is LineEdit
		if screen.key(e):
			get_viewport().set_input_as_handled()
			return
		if e.is_action("menu") and screen.name != "title" and screen.name != "death":
			shut(screen)
			get_viewport().set_input_as_handled()
			return
		if typing:
			return
		for k in KEYS:
			# the key that opens a window shuts it too
			var part = KEYS[k][1].get("page")
			if e.is_action(k) and String(screen.name) == KEYS[k][0] and (part == null or part == screen.get("page")):
				shut(screen)
				get_viewport().set_input_as_handled()
				return
		return
	if not playing:
		return
	if e.is_action("menu"):
		open("pause")
	elif e.is_action("inspect"):
		var id: int = player.aimed.get("id", 0) if player.aimed.get("kind", "") == "person" else 0
		if id == 0:
			id = world.who_ahead(30.0)
		if id > 0:
			open("person", {"id": id})
		else:
			hud.toast("Nobody there to look into.", "warn")
	elif e.is_action("debug"):
		_debug()
	elif e.is_action("creative"):
		creative(not hud.me.get("creative", false))
	elif e.is_action("capsule") and hud.me.get("creative", false):
		capsule(e.shift_pressed)
	elif e.is_action("chase") and not player.ride.is_empty():
		# (on foot the same key is for something else)
		player.chase()
	elif e.is_action("vitals"):
		vitals()
		sound("click", 0.4)
	elif e.is_action("minimap"):
		Prefs.put("minimap", not Prefs.v["minimap"])
		sound("click", 0.4)
	elif e.is_action("view"):
		player.third = (player.third + 1) % 3
	elif e.is_action("photo"):
		_photo()
	else:
		for k in KEYS:
			if e.is_action(k):
				open(KEYS[k][0], KEYS[k][1])
				break


const KEYS := {
	"bag": ["bag", {}], "people": ["pages", {"page": "people"}], "map": ["map", {}], "standing": ["pages", {"page": "standing"}], "market": ["market", {}], "phone": ["pages", {"page": "phone"}],
	"party": ["pages", {"page": "party"}], "admin": ["admin", {}], "help": ["help", {}], "say": ["say", {}],
}


## Once for the numbers, twice for somebody's nerves, three times for what the place is building and why, and
## a fourth for none of it.
func _debug() -> void:
	if overlay:
		if overlay.deeper():
			return
		overlay.queue_free()
		overlay = null
		return
	overlay = load("res://scripts/ui/debug.gd").new()
	overlay.game = self
	overlay.world = world
	layer.add_child(overlay)


## Carried off. One wakes in a pen, tagged, some hours later.
func taken(works: int) -> void:
	if busy():
		shut_all()
	open("sleep", {"taken": works})


## Hours owed to the law. It goes dark, and comes back at the door of the watch house.
func jailed(hours: float) -> void:
	if busy():
		shut_all()
	open("sleep", {"cell": hours})


## The flower on, or off: with it, nothing one has to look after ever runs down.
## The window with what one's body wants: there or not. (In creative mode it wants nothing.)
func vitals() -> void:
	if hud.me.get("creative", false):
		hud.toast("In creative mode your body wants nothing: there is nothing to show.", "word", "cube")
	else:
		Prefs.put("vitals", not Prefs.v["vitals"])


func creative(on: bool) -> void:
	world.creative(on)
	hud.me["creative"] = on
	sound("open" if on else "close", 0.7)
	if on:
		hud.toast("Creative mode: nothing from elsewhere knows that you are there, your needs and health stay full, and your bag (%s) has everything there is in it. Look at someone and press %s to catch them in a capsule; %s again sets them down. Press %s twice to fly." % [Prefs.hint("bag"), Prefs.hint("capsule"), Prefs.hint("capsule"), Prefs.hint("jump")])
	else:
		var n: int = hud.me.get("kept", 0)
		hud.toast("Survival mode: you are flesh and blood again.%s" % (" Whoever is in a capsule stays there until you come back to creative mode." if n > 0 else ""), "word", "pain")


## Whoever is looked at goes into the canister; look anywhere else and they come out there.
func capsule(next := false) -> void:
	if next:
		world.capsule_next()
		sound("tick", 0.4)
		return
	var d: Dictionary = world.capsule()
	if d.has("say"):
		hud.toast(d["say"], "warn", "capsule")
		sound("click", 0.4)


func meet(id: int) -> void:
	open("meet", {"id": id})


## Whatever came of using something.
func outcome(d: Dictionary) -> void:
	if d.is_empty():
		return
	if d.has("say"):
		hud.toast(d["say"])
	if d.has("box"):
		open("bag", {"box": d["box"]})
	elif d.has("bench"):
		open("bag", {"bench": d["bench"], "name": d["name"]})
	elif d.has("mirror"):
		open("bag", {"mirror": true})
	elif d.has("book"):
		open("pages", {"page": "book", "title": d["book"], "text": d["text"], "paper": d.get("paper", "Book"), "sign": d.get("sign", "book"), "seed": d.get("seed", 0), "kind": d.get("kind", 0)})
	elif d.has("mill"):
		# (a scrap works: which of its pages, and at which of its machines, or at which board of its shelves: before the board with bills on it, which has nothing to do with that)
		open(d["mill"], d)
	elif d.has("board"):
		open("pages", {"page": "board"})
	elif d.has("talk"):
		open("meet", {"id": d["talk"], "talk": true})
	elif d.has("trade"):
		open("meet", {"id": d["trade"], "trade": true})
	elif d.has("sleep"):
		open("sleep")
	elif d.has("map"):
		var n: int = world.map_unfold()
		if n > 0:
			hud.toast("You compare your map with the one on somebody's wall. %s now." % ("One more place is on it" if n == 1 else "%d more places are on it" % n), "word", "atlas")
		open("map")
	elif d.has("phone"):
		open("pages", {"page": "phone"})
	elif d.has("tune"):
		ears.tune(d["tune"], player.cam.global_position + player.look_dir())
	elif d.has("droid"):
		open("droid", {"id": d["droid"]})
	elif d.has("works"):
		open("works", {"lot": d["works"], "page": d.get("at", 0)})
	elif d.has("showroom"):
		open("showroom", {"lot": d["showroom"]})
	elif d.has("stand"):
		open("stand", {"prop": d["stand"]})
	elif d.has("nest"):
		open("nest_desk", {"nest": d["nest"], "at": d["at"]})


func sound(n: String, v := 1.0) -> void:
	ears.flat(n, v)


# ------------------------------------------------------------- pictures for review

func _photograph_title() -> void:
	screen.page = args.get("page", "")
	if screen.page == "new":
		screen._sketch()
	if screen.page == "make":
		# (`page=make dials=1 tab=3 preset=4`: the table a world is made on, once there is a land to be seen on it)
		screen.table().full = args.has("dials")
		screen.table().tab = int(args.get("tab", "0"))
		if args.has("preset"):
			screen.table()._take(int(args["preset"]))
		while screen.table().seen.is_empty() or screen.table().busy:
			await get_tree().process_frame
	if args.has("screen"):
		# (once the page behind it has been drawn)
		for i in 20:
			await get_tree().process_frame
		open(args["screen"], {"tab": int(args.get("tab", "0"))})
	if args.has("mind"):
		Prefs.v["llm_url"] = args["mind"]
	if args.has("lore"):
		screen.o["lore"] = true
	if args.has("making"):
		# a world on its way, `making=20` seconds in (with `lore mind=`: while somebody tells its past)
		screen._begin()
		await get_tree().create_timer(float(args["making"])).timeout
	for i in 90:
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png(args["shot"])
	get_tree().quit()


func _photograph() -> void:
	if args.has("hour"):
		world.set_time(float(args["hour"]), float(args.get("season", "0.8")))
	if args.has("work"):
		world.live(false, 1.0) # (it is let go on by hand: studio_work.gd)
	if args.has("cloud") or args.has("rain"):
		var air := {"cloud": 0.3, "rain": 0.0, "temp": 14.0, "wind": 4.0, "thunder": 0.0, "snow": 0.0, "wet": 0.0, "fog": 0.0, "dust": 0.0, "ash": 0.0}
		for k in air:
			air[k] = float(args.get(k, str(air[k])))
		world.pin_weather(air)
	if args.has("give"):
		for g in String(args["give"]).split(","):
			var kv := g.split(":")
			world.gain(kv[0].replace("_", " "), int(kv[1]) if kv.size() > 1 else 1)
	# weapons in particular: `arm=rifle:cinderlock:3:7,ray_pistol::4` are a sort, a maker, a grade and a number. The
	# first goes to the first place on the belt, and so on
	var place := 0
	for g in String(args.get("arm", "")).split(",", false):
		var it := _piece(g)
		if it.is_empty():
			print("nobody makes ", g)
			continue
		world.arm_gain(it["look"])
		print("given: ", it["name"])
		var from: int = world.slots(null).find_custom(func(q): return q is Dictionary and q.get("look", 0) == it["look"])
		if from > place:
			world.move_item(null, from, null, place, 1)
		place += 1
	if args.has("third"):
		player.third = int(args["third"])
	player.yaw = deg_to_rad(float(args.get("yaw", "0")))
	player.pitch = deg_to_rad(float(args.get("pitch", "-4")))
	player._low = args.has("crouch")
	if args.has("dx") or args.has("dz"):
		world.player_at(world.settle(world.player_spot() + Vector3(float(args.get("dx", "0")), 0, float(args.get("dz", "0")))))
	if args.has("slot"):
		world.belt(int(args["slot"]))
	var t := Time.get_ticks_msec()
	world.budget_ms = 60.0
	# stand where a machine is bolted down, and look at it
	var gear: Dictionary = world.gear_near(int(args["gear"])) if args.has("gear") else {}
	var stand := Vector3.ZERO
	if not gear.is_empty():
		print("gear ", args["gear"], " at ", gear["at"], " in ", gear["place"], ", door ", gear["entry"])
		stand = gear["at"] + Vector3(float(args.get("gx", "0")), float(args.get("gy", "0")), float(args.get("gz", "6")))
		if args.has("gb"):
			# in front of it: `gb` out, `gs` to the side
			var f: Vector3 = [Vector3.FORWARD, Vector3.RIGHT, Vector3.BACK, Vector3.LEFT][gear["dir"]]
			stand = gear["at"] + f * float(args["gb"]) + f.cross(Vector3.UP) * float(args.get("gs", "0")) + Vector3(0, float(args.get("gy", "0")), 0)
		world.garden(true)
		world.god(true)
	# or outside a building: `lot=bakery back=9 up=2 side=0`; `in` steps inside. `bench=baker's_oven` has one carried into the nearest
	# house first, which is a shop from then on
	if args.has("lot") or args.has("bench"):
		var l: Dictionary = world.open_shop(String(args["bench"]).replace("_", " ")) if args.has("bench") else world.lot_near(String(args["lot"]).replace("_", " "), int(args.get("of", "-1")))
		if not l.is_empty():
			var out: Vector3 = l["entry"] - l["mid"]
			out.y = 0.0
			# straight out from the door, not from the middle
			out = Vector3(signf(out.x), 0, 0) if absf(out.x) / l["size"].x > absf(out.z) / l["size"].y else Vector3(0, 0, signf(out.z))
			print("lot ", args.get("lot", args.get("bench", "")), " \"", l["name"], "\" in ", l["place"], " ", l["size"])
			var back := float(args.get("back", "9"))
			stand = l["entry"] + out * back + out.cross(Vector3.UP) * float(args.get("side", "0")) + Vector3(0, float(args.get("up", "0.6")), 0)
			gear = {"at": l["entry"] + Vector3(0, float(args.get("gl", "2.4")), 0) - out * (2.0 if back > 0.0 else 12.0)}
			world.garden(not args.has("live"))
			world.god(true)
	# or in the street of a quarter: `ward=Night` (Homes, Harbour, ...), `up` above it, `turn` degrees round
	if args.has("ward"):
		var q: Dictionary = world.quarter_near(String(args["ward"]))
		if not q.is_empty():
			print("ward ", args["ward"], ": ", q["name"], " in ", q["town"])
			var along: Vector3 = Vector3(q["along"]).rotated(Vector3.UP, deg_to_rad(float(args.get("turn", "0"))))
			stand = q["at"] - along * float(args.get("back", "10")) + along.cross(Vector3.UP) * float(args.get("side", "0")) + Vector3(0, float(args.get("up", "2.2")), 0)
			gear = {"at": q["at"] + along * 10.0 + Vector3(0, float(args.get("gl", "2.0")), 0)}
			world.garden(not args.has("live"))
			world.god(true)
	# or a walk with a camera: `views=x,y,z>x,y,z@21;x,y,z>x,y,z`: from where, at what, and at what hour, if it is to be another. Each is kept beside `shot`, with its number
	if args.has("views"):
		await _walk_round(String(args["views"]).split(";", false))
		get_tree().quit()
		return
	# or anywhere at all: `spot=x,y,z look=x,y,z` (`cargo run -p bloom_core --example finds` says where there is something)
	if args.has("spot"):
		var v := String(args["spot"]).split_floats(",")
		var w := String(args.get("look", args["spot"])).split_floats(",")
		stand = Vector3(v[0], v[1], v[2])
		gear = {"at": Vector3(w[0], w[1], w[2])}
		world.garden(not args.has("live"))
		world.god(true)
	while Time.get_ticks_msec() - t < float(args.get("after", "8")) * 1000.0 or world.frame(0.0, player.cam.global_position) > 0 and Time.get_ticks_msec() - t < 150000:
		if stand != Vector3.ZERO:
			world.player_at(stand)
			player.look_at_point(gear["at"] + Vector3(0, float(args.get("gl", "0")), 0))
		await get_tree().process_frame
	_tick("the land is drawn")
	if args.has("range"):
		await preload("res://scripts/studio_range.gd").run(self, args)
		get_tree().quit()
		return
	if args.get("tour", "") in ["1", "descent"] or args.has("tour") and args.has("at"):
		# the scrap works of a town, from inside: `tour at=undoer.a t=0,5,10` (and not `tour=bag,meet`: those are windows, further down)
		await preload("res://scripts/studio_tour.gd").run(self, args)
		get_tree().quit()
		return
	if args.has("thick"):
		# `thick=9`: so many metres from wherever in the street most people are together, looking at them
		var q: Dictionary = world.thickest()
		if not q.is_empty():
			print(q["n"], " people about at ", q["at"])
			stand = q["at"] + q["from"] * float(args["thick"]) + Vector3(0, float(args.get("up", "0.4")), 0)
			gear = {"at": q["at"] + Vector3(0, 0.9, 0)}
			world.player_at(stand)
			player.look_at_point(gear["at"])
			await _linger(3.0)
	if args.has("trip") and not newborn.is_empty():
		# there and back: keep the world, forget it, and open it again
		folder = "review"
		world.gain("rope", 3)
		await keep(true)
		print("kept: ", world.saving(), ", standing at ", world.player_spot(), " at ", hud.me["time"])
		resume("review")
		return
	if args.has("trip"):
		print("opened: standing at ", world.player_spot(), " at ", hud.me["time"], ", rope ", world.carries("rope"))
	if args.has("ui"):
		Prefs.v["ui"] = float(args["ui"])
		Prefs.apply()
	if args.has("skin"):
		for k in Skins.all():
			if k["name"] == args["skin"]:
				print("skin: ", k["name"], " ", Skins.wear(world, 1, k))
	if args.has("hut"):
		# four walls round a bench, and whatever that makes of them
		var made: bool = world.show_hut(String(args["hut"]).replace("_", " "))
		print("a place of business: ", made)
		var b0 := Time.get_ticks_msec()
		while Time.get_ticks_msec() - b0 < 3000 or world.frame(0.0, player.cam.global_position) > 0:
			await get_tree().process_frame
	if args.has("crew"):
		# builders at work: `crew=6 for=40 back=12`, time running at ten times life
		var door: Vector3 = world.call_crew(world.player_spot(), int(args["crew"]))
		print("a crew at ", door)
		var s0 := Time.get_ticks_msec()
		world.live(true, 10.0)
		world.god(true)
		var eye := door + Vector3(float(args.get("gx", "0")), float(args.get("up", "7")), 0) + Vector3(0, 0, float(args.get("back", "-14")))
		while Time.get_ticks_msec() - s0 < float(args.get("for", "30")) * 1000.0:
			world.player_at(eye)
			player.look_at_point(door + Vector3(0, 2, 6 * signf(-float(args.get("back", "-14")))))
			await get_tree().process_frame
		world.live(true, 1.0)
		print("built so far: ", world.site_near(door))
	if args.has("flood") or args.has("grove"):
		if args.has("flood"):
			world.show_flood(player.look_dir(), args["flood"] == "open")
		else:
			world.show_grove(player.look_dir(), int(args["grove"]))
		var w0 := Time.get_ticks_msec()
		while Time.get_ticks_msec() - w0 < 9000 or world.frame(0.0, player.cam.global_position) > 0 and Time.get_ticks_msec() - w0 < 60000:
			await get_tree().process_frame
	if args.has("garden"):
		# a bed of flowers, crossed and crossed again
		world.show_garden(player.look_dir() * Vector3(1, 0, 1), int(args["garden"]))
		await _linger(1.5)
	if args.has("zoo"):
		var v: PackedStringArray = BloomWorld.creatures()
		var names := String(args["zoo"]).split(",")
		var ahead := player.look_dir() * Vector3(1, 0, 1)
		var side := ahead.normalized().cross(Vector3.UP)
		for i in names.size():
			var gap := float(args.get("gap", "2.4"))
			var at: Vector3 = world.player_spot() + ahead.normalized() * float(args.get("off", "6")) + side * (i - (names.size() - 1) * 0.5) * gap
			world.loose_beast(v.find(names[i]), world.settle(at))
		world.god(true)
		if not args.has("wild"):
			world.garden(true)
		await _linger(2.5)
	if args.has("goods"):
		# things side by side at one's feet: `goods=ledger,recipe_on_a_card gap=0.5 off=1.2`
		var at := world.settle(world.player_spot() + player.look_dir() * Vector3(1, 0, 1) * float(args.get("off", "1.3")))
		world.show_goods(PackedStringArray(Array(String(args["goods"]).replace("_", " ").split(","))), at, player.yaw + PI, float(args.get("gap", "0.5")))
		world.god(true)
		await _linger(3.0)
	if args.has("wall"):
		# in front of something that hangs there: `wall=bill_on_the_wall n=2 back=2.2 aside=0.5`
		await _linger(float(args.get("for", "8")))
		var v: Array = world.papers().filter(func(p): return p["name"] == String(args["wall"]).replace("_", " "))
		v.sort_custom(func(a, b): return a["at"].distance_squared_to(world.player_spot()) < b["at"].distance_squared_to(world.player_spot()))
		print("%d of them hang here" % v.size())
		if v.size() > 0:
			var p: Dictionary = v[int(args.get("n", "0")) % v.size()]
			var out := Vector3(-sin(p["yaw"]), 0, -cos(p["yaw"]))
			print("[%s] %s: %s" % [p["label"], p["title"], p["text"]])
			world.god(true)
			world.garden(true)
			var t0 := Time.get_ticks_msec()
			while Time.get_ticks_msec() - t0 < 4000:
				world.player_at(p["at"] + out * float(args.get("back", "2.2")) + out.cross(Vector3.UP) * float(args.get("aside", "0")) - Vector3(0, float(args.get("low", "1.3")), 0))
				player.look_at_point(p["at"] + Vector3(0, 0.3, 0))
				await get_tree().process_frame
	var met := 0
	if args.has("near"):
		# walk up to somebody
		var id: int = world.who_near(int(args["near"]))
		if args.has("collar") or args.has("grown"):
			# somebody grown, and standing up
			for k in range(int(args["near"]), 30):
				var w: Dictionary = world.person(world.who_near(k))
				if w.get("adult", false) and w.get("alive", false):
					id = world.who_near(k)
					break
		met = id
		var at: Vector3 = world.head_of(id)
		var t1 := Time.get_ticks_msec()
		while at == Vector3.ZERO and Time.get_ticks_msec() - t1 < 25000:
			# still being made
			await get_tree().process_frame
			at = world.head_of(id)
		if at != Vector3.ZERO:
			var q: Vector3 = world.beside(id, float(args.get("off", "1.6")))
			world.player_at(q)
			var d := at - (q + Vector3(0, 1.55, 0))
			player.yaw = atan2(-d.x, -d.z)
			player.pitch = atan2(d.y - 0.1, Vector2(d.x, d.z).length())
		await _linger(1.5)
		_tick("met somebody")
		var who: Dictionary = world.person(id)
		var how: Dictionary = world.inner(id)
		print("walked up to %s %d, %.1f m away: %s; %s, %s, %s" % [who.get("role", "nobody"), id, world.head_of(id).distance_to(player.cam.global_position), who.get("status", ""), how.get("stance", "?"), how.get("act", "?"), ", ".join(Array(how.get("plan", [])))])
	if args.has("creative"):
		creative(true)
	if args.has("capsules"):
		print("in the jar: ", world.show_capsules(int(args["capsules"])))
	if args.has("cell") and met > 0:
		world.show_cell(met, String(args["cell"]).replace("_", " "))
	if args.has("collar") and met > 0:
		# iron round somebody's neck, and a step or two back to look at it
		world.belt(7)
		print("collared: ", world.show_collar(met))
		var back := float(args.get("back", "1.6"))
		for k in 3:
			var h: Vector3 = world.head_of(met)
			var from: Vector3 = world.player_spot()
			var d := (from - h) * Vector3(1, 0, 1)
			world.player_at(world.settle(h * Vector3(1, 0, 1) + d.normalized().rotated(Vector3.UP, 0.25) * (1.0 + back * (k + 1) / 3.0) + Vector3(0, from.y, 0)))
			player.look_at_point(h - Vector3(0, float(args.get("low", "0.35")), 0))
			await _linger(0.8)
	if args.has("street"):
		await _by_the_road()
	if args.has("ride"):
		await _in_the_saddle()
	if args.has("wait"):
		# let it run: `wait=4` seconds of life
		var g0 := Time.get_ticks_msec()
		while Time.get_ticks_msec() - g0 < float(args["wait"]) * 1000.0:
			if met > 0 and world.head_of(met) != Vector3.ZERO:
				player.look_at_point(world.head_of(met) - Vector3(0, float(args.get("low", "0.35")), 0))
			await get_tree().process_frame
	if args.has("lay"):
		# weapons on the ground a step ahead, side by side, `row=3` of them: as `arm`, or `lay=12` for so many of anything
		var v: Array = Array(String(args["lay"]).split(",", false)).map(_piece) if not String(args["lay"]).is_valid_int() else range(int(args["lay"])).map(func(i): return _piece("::%d:%d" % [i % 6, i + 1]))
		var ahead := (player.look_dir() * Vector3(1, 0, 1)).normalized()
		var row := int(args.get("row", "3"))
		for i in v.size():
			if not v[i].is_empty():
				var at: Vector3 = world.player_spot() + ahead * (float(args.get("off", "1.8")) + (i / row) * 0.8) + ahead.cross(Vector3.UP) * (i % row - (row - 1) * 0.5) * 1.1
				world.arm_lay(v[i]["look"], world.settle(at + Vector3(0, 0.5, 0)))
				print("laid down: ", v[i]["name"])
		await _linger(4.0)
	# androids, and pieces of them: `droids=`, `heads=`, `pieces=`, `bear=`, `shelve=`
	await preload("res://scripts/studio_parts.gd").play(self, args)
	if args.has("work"):
		# somebody at work, wherever that is: `work=dusting` (`studio_work.gd`)
		await preload("res://scripts/studio_work.gd").run(self, args)
	if args.has("tour"):
		await _tour()
		return
	for k in String(args.get("press", "")).split(",", false):
		# keys held down while the picture is taken: `press=alt`
		Input.action_press(k)
	if args.has("screen"):
		var o := {}
		for k in ["page", "tab", "bench", "id", "tool"]:
			if args.has(k):
				o[k] = int(args[k]) if String(args[k]).is_valid_int() else args[k]
		if args.has("near") and not o.has("id"):
			o["id"] = met
		for k in ["talk", "trade", "mirror"]:
			if args.has(k):
				o[k] = true
		await preload("res://scripts/studio_windows.gd").before(self, args["screen"], o, args)
		open(args["screen"], o)
	if args.has("debug"):
		_debug()
	if args.has("tweak"):
		# how one is, for the picture: `tweak=relief:0,wanted:60,coins:120`
		for g in String(args["tweak"]).split(","):
			world.tweak(1, g.get_slice(":", 0), float(g.get_slice(":", 1)))
	if args.has("log"):
		# a line of every sort
		for l in [["The thug hits you in the left thigh.", "harm"], ["Hazel Thorn came back to %s with news of gem-bearing rock to the east." % hud.me["town"], "news"], ["Mira Vale gives you a loaf of bread.", "gift"], ["Something large passes overhead, quite silent.", "omen"], ["You have not the money for that.", "warn"], ["You have not the money for that.", "warn"], ["Cloverhollow is on your map now.", "word"]]:
			hud.toast(l[0], l[1])
	_tick("ready")
	t = Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < 1500:
		await get_tree().process_frame
	if args.has("bare"):
		hud.visible = false
	_blind(false)
	for i in 5:
		await RenderingServer.frame_post_draw
	_tick("drawn")
	if args.has("bolt"):
		fx.strike(player.look_dir() * Vector3(1, 0, 1) * float(args["bolt"]), 60.0)
		await RenderingServer.frame_post_draw
		await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png(args["shot"])
	print("photographed; %d people on screen" % world.cast_size().x)
	get_tree().quit()


## A weapon by its sort, maker, grade and number, as `class:maker:grade:seed`, and how worn it is (0 to 100) after that:
## any of them may be left out.
func _piece(s: String) -> Dictionary:
	var v := s.split(":")
	var l: Dictionary = world.arm_lists()
	var o := {}
	for i in 3:
		var k: String = ["class", "maker", "grade"][i]
		var n: String = v[i].replace("_", " ").to_lower() if i < v.size() else ""
		o[k] = 0
		if k == "grade" and n.is_valid_int():
			o[k] = int(n) + 1
		elif n != "":
			for j in l[k].size():
				if String(l[k][j]).to_lower().contains(n) and (o[k] == 0 or String(l[k][j]).length() < String(l[k][o[k]]).length()):
					o[k] = j
	o["worn"] = int(v[4]) if v.size() > 4 else 0
	return world.arm_roll(o, int(v[3]) if v.size() > 3 else 1)


## On the pavement of a street at least `street=7` metres wide, looking along it, until `carts=2` of them go
## by or `for=40` seconds are over. `off` from the kerb, `up` from the ground, `look` to the side.
func _by_the_road() -> void:
	var way: Dictionary = world.road_near(world.player_spot(), float(args["street"]))
	if way.is_empty():
		return
	var along := Vector3(-sin(way["yaw"]), 0, -cos(way["yaw"])) * (-1.0 if args.has("other") else 1.0)
	var at: Vector3 = way["at"] + along.cross(Vector3.UP) * (way["wide"] * 0.5 + float(args.get("off", "0.6"))) + Vector3(0, float(args.get("up", "0.5")), 0)
	print("a street ", way["wide"], " m wide at ", way["at"])
	world.god(true)
	var t0 := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t0 < float(args.get("for", "40")) * 1000.0:
		world.player_at(at)
		player.look_at_point(player.cam.global_position + along.rotated(Vector3.UP, deg_to_rad(float(args.get("look", "18")))) + Vector3(0, tan(deg_to_rad(float(args.get("pitch", "-4")))), 0))
		await get_tree().process_frame
		if Time.get_ticks_msec() - t0 > 8000 and world.frame(0.0, player.cam.global_position) == 0:
			var n := 0
			for m in world.rolling(player.cam.global_position):
				var p: Vector3 = m["at"]
				if player.cam.global_position.distance_to(p) < float(args.get("near", "34")) and player.cam.is_position_in_frustum(p):
					n += 1
			if n >= int(args.get("carts", "2")):
				print(n, " of them")
				return


## A seat in something: `ride=coach` (or `like` whatever people have here), `lantern`, `go=2` seconds
## onward, `chase` to see it from behind, `side=30` to look so far to the left.
func _in_the_saddle() -> void:
	var way: Dictionary = world.road_near(world.player_spot(), float(args.get("wide", "5")))
	var at: Vector3 = way.get("at", world.player_spot())
	if not way.is_empty():
		player.yaw = way["yaw"] + (PI if args.has("other") else 0.0)
		print("a road ", way["wide"], " m wide at ", at)
	world.player_at(at + Vector3(0, 1, 0))
	await _linger(2.0)
	at = world.settle(at)
	var make: String = String(args["ride"]).replace("_", " ")
	var id: int = world.loose_wheels(make, at, player.yaw, int(args.get("culture", "0")), int(args.get("tier", "2")), int(args.get("paint", "7")))
	await _linger(1.0)
	print("aboard: ", world.climb_in(id, int(args.get("seat", "0"))), ", at ", world.wheels_near(at, "").get("at", Vector3.ZERO))
	await _linger(1.0)
	if args.has("lantern"):
		world.player_lantern()
	if args.has("chase"):
		player.third = int(args["chase"])
	if args.has("go"):
		Input.action_press("forward")
		await get_tree().create_timer(float(args["go"])).timeout
		Input.action_release("forward")
	if args.has("turn"):
		Input.action_press("left" if float(args["turn"]) > 0.0 else "right")
	player.yaw += deg_to_rad(float(args.get("side", "0")))
	player.pitch = deg_to_rad(float(args.get("pitch", "-4")))


## Many screens in one go: `tour=bag,meet,talk,...`, each saved beside the first.
func _tour() -> void:
	var id: int = world.who_near(int(args.get("near", "0")))
	# (windows are photographed a good deal quicker with nothing going on behind them)
	_blind(args.has("blind"))
	for t in String(args["tour"]).split(","):
		var p := t.split(":")
		var n := p[0]
		var o := {}
		for i in range(1, p.size()):
			var kv := p[i].split("~")
			o[kv[0]] = (int(kv[1]) if kv[1].is_valid_int() else kv[1]) if kv.size() > 1 and kv[1] != "true" else true
		await preload("res://scripts/studio_windows.gd").before(self, n, o, args)
		if n in ["meet", "person", "droid"] and not o.has("id"):
			o["id"] = id
		if o.has("give"):
			world.gain(o["give"], 8)
		if o.has("send"):
			# a few words to whoever is nearest, and their thread
			world.text_to(id, String(o["send"]).replace("_", " "))
			o["with"] = id
		if o.has("read"):
			# something to read, written here and now: `pages:read~letter:n~3`
			var g: Dictionary = world.show_page(String(o["read"]).replace("_", " "), int(o.get("n", 1)))
			o.merge({"page": "book", "title": g["title"], "text": g["text"], "paper": g["paper"], "sign": g["sign"]})
		if o.has("letter"):
			world.show_letter()
		if o.has("ask"):
			# somebody has to decide something, and is asked first (with `mind=`)
			world.live(true, 1.0)
			for i in 4:
				world.show_questions()
				await _linger(2.5)
		if o.has("door"):
			# before a business somebody has thought of a name for (with `mind=`): `none:door~0:back~6:after~20`
			world.live(true, 1.0)
			await _linger(float(o.get("after", 15)))
			var v: Array = world.fronts().filter(func(f): return f["told"])
			print("over the doors: ", ", ".join(v.map(func(f): return f["front"])))
			if not v.is_empty():
				var f: Dictionary = v[int(o["door"]) % v.size()]
				var at: Vector3 = world.premises(f["town"], f["lot"])["door"]
				var room := func(d: Vector3) -> float: return world.clear_to(at + Vector3(0, 1.3, 0) + d * 0.9, d, 14.0)
				var out := [Vector3.FORWARD, Vector3.RIGHT, Vector3.BACK, Vector3.LEFT]
				out.sort_custom(func(a, b): return room.call(a) > room.call(b))
				var stand: Vector3 = world.settle(at + out[0] * float(o.get("back", 6)))
				world.god(true)
				var t2 := Time.get_ticks_msec()
				while Time.get_ticks_msec() - t2 < 2500:
					# (one looks from where one stands, and that is known a moment later)
					world.player_at(stand)
					player.look_at_point(at + Vector3(0, 2.2, 0))
					await get_tree().process_frame
		if n == "debug":
			_debug()
			overlay.full = not o.has("half") and not o.has("town")
			overlay.town = o.has("town")
		elif n != "none":
			open(n, o)
		var t0 := Time.get_ticks_msec()
		while Time.get_ticks_msec() - t0 < 1300 + int(o.get("hold", 0)):
			await get_tree().process_frame
		for b in String(o.get("press", "")).split("+", false):
			for h in screen._hot:
				if h[1] == b and h[2].is_valid():
					h[2].call()
					break
			t0 = Time.get_ticks_msec()
			while Time.get_ticks_msec() - t0 < 500:
				await get_tree().process_frame
		if o.has("tool"):
			screen.tool = o["tool"]
			if n == "admin":
				screen._choose(id)
				screen.dist = float(o.get("dist", 14))
			t0 = Time.get_ticks_msec()
			while Time.get_ticks_msec() - t0 < 1500:
				await get_tree().process_frame
		if o.has("at"):
			# the pointer over something, and long enough for what is said of it to be drawn: `at~640x300`
			var xy := String(o["at"]).split("x")
			screen.pointer = Vector2(float(xy[0]), float(xy[1]))
			await _linger(2.5)
		if o.has("asks"):
			# as if they had just offered one of these for sale: `meet:asks~rifle-cinderlock-3-3`
			var it := _piece(String(o["asks"]).replace("-", ":"))
			var they := screen
			var offer := [{"id": 0, "from": id, "text": "%s would sell you the %s for 120 coins" % [they.who["given"], it["name"]], "item": it.merged({"price": 120.0}), "work": false}]
			they.draw.connect(func(): they.asks = offer)
			await _linger(2.5)
		if o.has("say"):
			screen._say(int(o["say"]))
			t0 = Time.get_ticks_msec()
			while Time.get_ticks_msec() - t0 < 1500:
				await get_tree().process_frame
		if o.has("type"):
			screen.words = String(o["type"]).replace("_", " ")
			screen._type()
			t0 = Time.get_ticks_msec()
			while Time.get_ticks_msec() - t0 < int(o.get("wait", 5000)):
				await get_tree().process_frame
		_blind(false)
		for i in 3:
			await RenderingServer.frame_post_draw
		_blind(true)
		get_viewport().get_texture().get_image().save_png(String(args["shot"]).replace(".png", "_%s.png" % t.replace(":", "-").replace("~", "")))
		if n == "debug":
			_debug()
		shut_all()
		if o.has("hold"):
			break
	get_tree().quit()
