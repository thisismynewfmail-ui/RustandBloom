extends Screen
## The gardener's view (F6): the world held still under the hand, seen from above.

const TOOLS := [["hand", "hand", "Move people"], ["pose", "person", "Set a figure"], ["rope", "rope", "Ropes and chains"], ["people", "plus", "Somebody new"], ["beasts", "ghost", "Animals and machines"], ["house", "house", "Raise a building"], ["blocks", "hammer", "Lay blocks"], ["items", "crate", "Furniture and things"], ["erase", "bin", "Take away"], ["sky", "sun", "Hour and weather"]]
const FOLK := ["Hearth", "Crown", "Metro", "Kuro", "Grau", "Yuki", "Deep", "Salt", "Ossu"]
const PARTS := ["wrists", "waist", "chest", "ankles"]
## Switches that decide what may happen to people: what the world calls them, what the page
## calls them, a picture, and what they do. (`garden::SWITCHES`)
const SWITCHES := [
	["god", "God Mode", "star", "They can be hurt and will act it, but mend a point a second, never drop below one, and never faint"],
	["paused", "Paused", "clock", "Their meters are paused: hunger, sleep, company and the rest stand still. They do not know it, and nothing else about them changes"],
	["sated", "No hunger", "food", "No hunger and no thirst: food and water stay full. Everything else runs as it always does"],
]

var tool := "hand"
var focus := Vector3.ZERO
var dist := 16.0
var turn := 0.6
var tilt := 0.95
var held_id := 0
var chosen := 0
var who := {}
var run := 0  # 0 still, 1 life, 2 fast
var god := false
var decrees := {}

var culture := 0
var male := false
var years := 25.0
var trade := 0
var part := 0
var chain := false
var tier := 2
var seed_value := 1
var quarter := 0
var designs := []
var design := 0
var blocks := PackedStringArray()
var block := 0
var high := 1.0
var items := []
var item := 0
var beast := 0
var find := ""
var stance := 0
var act := 0
var acts := PackedStringArray()
var age_text := ""
var sky := {"hour": 12.0, "cloud": 0.3, "rain": 0.0, "wind": 4.0, "temp": 14.0, "fog": 0.0, "snow": 0.0}
var pinned := false

var _ghost := MeshInstance3D.new()
var _from = null
var _spin := false
var _slide := false
var _t := 0.0
var _under := {}


func begin(_o: Dictionary) -> void:
	var p: Player = game.player
	focus = world.player_spot()
	turn = p.yaw
	p.hovering = true
	world.garden(true)
	god = world.is_god()
	decrees = world.decrees()
	designs = BloomWorld.designs(culture)
	blocks = BloomWorld.blocks()
	items = world.all_items()
	acts = NpcRig.acts()
	sky["hour"] = float(game.hud.me.get("hour", 12.0))
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	m.albedo_color = Color(0.95, 0.52, 0.68, 0.30)
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	_ghost.mesh = BoxMesh.new()
	_ghost.material_override = m
	_ghost.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_ghost.visible = false
	world.add_child(_ghost)


func finish() -> void:
	if held_id > 0:
		world.let_go(held_id)
	_ghost.queue_free()
	world.live(true, 1.0)
	world.garden(false)
	game.player.hovering = false


func key(e: InputEventKey) -> bool:
	if get_viewport().gui_get_focus_owner() is LineEdit:
		if e.keycode == KEY_ENTER:
			get_viewport().gui_get_focus_owner().release_focus()
			return true
		return false
	if e.is_action("shape"):
		quarter = (quarter + 1) % 4
		if chosen > 0 and tool in ["hand", "pose"]:
			world.turn_person(chosen, PI * 0.25)
		return true
	return false


# ------------------------------------------------------------- the eye above

