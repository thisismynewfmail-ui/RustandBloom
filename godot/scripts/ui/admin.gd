extends Screen
## The gardener's view (F6): the world held still under the hand, seen from above.

const TOOLS := [
	["hand", "hand", "Move people", ""], ["pose", "person", "Set a figure", "Stance"], ["rope", "rope", "Ropes and chains", "Ropes"], ["people", "people", "Somebody new", "Newcomer"], ["beasts", "ghost", "Animals and machines", "Beasts"],
	["house", "house", "Raise a building", "Building"], ["blocks", "wall", "Lay blocks", "Blocks"], ["items", "crate", "Furniture and things", "Things"], ["erase", "bin", "Take away", ""], ["sky", "sun", "Hour and weather", "Weather"],
	["arms", "swords", "Weapons", "Weapons"],
]
const FOLK := ["Hearth", "Crown", "Metro", "Kuro", "Grau", "Yuki", "Deep", "Salt", "Ossu"]
const PARTS := ["wrists", "waist", "chest", "ankles"]
const TIERS := ["hovel", "plain", "decent", "handsome", "grand"]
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
var arms := {}  # what a weapon can be asked to be: lists of words, "any" first
var arm := {"class": 0, "maker": 0, "grade": 0, "load": 0}
var piece := {}  # the one on the bench, as the bag would show it
var rack := []  # and as many again to choose from
var opinion := ""  # what whoever is chosen makes of it

var _ghost := MeshInstance3D.new()
var _from = null
var _spin := false
var _slide := false
var _t := 0.0
var _aim := {}
var _cords := []  # all the ropes there are, as they were when anybody last had time to say


func begin(o: Dictionary) -> void:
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
	arms = world.arm_lists()
	_roll_arm()
	acts = NpcRig.acts()
	sky["hour"] = float(game.hud.me.get("hour", 12.0))
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	m.albedo_color = Color(UI.GLOW, 0.15)
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	_ghost.mesh = BoxMesh.new()
	_ghost.material_override = m
	_ghost.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_ghost.visible = false
	world.add_child(_ghost)
	tool = o.get("tool", tool)
	if o.get("id", 0) > 0:
		_choose(o["id"])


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
			_think()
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
		"people", "items", "beasts", "arms":
			_ghost.visible = true
			_ghost.scale = {"people": Vector3(0.5, 1.7, 0.5), "arms": Vector3(0.9, 0.12, 0.9)}.get(tool, Vector3(0.4, 0.4, 0.4))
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
	_aim = world.pick(r[0], r[1], 260.0)
	var kind: String = _aim.get("kind", "none")
	match tool:
		"hand", "pose", "rope":
			if kind == "person":
				_choose(_aim["id"])
				if tool == "hand":
					held_id = chosen
					game.sound("pop", 0.5)
			elif tool == "rope" and chosen > 0 and kind == "block":
				var knot: Vector3 = _aim["at"]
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
		"arms":
			if kind == "person":
				_choose(_aim["id"])
			elif not piece.is_empty():
				world.arm_lay(piece["look"], _point())
				game.sound("metal", 0.5)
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
	_think()


func _found() -> Array:
	if find == "":
		return items
	return items.filter(func(i): return find.to_lower() in String(i["name"]))


# ------------------------------------------------------------- the toolbox

const LEFT := 184.0

