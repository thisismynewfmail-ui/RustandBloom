extends Node
## Pages with canned answers, one after the other in one run: `do=/abs/orders.gd`, a script with `func run(m) -> void` in it.
class FakeHud:
	var me := {"coins": 143.5, "belt": [], "slot": 0, "lit": 0.7}
	func toast(t, _k = "", _i = "") -> void: print("toast: ", t)
	func press(_a, _b) -> bool: return false
var hud := FakeHud.new()
var world = preload("res://scripts/mock_works.gd").new()
var screen: Screen
var player = null
var args := {}
var rig: Node3D
func sound(_a, _b = 1.0) -> void: pass
func open(n: String, o := {}) -> void: print("open ", n, " ", o)
func shut(s) -> void: print("shut")
func _ready() -> void:
	# (no picture is drawn that nobody keeps: it is a slow machine)
	RenderingServer.render_loop_enabled = false
	Engine.max_fps = 30
	for a in OS.get_cmdline_user_args():
		args[a.get_slice("=", 0)] = a.get_slice("=", 1) if a.contains("=") else "1"
	var back := TextureRect.new()
	if args.has("back"):
		back.texture = ImageTexture.create_from_image(Image.load_from_file(args["back"]))
		back.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		back.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	var under := ColorRect.new()
	under.color = Color("2a3230")
	under.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(under)
	back.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(back)
	if args.has("figure"):
		await figure(args["figure"])
	var s := GDScript.new()
	s.source_code = FileAccess.get_file_as_string(args["do"])
	if s.reload() == OK:
		await s.new().run(self)
	get_tree().quit()
func page(n: String, o := {}) -> Screen:
	if screen:
		screen.finish()
		screen.queue_free()
	screen = load("res://scripts/ui/%s.gd" % n).new()
	screen.name = n
	screen.game = self
	screen.world = world
	add_child(screen)
	if not o.has("lot"):
		o["lot"] = Vector2i(1, 2)
	screen.begin(o)
	await wait(0.6)
	return screen
func press(id: String) -> bool:
	for i in range(screen._hot.size() - 1, -1, -1):
		var h: Array = screen._hot[i]
		if h[1] == id and h[2].is_valid():
			h[2].call()
			return true
	print("nothing to press called ", id, " among ", screen._hot.map(func(h): return h[1]))
	return false
func over(id: String) -> void:
	for h in screen._hot:
		if h[1] == id:
			screen.pointer = h[0].get_center()
func shoot(path: String) -> void:
	var t := Time.get_ticks_msec()
	var n := 0
	while Time.get_ticks_msec() - t < 45000 and (ArmsCard.wet() > 0 or Time.get_ticks_msec() - t < 500):
		n += 1
		await get_tree().process_frame
	print("dry after ", Time.get_ticks_msec() - t, " ms, ", n, " frames, still wet: ", ArmsCard.wet())
	RenderingServer.render_loop_enabled = true
	for i in 3:
		await RenderingServer.frame_post_draw
		print("  drawn ", Time.get_ticks_msec())
	get_viewport().get_texture().get_image().save_png(path)
	RenderingServer.render_loop_enabled = false
	print("photographed ", path.get_file(), " at ", Time.get_ticks_msec())
func wait(s: float) -> void:
	print("  waits ", s, " at ", Time.get_ticks_msec())
	await get_tree().create_timer(s).timeout
# one of them, really built, where the second camera can see it
func figure(k: String) -> void:
	if rig:
		rig.queue_free()
	else:
		var w := WorldEnvironment.new()
		w.environment = Environment.new()
		w.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
		w.environment.ambient_light_color = Color("9db4c8")
		w.environment.ambient_light_energy = 0.6
		add_child(w)
		var sun := DirectionalLight3D.new()
		sun.rotation_degrees = Vector3(-40, -30, 0)
		add_child(sun)
	rig = NpcRig.new()
	add_child(rig)
	var o := {"class": "nandroid", "model": String(args.get("model", "0")), "grade": "3", "seed": "3"}
	if k == "head":
		o["lose"] = "torso"
	print(rig.build_droid(o))
	await wait(0.2)
	var b := AABB()
	for n in rig.find_children("*", "VisualInstance3D", true, false):
		var q: AABB = n.global_transform * n.get_aabb()
		b = q if not b.has_volume() else b.merge(q)
		n.layers = 8
	rig.position.y -= b.position.y
	b.position.y = 0.0
	world.fig_tall = 0.37 if k == "head" else 1.6
	var c := b.get_center()
	world.fig_room = AABB(Vector3(c.x - 0.342, -0.009, c.z - 0.345), Vector3(0.684, 0.531, 0.690)) if k == "head" else b
	world.fig_face = Vector3(c.x, 0.2 if k == "head" else b.size.y * 0.85, c.z)