func _process(dt: float) -> void:
	super(dt)
	var typing := get_viewport().gui_get_focus_owner() is LineEdit
	if not typing:
		var i := Input.get_vector("left", "right", "forward", "back")
		focus += Basis(Vector3.UP, turn) * Vector3(i.x, 0, i.y) * dt * dist * 1.1
		if Input.is_action_pressed("jump"):
			focus.y += dt * dist * 0.6
		if Input.is_action_pressed("crouch"):
			focus.y -= dt * dist * 0.6
	var cam: Camera3D = game.player.cam
	var b := Basis.from_euler(Vector3(-tilt, turn, 0))
	var to := Transform3D(b, focus + b.z * dist)
	cam.global_transform = cam.global_transform.interpolate_with(to, 1.0 - exp(-dt * 12.0))
	cam.fov = lerpf(cam.fov, 55.0, 1.0 - exp(-dt * 8.0))
	cam.cull_mask = 1 | 2 | 4
	world.face(-cam.global_basis.z)
	_t -= dt
	if _t <= 0.0:
		_t = 0.3
		if chosen > 0:
			var w: Dictionary = world.person(chosen)
			if not w.is_empty():
				who = w
	if held_id > 0:
		world.carry(held_id, _point() + Vector3(0, 0.75 + 0.06 * sin(age * 4.0), 0))
	_show_ghost()


func _ray() -> Array:
	var cam: Camera3D = game.player.cam
	return [cam.project_ray_origin(mouse), cam.project_ray_normal(mouse)]


## Where the pointer touches the ground, looking past people.
func _point() -> Vector3:
	var r := _ray()
	return r[0] + r[1] * maxf(world.clear_to(r[0], r[1], 260.0) - 0.01, 0.1)


func _show_ghost() -> void:
	var on := _on_ui() == false
	_ghost.visible = false
	if not on:
		return
	var p := _point()
	match tool:
		"house":
			if designs.is_empty():
				return
			var s: Vector2i = BloomWorld.house_size(designs[design]["arch"], culture, tier, seed_value)
			if quarter % 2 == 1:
				s = Vector2i(s.y, s.x)
			_ghost.visible = true
			_ghost.scale = Vector3(s.x, 6, s.y)
			_ghost.global_position = Vector3(floorf(p.x) - s.x / 2 + s.x * 0.5, floorf(p.y + 0.2) + 3, floorf(p.z) - s.y / 2 + s.y * 0.5)
		"blocks":
			var a := Vector3(_cell(p))
			var b: Vector3 = Vector3(_from) if _from != null else a
			var lo := a.min(b)
			var hi := a.max(b) + Vector3.ONE
			hi.y = lo.y + high
			_ghost.visible = true
			_ghost.scale = (hi - lo) + Vector3.ONE * 0.02
			_ghost.global_position = (lo + hi) * 0.5
		"people", "items", "beasts":
			_ghost.visible = true
			_ghost.scale = Vector3(0.5, 1.7, 0.5) if tool == "people" else Vector3(0.4, 0.4, 0.4)
			_ghost.global_position = p + Vector3(0, _ghost.scale.y * 0.5, 0)


func _cell(p: Vector3) -> Vector3i:
	return Vector3i(p.floor())


func _on_ui() -> bool:
	for h in _hot:
		if h[0].has_point(mouse):
			return true
	return false


# ------------------------------------------------------------- the hand

func _gui_input(e: InputEvent) -> void:
	if e is InputEventMouseMotion:
		mouse = e.position
		if _spin:
			turn = wrapf(turn - e.relative.x * 0.006, -PI, PI)
			tilt = clampf(tilt + e.relative.y * 0.005, 0.12, 1.5)
		elif _slide:
			focus += Basis(Vector3.UP, turn) * Vector3(-e.relative.x, 0, -e.relative.y) * dist * 0.0016
		return
	if e is InputEventMouseButton:
		mouse = e.position
		if e.button_index == MOUSE_BUTTON_RIGHT:
			_spin = e.pressed and not _on_ui()
			if _spin or not e.pressed:
				accept_event()
				return
		if e.button_index == MOUSE_BUTTON_MIDDLE:
			_slide = e.pressed
			return
		if not _on_ui():
			if e.pressed and e.button_index == MOUSE_BUTTON_WHEEL_UP:
				dist = clampf(dist * 0.88, 1.6, 140.0)
			elif e.pressed and e.button_index == MOUSE_BUTTON_WHEEL_DOWN:
				dist = clampf(dist * 1.14, 1.6, 140.0)
			elif e.button_index == MOUSE_BUTTON_LEFT:
				var f := get_viewport().gui_get_focus_owner()
				if f:
					f.release_focus()
				if e.pressed:
					_press()
				else:
					_release()
			accept_event()
			return
		if held_id > 0 and not e.pressed:
			_release()
	super(e)