func paint() -> void:
	modulate.a = clampf(age / 0.15, 0.0, 1.0)
	var bar := Rect2(12, 12, LEFT, 538)
	var q := pane("bar", bar, "Garden", "globe", close, "Back into your own eyes", "lamp_green")
	var each := (q.size.x + 4.0) * 0.5
	for i in TOOLS.size():
		var t: Array = TOOLS[i]
		_tool("tool" + t[0], Rect2(q.position + Vector2((i % 2) * each, (i / 2) * 50.0), Vector2(each - 4.0, 46)), t[1], func(): tool = t[0]; _from = null; find = "", tool == t[0], t[2])
	var y := q.position.y + ceili(TOOLS.size() / 2.0) * 50.0 + 6.0
	y += UI.heading(self, Vector2(q.position.x, y), "You", q.size.x, UI.TEXT, 12)
	_tool("god", Rect2(q.position.x, y - 4, each - 4.0, 42), "crown", func(): god = not god; world.god(god), god, "Your own God Mode: nothing hurts, nothing is wanted, everything breaks", UI.AMBER)
	_tool("flower", Rect2(q.position.x + each, y - 4, each - 4.0, 42), "bloom", func(): game.creative(not game.hud.me.get("creative", false)), game.hud.me.get("creative", false), "Creative mode (%s)" % Prefs.hint("creative"), UI.ROSE)
	y += 46.0
	# and the same three for everybody there is
	y += UI.heading(self, Vector2(q.position.x, y), "Everybody", q.size.x, UI.TEXT, 12)
	var third := (q.size.x + 3.0) / 3.0
	for i in SWITCHES.size():
		var w: Array = SWITCHES[i]
		_tool("all" + w[0], Rect2(q.position.x + i * third, y - 4, third - 3.0, 34), w[2], _ordain.bind(0, w[0]), decrees.get(w[0], false), "%s, for everybody alive and to come: %s" % [w[1], w[3].substr(0, 1).to_lower() + w[3].substr(1)], UI.AMBER)
	y += 38.0
	y += UI.heading(self, Vector2(q.position.x, y), "Time", q.size.x, UI.TEXT, 12)
	for i in 3:
		_tool("run%d" % i, Rect2(q.position.x + i * third, y - 4, third - 3.0, 34), ["pause", "play", "faster"][i], _run.bind(i), run == i, ["Held still, and weightless", "Let it live", "Five times as fast"][i])
	_panel(Rect2(12 + LEFT + 6, 12, 388, 0))
	if chosen > 0 and tool in ["hand", "pose", "rope", "people", "arms"] and not who.is_empty():
		_inspect(Rect2(size.x - 446, 12, 434, size.y - 24))
	var tip := {"hand": "Drag people about. Shift leaves them hanging in the air.", "pose": "Choose somebody, then a stance.", "rope": "Choose somebody, then a place to tie them to.", "people": "Press the ground.", "beasts": "Press the ground. They wake when time does.", "house": "Press the ground. R turns it.", "blocks": "Drag out a floor plan.", "items": "Press where it should stand. R turns it.", "erase": "Press what should go.", "sky": "", "arms": "Press the ground to lay it there, or somebody to choose them."}[tool] as String
	# along the bottom, between whatever windows stand there
	var a := 12.0 + LEFT + 14.0
	var b := size.x - (460.0 if chosen > 0 and tool in ["hand", "pose", "rope", "people", "arms"] else 14.0)
	var lines := UI.flow(tip + "   Right-drag turns the view, scroll comes closer, walking keys move it." if tip != "" else "Right-drag turns the view, scroll comes closer, walking keys move it.", 16, b - a - 60.0)
	var w := 0.0
	for l in lines:
		w = maxf(w, UI.width(l, 16))
	var c := Rect2((a + b - w) * 0.5 - 30.0, size.y - 20.0 - lines.size() * 21.0, w + 44.0, lines.size() * 21.0 + 10.0)
	draw_rect(c, Color(0, 0, 0, 0.72))
	UI.frame(self, c, UI.EDGE)
	UI.icon(self, c.position + Vector2(16, 16), "help", 14, UI.DIM)
	for i in lines.size():
		UI.text(self, c.position + Vector2(30, 21 + i * 21), lines[i], 16, UI.TEXT)


## A key in the toolbox.
func _tool(k: String, r: Rect2, icon: String, fn: Callable, on: bool, tip: String, light := UI.GLOW) -> void:
	UI.key(self, Rect2(r.position + Vector2(0, 1.0 if _down == k else 0.0), r.size), icon, 2 if on else (1 if warm(k) > 0.4 else 0), light)
	hot(k, r, fn, tip)


