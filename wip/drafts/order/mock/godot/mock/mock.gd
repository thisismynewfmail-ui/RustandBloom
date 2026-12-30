extends Node
# both pages on a paper world: everything on them is pressed once, with the mouse, the arrows and a pad; then a picture, if there is a screen
class Ears:
	extends Node
	var me := {"name": "Ilse Marten", "lit": 1.0, "creative": false}
	func toast(s: String, _k := "word", _i := "") -> void:
		print("toast: ", s)
	func press(_p: Vector2, _d := true) -> bool:
		return false

class Play:
	extends Node
	var world: BloomWorld
	var hud: Node = Ears.new()
	var screen: Screen
	var player: Node = null
	var args := {}
	var layer := CanvasLayer.new()
	var last := ""
	func _init() -> void:
		add_child(layer)
	func sound(_n: String, _v := 1.0) -> void:
		pass
	func shut(s: Screen) -> void:
		s.finish()
		if s.get_parent():
			s.get_parent().remove_child(s)
		s.queue_free()
		if screen == s:
			screen = null
	func open(n: String, o := {}) -> void:
		last = n
		var s: Screen = load("res://scripts/ui/%s.gd" % n).new()
		s.name = n
		s.game = self
		s.world = world
		s.set_anchors_preset(Control.PRESET_FULL_RECT)
		s.size = Vector2(1600, 900)
		layer.add_child(s)
		screen = s
		s.begin(o)

var args := {}

func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		args[a.get_slice("=", 0)] = a.get_slice("=", 1)
	var g := Play.new()
	add_child(g)
	g.world = load("res://mock/world.gd").new()
	g.world.set_meta("black", int(args.get("black", "0")))
	var back := ColorRect.new()
	back.color = Color("2a2f33")
	back.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(back)
	for f in ["ui/works_intake", "ui/works_store", "ui/works_order", "ui/works_pickup", "ui/works_iron", "drill_order", "drill", "studio_windows", "game"]:
		var q: GDScript = load("res://scripts/%s.gd" % f)
		print(f, " ", "opens" if q and q.can_instantiate() else "DOES NOT OPEN")
	print("every one of them opens, or says why not")
	await _go(g)
	get_tree().quit()

func _wait(t: float) -> void:
	await get_tree().create_timer(t).timeout

func _keep(g: Node, name: String) -> void:
	if DisplayServer.get_name() == "headless" or not args.has("out"):
		return
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png("%s_%s.png" % [args["out"], name])
	print("saved ", name)

func _press(s: Screen, k: String) -> void:
	for h: Array in s._hot:
		if h[1] == k and h[2].is_valid():
			h[2].call()
			return
	print("nothing to press: ", k)

func _go(g: Node) -> void:
	var lot := Vector2i(1, 1)
	if String(args.get("page", "order")).contains("order"):
		g.open("works_order", {"lot": lot, "id": 77})
		var s: Screen = g.screen
		var o := {"class": "nandroid", "model": 0, "grade": 4}
		s.side.rig.build_droid(o)
		s.side.rig.visible = true
		s.side.is_ = "x"
		s.side.t = 0.0
		await _wait(float(args.get("wait", "2.0")))
		_press(s, "tickkeeps")
		_press(s, "overshellback")
		s._hers = "That is one of the nice ones."
		s._hers_t = 0.0
		await _wait(1.0)
		s.pointer = Vector2(760, 470)
		await _keep(g, "order")
		if DisplayServer.get_name() == "headless":
			for i in 7:
				_press(s, "tab%d" % i)
				await _wait(0.1)
				for k in s._of_the_tab().size():
					_press(s, "thing%d" % k)
					await _wait(0.1)
					for h: Array in s._hot.duplicate():
						if String(h[1]).begins_with("shape"):
							h[2].call()
							await _wait(0.05)
			for k in ["tickoff", "tickbare", "tickmyself", "tickbare", "overbackbone", "overbackbone"]:
				_press(s, k)
				await _wait(0.05)
			for w in [Vector2.LEFT, Vector2.UP, Vector2.RIGHT, Vector2.DOWN, Vector2.DOWN]:
				s._steer(w)
				await _wait(0.05)
				print("on ", s.over)
			s._leaf_by(1)
			await _wait(0.1)
		else:
			_press(s, "tab4")
			await _wait(1.2)
			await _keep(g, "hands")
			_press(s, "tab6")
			_press(s, "thing2")
			await _wait(1.2)
			await _keep(g, "helve")
			_press(s, "tab5")
			await _wait(0.6)
		_press(s, "sign")
		s._done = {"lot": 40312, "coins": -22.0}
		s._age = 0.0
		s.bad = false
		s.said = "Clementine is taken through the door on the left. Your half of the ticket is in your bag."
		await _wait(1.2)
		await _keep(g, "signed")
		print("signed: ", s._done, " ", s.said)
		_press(s, "on")
		await _wait(0.6)
	if String(args.get("page", "order,pickup")).contains("pickup"):
		if g.screen == null or String(g.screen.name) != "works_pickup":
			g.open("works_pickup", {"lot": lot})
		var s: Screen = g.screen
		await _wait(1.2)
		s.pointer = Vector2(980, 380)
		await _wait(0.6)
		await _keep(g, "pickup")
		for k in ["mine1", "mine2", "mine3", "mine0", "door6"]:
			_press(s, k)
			await _wait(0.2)
			print(s.pick, ": ", s._it().get("words", ""))
		_press(s, "look")
		await _wait(0.2)
		_press(s, "over")
		await _wait(0.4)
		print("said: ", s.said)
	print("through")