func _press() -> void:
	var r := _ray()
	_under = world.pick(r[0], r[1], 260.0)
	var kind: String = _under.get("kind", "none")
	match tool:
		"hand", "pose", "rope":
			if kind == "person":
				_choose(_under["id"])
				if tool == "hand":
					held_id = chosen
					game.sound("pop", 0.5)
			elif tool == "rope" and chosen > 0 and kind == "block":
				var knot: Vector3 = _under["at"]
				var d := knot.distance_to(world.feet_of(chosen) + Vector3(0, 1.0, 0))
				world.tie(chosen, PARTS[part], knot, maxf(d, 0.6), chain)
				game.sound("knife", 0.6)
		"people":
			var id: int = world.conjure({"culture": culture, "male": male, "age": years, "role": BloomWorld.trades()[trade]}, world.settle(_point()))
			_choose(id)
			game.sound("pop", 0.7)
		"beasts":
			world.loose_beast(beast, world.settle(_point()))
			game.sound("pop", 0.7)
		"house":
			if designs.size() > 0:
				var p := _point()
				world.raise_house(designs[design]["arch"], culture, tier, seed_value, Vector3i(floori(p.x), floori(p.y + 0.2), floori(p.z)), quarter)
				game.sound("stone", 1.0)
				seed_value += 1
		"blocks":
			_from = _cell(_point())
		"items":
			var v := _found()
			if v.size() > 0:
				world.stand(v[mini(item, v.size() - 1)]["id"], _point(), turn + quarter * PI * 0.5, culture, tier)
				game.sound("wood", 0.5)
		"erase":
			world.erase()


func _release() -> void:
	if held_id > 0:
		var at: Vector3 = world.settle(_point())
		if Input.is_key_pressed(KEY_SHIFT):
			at = world.feet_of(held_id)
		world.carry(held_id, at)
		world.let_go(held_id)
		held_id = 0
		game.sound("soil_step", 0.6)
	if tool == "blocks" and _from != null:
		var a: Vector3i = _from
		var b := _cell(_point())
		world.fill(Vector3i(a.x, mini(a.y, b.y), a.z), Vector3i(b.x, mini(a.y, b.y) + int(high) - 1, b.z), blocks[block])
		_from = null


func _choose(id: int) -> void:
	chosen = id
	who = world.person(id)
	age_text = "%d" % int(who.get("age", 0.0))


func _found() -> Array:
	if find == "":
		return items
	return items.filter(func(i): return find.to_lower() in String(i["name"]))


# ------------------------------------------------------------- the toolbar