func _run(i: int) -> void:
	run = i
	world.garden(i == 0)
	world.live(true, [1.0, 1.0, 5.0][i])


func _cultures(at: Vector2, w: float) -> float:
	var h := UI.heading(self, at, "Whose people", w)
	for i in FOLK.size():
		button("cu%d" % i, Rect2(at + Vector2((i % 3) * (w + 5.0) / 3.0, h + (i / 3) * 33), Vector2((w - 10.0) / 3.0, 29)), FOLK[i], func(): culture = i; designs = BloomWorld.designs(i); design = 0, {"on": culture == i, "size": 14})
	return h + 107.0


func _panel(r: Rect2) -> void:
	if tool in ["hand", "erase"]:
		return
	var h: float = {"pose": 610.0, "rope": 344.0, "people": 600.0, "beasts": 560.0, "house": 760.0, "blocks": 700.0, "items": 760.0, "sky": 440.0, "arms": 560.0}[tool]
	r.size.y = minf(h, size.y - 60)
	var name := ""
	var icon := ""
	for t in TOOLS:
		if t[0] == tool:
			icon = t[1]
			name = t[3]
	var q := pane("panel", r, name, icon)
	var x := q.position.x
	var y := q.position.y
	var w := q.size.x
	match tool:
		"pose":
			y += UI.heading(self, q.position, "Stance", w)
			var v := BloomWorld.stances()
			rows("st", Rect2(x, y, w, 224), v.size(), 32.0, func(i, b): choice("s%d" % i, b, i, String(v[i]).capitalize(), stance == i, _pose.bind(i, act)))
			y += 236.0
			y += UI.heading(self, Vector2(x, y), "Gesture", w)
			rows("ac", Rect2(x, y, w, q.end.y - y), acts.size(), 29.0, func(i, b): choice("a%d" % i, b, i, acts[i].replace("_", " ").capitalize(), act == i, _pose.bind(stance, i)))
		"rope":
			y += UI.heading(self, q.position, "Held by", w)
			for i in 4:
				button("pt%d" % i, Rect2(x + (i % 2) * (w * 0.5 + 3), y + (i / 2) * 38, w * 0.5 - 3, 33), PARTS[i].capitalize(), func(): part = i, {"on": part == i, "size": 15})
			toggle("chain", Rect2(x, y + 84, w, 30), "Chain rather than rope", chain, func(v): chain = v)
			var got = world.ropes()
			if got != null:
				_cords = got
			var all: Array = _cords
			y += 128.0
			y += UI.heading(self, Vector2(x, y), "Tied: %d" % all.size(), w)
			var k := 0
			for n in all:
				if n["who"] != chosen or k > 1:
					continue
				slider("len%d" % n["id"], Rect2(x, y + k * 40, w - 124, 32), n["len"], 0.4, 12.0, func(v): world.rope_length(n["id"], v), "%.1f m" % n["len"])
				button("un%d" % n["id"], Rect2(x + w - 32, y + 2 + k * 40, 32, 28), "", func(): world.untie(n["id"]), {"icon": "cross", "tone": "red", "tip": "Untie"})
				k += 1
			if k == 0:
				UI.text(self, Vector2(x + 2, y + 14), "Nothing holds whoever is chosen.", 15, UI.DIM)
		"people":
			y += _cultures(q.position, w)
			button("sex", Rect2(x, y, 112, 34), "Man" if male else "Woman", func(): male = not male, {"icon": "person", "size": 15})
			slider("ag", Rect2(x + 124, y + 1, w - 208, 32), years, 1.0, 90.0, func(v): years = v, "%d" % int(years), 1.0)
			y += 46.0
			y += UI.heading(self, Vector2(x, y), "Trade", w)
			var v := BloomWorld.trades()
			rows("tr", Rect2(x, y, w, q.end.y - y), v.size(), 30.0, func(i, b): choice("t%d" % i, b, i, String(v[i]).capitalize(), trade == i, func(): trade = i))
		"beasts":
			var v := BloomWorld.creatures()
			y += UI.heading(self, q.position, "What to let loose", w)
			rows("be", Rect2(x, y, w, q.end.y - y - 48), v.size(), 30.0, func(i, b): choice("e%d" % i, b, i, String(v[i]).capitalize(), beast == i, func(): beast = i))
			button("raid", Rect2(x, q.end.y - 38, w, 38), "Send for the night shift", func(): world.raid(), {"icon": "bell", "tone": "red", "size": 16})
		"house":
			y += _cultures(q.position, w)
			slider("tier", Rect2(x, y, w - 160, 32), tier, 0.0, 4.0, func(v): tier = int(v), TIERS[tier], 1.0)
			button("dice", Rect2(x + w - 34, y, 34, 32), "", func(): seed_value = randi() % 100000, {"icon": "swap", "tip": "Another of the same"})
			y += 42.0
			field("find", Rect2(x, y, w, 32), find, func(t): find = t, "look for")
			var v := designs.filter(func(d): return find == "" or find.to_lower() in String(d["name"]).to_lower())
			y += 40.0
			rows("ds", Rect2(x, y, w, q.end.y - y - 48), v.size(), 29.0, func(i, b): choice("d%d" % i, b, i, String(v[i]["name"]).capitalize(), designs.find(v[i]) == design, func(): design = designs.find(v[i]); tier = clampi(tier, v[i]["least"], v[i]["most"])))
			button("crew", Rect2(x, q.end.y - 38, w, 38), "Have a crew build the nearest plot", _crew, {"icon": "hammer", "size": 14, "tone": "amber", "tip": "The town's own builders, one block at a time"})
		"blocks":
			slider("high", Rect2(x, y, w - 96, 32), high, 1.0, 24.0, func(v): high = v, "%d high" % int(high), 1.0)
			field("find", Rect2(x, y + 42, w, 32), find, func(t): find = t, "look for")
			var ix := []
			for i in blocks.size():
				if find == "" or find.to_lower() in blocks[i]:
					ix.append(i)
			y += 82.0
			rows("bl", Rect2(x, y, w, q.end.y - y), ix.size(), 36.0, func(i, b):
				choice("b%d" % i, b, i, String(blocks[ix[i]]).capitalize(), block == ix[i], func(): block = ix[i], 48.0)
				var t: Texture2D = world.icon(BloomWorld.block_id(blocks[ix[i]]), 0)
				if t:
					draw_texture_rect(t, Rect2(b.position + Vector2(9, 2), Vector2(32, 32)), false))
		"items":
			field("find", Rect2(x, y, w, 32), find, func(t): find = t; item = 0, "look for")
			var v := _found()
			var cols := 6
			var px := (w - 15.0) / cols - UI.GAP
			y += 42.0
			rows("it", Rect2(x, y, w, q.end.y - y - 48), ceili(v.size() / float(cols)), px + UI.GAP, func(i, b):
				for j in cols:
					var n: int = i * cols + j
					if n >= v.size():
						break
					var c := Rect2(b.position + Vector2(2 + j * (px + UI.GAP), 2), Vector2(px, px))
					var id := "i%d" % n
					UI.slot(self, c, n == item, warm(id) > 0.3)
					UI.stack(self, c, v[n], world)
					hot(id, c, func(): item = n, String(v[n]["name"]).capitalize()))
			if v.size() > 0:
				button("mine", Rect2(x, q.end.y - 38, w, 38), "Put one in my bag", func(): world.gain(v[mini(item, v.size() - 1)]["name"], 1), {"icon": "pack", "size": 16})
		"arms":
			for n: Array in [["class", "Sort"], ["maker", "Maker"], ["grade", "How good"], ["load", "Loaded"]]:
				UI.text(self, Vector2(x + 2, y + 21), n[1], 15, UI.TEXT, "bold")
				var b := Rect2(x + 104, y, w - 138, 30)
				button("less " + n[0], Rect2(x + 70, y, 30, 30), "", _turn_arm.bind(n[0], -1), {"icon": "back"})
				UI.inset(self, b)
				UI.text(self, Vector2(b.get_center().x, y + 21), arms[n[0]][arm[n[0]]], 15, UI.GLOW, "label", 1, b.size.x - 12.0)
				button("more " + n[0], Rect2(x + w - 30, y, 30, 30), "", _turn_arm.bind(n[0], 1), {"icon": "arrow"})
				y += 34.0
			button("another", Rect2(x, y + 3, w, 34), "Another one", _another, {"icon": "swap", "size": 15, "off": rack.is_empty()})
			y += 46.0
			# one from each, side by side: a press takes it onto the bench
			y += UI.heading(self, Vector2(x, y), "Every maker's" if arm["maker"] == 0 else ("All they make" if arm["class"] == 0 else "Poor to storied"), w)
			var cols := 6
			var px := (w - 4.0) / cols - UI.GAP
			for i in mini(rack.size(), 18):
				var c := Rect2(x + 2 + (i % cols) * (px + UI.GAP), y + (i / cols) * (px + UI.GAP), px, px)
				var id := "rack/%d" % i
				UI.slot(self, c, piece.get("look", 0) == rack[i]["look"], warm(id) > 0.3)
				UI.stack(self, c, rack[i], world)
				hot(id, c, _onto_bench.bind(i))
				if over == id:
					_card = [rack[i], ""]
			if rack.is_empty():
				UI.text(self, Vector2(x + 2, y + 14), "Nobody makes such a thing.", 15, UI.DIM)
			var half := w * 0.5 - 3.0
			button("gain", Rect2(x, q.end.y - 80, half, 38), "Into my bag", _pocket, {"icon": "pack", "size": 14, "off": piece.is_empty()})
			button("rack", Rect2(x + half + 6.0, q.end.y - 80, half, 38), "Lay all out", _lay_out, {"icon": "grid", "size": 14, "off": rack.is_empty(), "tip": "In rows on the ground, where the eye rests"})
			button("give", Rect2(x, q.end.y - 38, w, 38), "Into %s hands" % ("their" if chosen == 0 else String(who["given"]) + "'s"), _give_arm, {"icon": "hand", "size": 15, "tone": "amber", "off": piece.is_empty() or chosen == 0, "tip": "Whoever is chosen: press somebody first"})
			_leaf(Vector2(r.end.x + 10.0, 14.0))
		"sky":
			var k := 0
			for n in [["hour", "clock", "Hour", 0.0, 23.9, "%.1f"], ["cloud", "cloud", "Cloud", 0.0, 1.0, "%.2f"], ["rain", "rain", "Rain", 0.0, 1.0, "%.2f"], ["wind", "wind", "Wind", 0.0, 26.0, "%.0f m/s"], ["temp", "heat", "Warmth", -20.0, 38.0, "%.0f C"], ["fog", "fog", "Fog", 0.0, 1.0, "%.2f"], ["snow", "snow", "Snow", 0.0, 1.0, "%.2f"]]:
				var b := Rect2(x, y + k * 46, w, 46)
				UI.row(self, b, k)
				UI.icon(self, b.position + Vector2(17, 23), n[1], 19)
				UI.text(self, b.position + Vector2(33, 28), n[2], 15, UI.TEXT, "text", 0, 66)
				slider("w" + n[0], Rect2(x + 98, b.position.y + 8, w - 194, 30), sky[n[0]], n[3], n[4], _sky.bind(n[0]), n[5] % sky[n[0]])
				k += 1
			button("free", Rect2(x, q.end.y - 38, w, 38), "Let the weather go its own way", func(): world.free_weather(); pinned = false, {"off": not pinned, "size": 15, "icon": "wind"})