func paint() -> void:
	modulate.a = clampf(age / 0.15, 0.0, 1.0)
	var bar := Rect2(14, 14, 100, TOOLS.size() / 2 * 48 + 232)
	UI.panel(self, bar, 18)
	hot("bar", bar, Callable())
	for i in TOOLS.size():
		var t: Array = TOOLS[i]
		knob("tool" + t[0], bar.position + Vector2(28 + (i % 2) * 44, 32 + (i / 2) * 46), 18, t[1], func(): tool = t[0]; _from = null, tool == t[0], t[2])
	var row := 32 + (TOOLS.size() / 2) * 46
	knob("god", bar.position + Vector2(28, row), 18, "crown", func(): god = not god; world.god(god), god, "Your own God Mode: nothing hurts, nothing is wanted, everything breaks", UI.BRASS)
	knob("flower", bar.position + Vector2(72, row), 18, "bloom", func(): game.creative(not game.hud.me.get("creative", false)), game.hud.me.get("creative", false), "Creative mode (%s)" % Prefs.hint("creative"), UI.BLOOM.darkened(0.2))
	# and the same three for everybody there is
	UI.text(self, bar.position + Vector2(50, row + 40), "Everybody", 13, UI.PALE, "bold", 1)
	for i in SWITCHES.size():
		var q: Array = SWITCHES[i]
		knob("all" + q[0], bar.position + Vector2(20 + i * 30, row + 58), 12, q[2], _ordain.bind(0, q[0]), decrees.get(q[0], false), "%s, for everybody alive and to come: %s" % [q[1], q[3].substr(0, 1).to_lower() + q[3].substr(1)], UI.BRASS if i == 0 else UI.ENAMEL)
	var y := bar.position.y + 46 + (TOOLS.size() / 2 + 1) * 46 + 50
	for i in 3:
		knob("run%d" % i, bar.position + Vector2(20 + i * 30, y + 10), 12, ["pause", "play", "faster"][i], _run.bind(i), run == i, ["Held still, and weightless", "Let it live", "Five times as fast"][i])
	knob("shut", bar.position + Vector2(50, y + 44), 14, "door", close, false, "Back into your own eyes", UI.RUST)
	_panel(Rect2(126, 14, 300, 0))
	if chosen > 0 and tool in ["hand", "pose", "rope", "people"] and not who.is_empty():
		_inspect(Rect2(size.x - 356, 14, 342, size.y - 28))
	var tip := {"hand": "Drag people about. Shift leaves them hanging in the air.", "pose": "Choose somebody, then a stance.", "rope": "Choose somebody, then a place to tie them to.", "people": "Press the ground.", "beasts": "Press the ground. They wake when time does.", "house": "Press the ground. R turns it.", "blocks": "Drag out a floor plan.", "items": "Press where it should stand. R turns it.", "erase": "Press what should go.", "sky": ""}[tool] as String
	UI.text(self, Vector2(size.x * 0.5, size.y - 18), tip + "   Right-drag turns the view, scroll comes closer, walking keys move it.", 15, UI.PALE, "text", 1)


func _run(i: int) -> void:
	run = i
	world.garden(i == 0)
	world.live(true, [1.0, 1.0, 5.0][i])


func _cultures(at: Vector2, w: float) -> float:
	for i in FOLK.size():
		button("cu%d" % i, Rect2(at + Vector2((i % 3) * (w / 3.0), (i / 3) * 32), Vector2(w / 3.0 - 6, 26)), FOLK[i], func(): culture = i; designs = BloomWorld.designs(i); design = 0, {"on": culture == i})
	return 98.0