## The card of the one on the bench, beside the window; a little smaller where there is no room for it as it is.
func _leaf(at: Vector2) -> void:
	if piece.is_empty():
		return
	var room := size.x - (456.0 if chosen > 0 else 10.0) - at.x
	var h := UI.arm_card(null, at, piece, world, _in_hand(), opinion)
	var k := clampf(minf(room / (UI.LEAF + 6.0), (size.y - 60.0) / maxf(h, 1.0)), 0.62, 1.0)
	hot("leaf", Rect2(at, Vector2(UI.LEAF, h) * k), Callable())
	draw_set_transform(at, 0.0, Vector2(k, k))
	UI.arm_card(self, Vector2.ZERO, piece, world, _in_hand(), opinion)
	draw_set_transform(Vector2.ZERO)


func _turn_arm(k: String, by: int) -> void:
	arm[k] = posmod(arm[k] + by, arms[k].size())
	_roll_arm()


## A new one, and a new rack of others beside it.
func _roll_arm() -> void:
	piece = world.arm_roll(arm, randi())
	rack = world.arm_row(arm, randi())
	_think()


## Another of the same, with everything left as it is; the ones to choose from stay.
func _another() -> void:
	piece = world.arm_roll(arm, randi())
	_think()


func _onto_bench(i: int) -> void:
	if i < rack.size():
		piece = rack[i]
		game.sound("tick", 0.5)
		_think()