func _panel(r: Rect2) -> void:
	if tool in ["hand", "erase"]:
		return
	var h: float = {"pose": 470.0, "rope": 250.0, "people": 400.0, "beasts": 420.0, "house": 600.0, "blocks": 520.0, "items": 640.0, "sky": 420.0}[tool]
	r.size.y = minf(h, size.y - 60)
	UI.panel(self, r, 18)
	hot("panel", r, Callable())
	var x := r.position.x + 18
	var y := r.position.y + 18
	var w := r.size.x - 36
	match tool:
		"pose":
			UI.text(self, Vector2(x, y + 12), "Stance", 15, UI.PALE, "bold")
			var v := BloomWorld.stances()
			rows("st", Rect2(x, y + 18, w, 192), v.size(), 32.0, func(i, b): button("s%d" % i, b.grow_individual(0, 0, -4, -5), v[i], _pose.bind(i, act), {"on": stance == i}))
			UI.text(self, Vector2(x, y + 230), "Gesture", 15, UI.PALE, "bold")
			rows("ac", Rect2(x, y + 236, w, 196), acts.size(), 28.0, func(i, b): button("a%d" % i, b.grow_individual(0, 0, -4, -4), acts[i].replace("_", " "), _pose.bind(stance, i), {"on": act == i}))
		"rope":
			UI.text(self, Vector2(x, y + 12), "Held by", 15, UI.PALE, "bold")
			for i in 4:
				button("pt%d" % i, Rect2(x + (i % 2) * (w * 0.5), y + 20 + (i / 2) * 36, w * 0.5 - 8, 29), PARTS[i], func(): part = i, {"on": part == i})
			toggle("chain", Rect2(x, y + 98, w, 28), "Chain rather than rope", chain, func(v): chain = v)
			var all: Array = world.ropes()
			UI.text(self, Vector2(x, y + 146), "Tied: %d" % all.size(), 14, UI.PALE)
			var k := 0
			for q in all:
				if q["who"] != chosen or k > 1:
					continue
				slider("len%d" % q["id"], Rect2(x, y + 154 + k * 34, 150, 26), q["len"], 0.4, 12.0, func(v): world.rope_length(q["id"], v), "%.1f m" % q["len"])
				knob("un%d" % q["id"], Vector2(x + w - 14, y + 167 + k * 34), 12, "cross", func(): world.untie(q["id"]), false, "Untie", UI.RUST)
				k += 1
		"people":
			y += _cultures(Vector2(x, y), w)
			button("sex", Rect2(x, y + 6, 110, 32), "Man" if male else "Woman", func(): male = not male)
			slider("ag", Rect2(x + 124, y + 6, 100, 32), years, 1.0, 90.0, func(v): years = v, "%d" % int(years), 1.0)
			UI.text(self, Vector2(x, y + 62), "Trade", 15, UI.PALE, "bold")
			var v := BloomWorld.trades()
			rows("tr", Rect2(x, y + 70, w, r.end.y - y - 84), v.size(), 29.0, func(i, b): button("t%d" % i, b.grow_individual(0, 0, -4, -4), v[i], func(): trade = i, {"on": trade == i}))
		"beasts":
			var v := BloomWorld.creatures()
			rows("be", Rect2(x, y, w, r.end.y - y - 60), v.size(), 29.0, func(i, b): button("e%d" % i, b.grow_individual(0, 0, -4, -4), v[i], func(): beast = i, {"on": beast == i}))
			button("raid", Rect2(x, r.end.y - 46, w, 32), "Send for the night shift", func(): world.raid(), {"icon": "bell", "tone": UI.RUST})
		"house":
			y += _cultures(Vector2(x, y), w)
			slider("tier", Rect2(x, y + 4, 130, 30), tier, 0.0, 4.0, func(v): tier = int(v), ["hovel", "plain", "decent", "handsome", "grand"][tier], 1.0)
			knob("dice", Vector2(x + w - 16, y + 19), 15, "swap", func(): seed_value = randi() % 100000, false, "Another of the same")
			field("find", Rect2(x, y + 42, w, 30), find, func(t): find = t, "look for")
			var v := designs.filter(func(d): return find == "" or find.to_lower() in String(d["name"]).to_lower())
			button("crew", Rect2(x, r.end.y - 44, w, 32), "Have a crew build the nearest plot", _crew, {"icon": "hammer", "size": 14, "tip": "The town's own builders, one block at a time"})
			rows("ds", Rect2(x, y + 82, w, r.end.y - y - 138), v.size(), 29.0, func(i, b): button("d%d" % i, b.grow_individual(0, 0, -4, -4), v[i]["name"], func(): design = designs.find(v[i]); tier = clampi(tier, v[i]["least"], v[i]["most"]), {"on": designs.find(v[i]) == design}))
		"blocks":
			slider("high", Rect2(x, y, 170, 30), high, 1.0, 24.0, func(v): high = v, "%d high" % int(high), 1.0)
			field("find", Rect2(x, y + 38, w, 30), find, func(t): find = t, "look for")
			var ix := []
			for i in blocks.size():
				if find == "" or find.to_lower() in blocks[i]:
					ix.append(i)
			rows("bl", Rect2(x, y + 78, w, r.end.y - y - 94), ix.size(), 34.0, func(i, b):
				button("b%d" % i, b.grow_individual(-36, 0, -4, -4), blocks[ix[i]], func(): block = ix[i], {"on": block == ix[i]})
				var t: Texture2D = world.icon(BloomWorld.block_id(blocks[ix[i]]), 0)
				if t:
					draw_texture_rect(t, Rect2(b.position, Vector2(30, 30)), false))
		"items":
			field("find", Rect2(x, y, w, 30), find, func(t): find = t; item = 0, "look for")
			var v := _found()
			var cols := 5
			rows("it", Rect2(x, y + 40, w, r.end.y - y - 86), ceili(v.size() / float(cols)), 52.0, func(i, b):
				for j in cols:
					var n: int = i * cols + j
					if n >= v.size():
						break
					var q := Rect2(b.position + Vector2(j * 51, 0), Vector2(47, 47))
					var id := "i%d" % n
					UI.slot(self, q, n == item, warm(id) > 0.3)
					UI.stack(self, q, v[n], world)
					hot(id, q, func(): item = n, v[n]["name"]))
			if v.size() > 0:
				button("mine", Rect2(x, r.end.y - 42, w, 30), "Put one in my bag", func(): world.gain(v[mini(item, v.size() - 1)]["name"], 1), {"icon": "bag"})
		"sky":
			var k := 0
			for q in [["hour", "Hour", 0.0, 23.9, "%.1f"], ["cloud", "Cloud", 0.0, 1.0, "%.2f"], ["rain", "Rain", 0.0, 1.0, "%.2f"], ["wind", "Wind", 0.0, 26.0, "%.0f m/s"], ["temp", "Warmth", -20.0, 38.0, "%.0f C"], ["fog", "Fog", 0.0, 1.0, "%.2f"], ["snow", "Lying snow", 0.0, 1.0, "%.2f"]]:
				UI.text(self, Vector2(x, y + 20 + k * 40), q[1], 15, UI.PAPER, "bold")
				slider("w" + q[0], Rect2(x + 84, y + 2 + k * 40, 110, 28), sky[q[0]], q[2], q[3], _sky.bind(q[0]), q[4] % sky[q[0]])
				k += 1
			button("free", Rect2(x, r.end.y - 50, w, 34), "Let the weather go its own way", func(): world.free_weather(); pinned = false, {"off": not pinned})


func _sky(v: float, k: String) -> void:
	sky[k] = v
	if k == "hour":
		world.set_hour(v)
	else:
		pinned = true
		world.pin_weather(sky)


func _pose(s: int, a: int) -> void:
	stance = s
	act = a
	if chosen > 0:
		world.pose(chosen, BloomWorld.stances()[s], acts[a])


# ------------------------------------------------------------- whoever is chosen

func _inspect(r: Rect2) -> void:
	UI.panel(self, r, 18)
	hot("who", r, Callable())
	var x := r.position.x + 18
	var y := r.position.y + 16
	var w := r.size.x - 36
	UI.text(self, Vector2(x, y + 20), who["name"], 25, UI.PAPER, "title")
	knob("bye", Vector2(r.end.x - 24, y + 12), 13, "cross", func(): chosen = 0, false, "Let them be", UI.RUST)
	y += 28
	y += para(Vector2(x, y), "%s. %s" % [String(who["role"]).capitalize(), who["status"]], w, 13, UI.PALE, 2) + 8
	# an age is a number somebody types
	UI.text(self, Vector2(x, y + 21), "Age", 15, UI.PALE, "bold")
	field("age", Rect2(x + 44, y, 70, 30), age_text, func(t): age_text = t)
	button("apply", Rect2(x + 122, y, 80, 30), "Apply", func():
		if age_text.is_valid_float():
			world.set_age(chosen, float(age_text))
			who = world.person(chosen), {"off": not age_text.is_valid_float()})
	button("look", Rect2(x + 212, y, w - 212, 30), "Look in", func(): var i := chosen; game.open("person", {"id": i}))
	y += 40
	var posed: bool = world.is_posed(chosen)
	button("wake", Rect2(x, y, w, 32), "Give them back their mind" if posed else "They are themselves", func(): world.waken(chosen), {"icon": "mind", "off": not posed, "tone": UI.BLOOM.darkened(0.3)})
	y += 40
	# side by side: what may happen to this one
	var fate: Dictionary = who["fate"]
	for i in SWITCHES.size():
		var q: Array = SWITCHES[i]
		button("sw%d" % i, Rect2(x + i * (w / 3.0), y, w / 3.0 - 6, 32), q[1], _ordain.bind(chosen, q[0]), {"on": fate[q[0]], "icon": q[2], "size": 13, "tip": q[3]})
	y += 40
	for i in 4:
		button("do%d" % i, Rect2(x + i * (w / 4.0), y, w / 4.0 - 6, 30), ["Heal", "Kill", "Follow", "Enrich"][i], _act_on.bind(i), {"tone": UI.RUST if i == 1 else UI.ENAMEL})
	y += 42
	var needs: Array = who["needs"]
	for i in needs.size():
		var p := Vector2(x + (i % 2) * (w * 0.5), y + (i / 2) * 27)
		UI.icon(self, p + Vector2(9, 12), Hud.NEEDS[i][1], 19)
		slider("n%d" % i, Rect2(p + Vector2(26, 0), Vector2(w * 0.5 - 50, 24)), needs[i]["v"], 0.0, 1.0, _need.bind(needs[i]["name"]))
		hot("nt%d" % i, Rect2(p, Vector2(22, 24)), Callable(), String(needs[i]["name"]).capitalize())
	y += 139
	# the other half of company: how much of it they have had
	UI.icon(self, Vector2(x + 9, y + 12), "people", 19)
	slider("crowd", Rect2(x + 26, y, w * 0.5 - 50, 24), who["crowded"], 0.0, 1.0, _need.bind("crowded"))
	UI.text(self, Vector2(x + w * 0.5, y + 17), "tired of people" if who["crowded"] > 0.6 else ("pining for them" if needs[5]["v"] < 0.3 else "easy in company"), 13, UI.PALE)
	hot("ct", Rect2(x, y, 22, 24), Callable(), "How much of other people they have had: it wears off alone. %s" % _sociable(who["warm"]))
	y += 30
	var moods: Array = who["moods"]
	for i in moods.size():
		var p := Vector2(x + (i % 2) * (w * 0.5), y + (i / 2) * 27)
		UI.text(self, p + Vector2(0, 17), moods[i]["name"], 13, UI.PALE)
		slider("m%d" % i, Rect2(p + Vector2(62, 0), Vector2(w * 0.5 - 86, 24)), moods[i]["v"], 0.0, 1.0, _need.bind(moods[i]["name"]))
	y += ceili(moods.size() / 2.0) * 27 + 10
	if who["adult"]:
		UI.text(self, Vector2(x, y + 12), "Wearing", 15, UI.PALE, "bold")
		y += 20
		var n := 0
		for g in who["wear"]:
			if not g.has("item"):
				continue
			var b := Rect2(x + (n % 6) * 51, y + (n / 6) * 52, 46, 46)
			var k := "g%d" % n
			n += 1
			var base: bool = g["slot"] in ["InnerTop", "InnerBottom"]
			UI.slot(self, b, not g["off"], warm(k) > 0.3)
			UI.stack(self, b, g["item"], world, g["off"])
			hot(k, b, _wear.bind(g["slot"], not g["off"]) if not base else Callable(), "%s%s" % [g["item"]["name"], ", stays on" if base else ""])
		y += ceili(n / 6.0) * 52 + 14
		if y < size.y - 150:
			skins("skin", Rect2(x, y, w, 0), chosen, func(): who = world.person(chosen))