func _pocket() -> void:
	world.arm_gain(piece["look"])
	game.sound("pop", 0.6)


func _give_arm() -> void:
	var e: String = world.arm_hand(chosen, piece["look"])
	if e != "":
		game.hud.toast(e, "hand")
	else:
		game.sound("metal", 0.5)
	who = world.person(chosen)


## All of the rack on the ground, in rows, so that one can walk along them.
func _lay_out() -> void:
	var b := Basis(Vector3.UP, turn)
	for i in rack.size():
		var at := focus + b * Vector3((i % 6 - 2.5) * 1.3, 0, (i / 6 - 1) * 1.2)
		world.arm_lay(rack[i]["look"], world.settle(at + Vector3(0, 0.4, 0)))
	game.sound("metal", 0.7)


## What whoever is chosen would make of it.
func _think() -> void:
	opinion = ""
	if chosen > 0 and tool == "arms" and not piece.is_empty():
		var v := []
		for m: Array in world.arm_mind(chosen, piece["look"]).get("mind", []):
			v.append(m[0])
		opinion = " ".join(v)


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
	var q := pane("who", r, who["name"], "person", func(): chosen = 0, "Let them be", "lamp_green" if who["alive"] else "lamp_red")
	var x := q.position.x
	var y := q.position.y
	var w := q.size.x
	var c := Rect2(x, y, w, 72)
	UI.card(self, c)
	UI.lit(self, c.position + Vector2(12, 26), who["name"], 20, UI.GLOW, "label", 0, w - 24)
	para(c.position + Vector2(12, 28), "%s. %s." % [String(who["role"]).capitalize(), sentence(who["status"])], w - 24, 14, UI.TEXT, 2)
	y += 82
	# an age is a number somebody types
	UI.text(self, Vector2(x + 2, y + 22), "Age", 15, UI.TEXT, "bold")
	field("age", Rect2(x + 40, y, 76, 33), age_text, func(t): age_text = t)
	button("apply", Rect2(x + 122, y, 84, 33), "Apply", func():
		if age_text.is_valid_float():
			world.set_age(chosen, float(age_text))
			who = world.person(chosen), {"off": not age_text.is_valid_float(), "size": 15})
	button("look", Rect2(x + 212, y, w - 212, 33), "Look in", func(): var i := chosen; game.open("person", {"id": i}), {"icon": "search", "size": 15})
	y += 40
	var posed: bool = world.is_posed(chosen)
	button("wake", Rect2(x, y, w, 34), "Give them back their mind" if posed else "They are themselves", func(): world.waken(chosen), {"icon": "mind", "off": not posed, "tone": "amber", "size": 16})
	y += 41
	# side by side: what may happen to this one
	var fate: Dictionary = who["fate"]
	for i in SWITCHES.size():
		var n: Array = SWITCHES[i]
		button("sw%d" % i, Rect2(x + i * (w + 5.0) / 3.0, y, (w - 10.0) / 3.0, 34), n[1], _ordain.bind(chosen, n[0]), {"on": fate[n[0]], "icon": n[2], "size": 13, "tip": n[3]})
	y += 41
	for i in 4:
		button("do%d" % i, Rect2(x + i * (w + 5.0) / 4.0, y, (w - 15.0) / 4.0, 32), ["Heal", "Kill", "Follow", "Enrich"][i], _act_on.bind(i), {"tone": "red" if i == 1 else "metal", "size": 15})
	y += 42
	y += UI.heading(self, Vector2(x, y), "Needs", w)
	var half := w * 0.5
	var needs: Array = who["needs"]
	for i in needs.size():
		var p := Vector2(x + (i % 2) * (half + 4), y + (i / 2) * 28 - 5)
		var v: float = needs[i]["v"]
		UI.icon(self, p + Vector2(10, 13), Hud.NEEDS[i][1], 18, UI.mood(v))
		slider("n%d" % i, Rect2(p + Vector2(26, 0), Vector2(half - 40, 26)), v, 0.0, 1.0, _need.bind(needs[i]["name"]))
		hot("nt%d" % i, Rect2(p, Vector2(22, 26)), Callable(), "%s: %d%%" % [String(needs[i]["name"]).capitalize(), roundi(v * 100.0)])
	y += ceili(needs.size() / 2.0) * 28
	# the other half of company: how much of it they have had
	UI.icon(self, Vector2(x + 10, y + 8), "people", 18, UI.mood(1.0 - who["crowded"]))
	slider("crowd", Rect2(x + 26, y - 5, half - 40, 26), who["crowded"], 0.0, 1.0, _need.bind("crowded"))
	UI.text(self, Vector2(x + half + 6, y + 13), "tired of people" if who["crowded"] > 0.6 else ("pining for them" if needs[5]["v"] < 0.3 else "easy in company"), 15, UI.TEXT)
	hot("ct", Rect2(x, y - 5, 22, 26), Callable(), "How much of other people they have had: it wears off alone. %s" % _sociable(who["warm"]))
	y += 28
	y += UI.heading(self, Vector2(x, y), "Feelings", w)
	var moods: Array = who["moods"]
	for i in moods.size():
		var p := Vector2(x + (i % 2) * (half + 4), y + (i / 2) * 26 - 5)
		UI.text(self, p + Vector2(1, 18), String(moods[i]["name"]).capitalize(), 14, UI.TEXT)
		slider("m%d" % i, Rect2(p + Vector2(66, 0), Vector2(half - 80, 26)), moods[i]["v"], 0.0, 1.0, _need.bind(moods[i]["name"]))
	y += ceili(moods.size() / 2.0) * 26 + 4
	if who["adult"]:
		y += UI.heading(self, Vector2(x, y), "Wearing", w)
		var cols := 7
		var px := (w - 4.0) / cols - UI.GAP
		var n := 0
		for g in who["wear"]:
			if not g.has("item"):
				continue
			var b := Rect2(x + 2 + (n % cols) * (px + UI.GAP), y + (n / cols) * (px + UI.GAP), px, px)
			var k := "g%d" % n
			n += 1
			var base: bool = g["slot"] in ["InnerTop", "InnerBottom"]
			UI.slot(self, b, not g["off"], warm(k) > 0.3)
			UI.stack(self, b, g["item"], world, g["off"])
			hot(k, b, _wear.bind(g["slot"], not g["off"]) if not base else Callable(), "%s%s" % [String(g["item"]["name"]).capitalize(), ", stays on" if base else ""])
		y += ceili(n / float(cols)) * (px + UI.GAP) + 8
		if y < q.end.y - 104:
			skins("skin", Rect2(x + 1, y + 1, w, 0), chosen, func(): who = world.person(chosen))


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