func _crew() -> void:
	var at: Vector3 = world.call_crew(focus, 6)
	if at == Vector3.ZERO:
		game.hud.toast("No plot stands empty near here.", "hammer")
		return
	focus = at
	game.hud.toast("The builders have been sent for. Let time run to watch them.", "hammer")


func _wear(slot: String, off: bool) -> void:
	world.undress(chosen, slot, off)
	who = world.person(chosen)


## What sort of company they are, in a few words.
static func _sociable(v: float) -> String:
	return ["They would sooner have a wall for company.", "A little of anybody goes a long way with them.", "They take people as they come.", "They like a houseful.", "They have never been to a party they wanted to leave."][clampi(int(v * 5.0), 0, 4)]


func _ordain(id: int, k: String) -> void:
	var on: bool = decrees.get(k, false) if id == 0 else who["fate"][k]
	world.ordain(id, k, not on)
	decrees = world.decrees()
	if chosen > 0:
		who = world.person(chosen)


func _need(v: float, k: String) -> void:
	world.tweak(chosen, k, v)
	if k == "crowded":
		who["crowded"] = v
	for l in [who["needs"], who["moods"]]:
		for n in l:
			if n["name"] == k:
				n["v"] = v


func _act_on(i: int) -> void:
	match i:
		0: world.tweak(chosen, "heal", 1.0)
		1: world.tweak(chosen, "kill", 1.0)
		2: world.order(chosen, "home" if who["follows"] else "follow")
		3: world.tweak(chosen, "coins", who["coins"] + 500.0)
	who = world.person(chosen)
