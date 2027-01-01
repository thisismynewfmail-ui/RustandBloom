extends Screen
## The overseer's view (F6): everything from above, with the roofs off. Along the top the hour,
## the season and the weather, and what can be done to the world at once; down the left the tools
## for doing it by hand; at the right whoever has been chosen. The world goes on meanwhile, as
## fast as one likes, or stands still.

## Each tool: its name, its picture, what it is for, what its page is called (if it has one), and
## what one does with it.
const TOOLS := [
	["look", "lens", "Look at somebody", "", "Press somebody to see how they are."],
	["hand", "palm", "Move people", "", "Drag people about. Shift leaves them hanging in the air."],
	["pose", "figure", "Set a figure", "Stance", "Choose somebody, then a stance."],
	["rope", "knot", "Ropes and chains", "Ropes", "Choose somebody, then a place to tie them to."],
	["people", "newcomer", "Somebody new", "Newcomer", "Press the ground where they should stand."],
	["beasts", "paw", "Animals and machines", "Beasts", "Press the ground. They wake when time does."],
	["house", "homestead", "Raise a building", "Building", "Press the ground. R turns it."],
	["blocks", "bricks", "Lay blocks", "Blocks", "Drag out a floor plan."],
	["items", "box", "Furniture and things", "Things", "Press where it should stand. R turns it."],
	["arms", "pistol", "Weapons", "Weapons", "Press the ground to lay it there, or somebody to choose them."],
	["droids", "droid", "Androids", "Androids", "Press the ground to set one down, or somebody to choose them."],
	["cuckoos", "cuckoo", "Cuckoos and nests", "Cuckoos", "Press the ground to set one of them down, or somebody to choose them."],
	["erase", "bin", "Take away", "", "Press what should go."],
]
const FOLK := ["Hearth", "Crown", "Metro", "Kuro", "Grau", "Yuki", "Deep", "Salt", "Ossu"]
const PARTS := ["wrists", "waist", "chest", "ankles"]
const TIERS := ["hovel", "plain", "decent", "handsome", "grand"]
## Switches that decide what may happen to people: what the world calls them, what the page
## calls them, a picture, and what they do. (`garden::SWITCHES`)
const SWITCHES := [
	["god", "God Mode", "crown", "They can be hurt and will act it, but mend a point a second, never drop below one, and never faint"],
	["paused", "Paused", "hourglass", "Their meters are paused: hunger, sleep, company and the rest stand still. They do not know it, and nothing else about them changes"],
	["sated", "No hunger", "food", "No hunger and no thirst: food and water stay full. Everything else runs as it always does"],
]
## How fast the world can go: the sign on the key, and how many times life.
const SPEEDS := [
	["pause", 0.0, "Held still"], ["play", 1.0, "Let it live"], ["fast", 3.0, "Three times as fast"], ["faster", 10.0, "Ten times as fast"],
	["fastest", 30.0, "Thirty times as fast, or as fast as this machine can"],
]
## How the seasons go by: what it is called, a picture, and how many times as fast as the
## calendar has them (twelve days to each). Nothing for not at all.
const TURNS := [["Seasons run", "hourglass", 1.0], ["Seasons held", "pin", 0.0], ["One a day", "clear", 12.0], ["One an hour", "sort", 288.0]]
const SEASONS := [["Calendar", "doc"], ["Spring", "spring"], ["Summer", "summer"], ["Autumn", "autumn"], ["Winter", "winter"]]
## Weather one can ask for: cloud, rain, wind, warmth, fog, snow lying, thunder. (Nothing for as
## it comes, and the last for setting each by hand.)
const WEATHERS := [
	["Natural", "fair", {}], ["Clear", "clear", {"cloud": 0.05, "wind": 2.0, "temp": 18.0}], ["Overcast", "cloudy", {"cloud": 0.95, "wind": 4.0, "temp": 12.0}],
	["Rain", "rain", {"cloud": 1.0, "rain": 0.45, "wind": 5.0, "temp": 11.0, "wet": 1.0}], ["Thunderstorm", "storm", {"cloud": 1.2, "rain": 0.9, "wind": 9.0, "temp": 13.0, "wet": 1.0, "thunder": 0.8}],
	["Snow", "snowing", {"cloud": 1.0, "rain": 0.5, "wind": 3.0, "temp": -4.0, "snow": 0.8}], ["Fog", "foggy", {"cloud": 0.6, "wind": 0.5, "temp": 8.0, "fog": 0.8}], ["Gale", "windy", {"cloud": 0.5, "wind": 18.0, "temp": 10.0}],
	["By hand...", "cog", {}],
]
## What can be made to happen to the town below: what it is called, its picture, and which.
const EVENTS := [
	["The night shift comes", "omen", "raid"], ["Ring the bell", "alarm", "bell"], ["Builders to the nearest plot", "bricks", "crew"], ["Lightning strikes", "storm", "bolt"], ["Everybody is merry", "fun", "merry"],
	["Everybody is afraid", "uneasy", "fear"], ["Everybody goes hungry", "food", "hunger"], ["Everybody has what they need", "comfort", "plenty"],
]
## Tools with which whoever is chosen stays on the page.
const WITH_THEM := ["look", "hand", "pose", "rope", "people", "droids", "cuckoos"]
const BAR := 118.0  # how far down the toolbar reaches
const LEFT := 86.0  # and how far in the tools

var tool := "look"
var focus := Vector3.ZERO
var lift := 0.0  # how far above the ground one looks: a storey, or two
var dist := 26.0
var turn := 0.6
var tilt := 0.95
var held_id := 0
var chosen := 0
var who := {}
var run := 1  # which of the speeds
var god := false
var open_roofs := true
var follow := false  # stay with whoever is chosen, or with oneself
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
var beasts := []
var find := ""
var give := ""
var stance := 0
var act := 0
var acts := PackedStringArray()
var age_text := ""
var weather := 0
var sky := {"cloud": 0.3, "rain": 0.0, "wind": 4.0, "temp": 14.0, "fog": 0.0, "snow": 0.0}

var leaf := 0  # how somebody is, what they wear, what they are made of, what goes on in there
var mind := {}  # how it stands with whoever is chosen and the language model (`true_llm_of`)
var _stock := false  # are their things and one's own on the page, just now?
var bench := ArmsBench.new()  # the tool for weapons
var droids := DroidBench.new()  # and the one for those who were made
var brood := CuckooBench.new()  # and the one for those who came from somewhere else

var _ghost := MeshInstance3D.new()
var _from = null
var _spin := false
var _slide := false
var _t := 0.0
var _lid_t := 0.0
var _aim := {}
var _side := 0.0  # how far right the page of a tool reaches
var _offers := 0.0  # and the list of what could be given, while there is one
var _give_at := Rect2()  # where one types what that is to be
var _cords := []  # all the ropes there are, as they were when anybody last had time to say


func begin(o: Dictionary) -> void:
	keeps = "left"
	var p: Player = game.player
	focus = world.player_spot()
	turn = p.yaw
	p.hovering = true
	god = world.is_god()
	decrees = world.decrees()
	designs = BloomWorld.designs(culture)
	blocks = BloomWorld.blocks()
	items = world.all_items()
	acts = NpcRig.acts()
	for n in BloomWorld.creatures():
		beasts.append(UI.titled(n))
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
	bench.begin(self)
	droids.begin(self)
	brood.begin(self)
	if o.get("id", 0) > 0:
		_choose(o["id"])
	_run(run)
	game.hud.toast("Overseer view: drag with the right mouse to turn, the middle to pan, the wheel to zoom, %s%s%s%s to move. %s or the LIVE key to return." % [Prefs.hint("forward"), Prefs.hint("left"), Prefs.hint("back"), Prefs.hint("right"), Prefs.hint("admin")])


func finish() -> void:
	if held_id > 0:
		world.let_go(held_id)
	_ghost.queue_free()
	world.lid(false, focus)
	world.live(true, 1.0)
	world.garden(false)
	game.player.hovering = false


## Where the lines of the log go, beside whatever stands at the left.
func log_at() -> Vector2:
	return Vector2(maxf(maxf(LEFT, _side), _offers) + 10.0, BAR + 12.0)


func key(e: InputEventKey) -> bool:
	if get_viewport().gui_get_focus_owner() is LineEdit:
		if e.keycode == KEY_ENTER or e.keycode == KEY_ESCAPE:
			get_viewport().gui_get_focus_owner().release_focus()
			return true
		return false
	if e.keycode == KEY_ESCAPE and _dropped != "":
		_dropped = ""
		return true
	if e.is_action("shape"):
		quarter = (quarter + 1) % 4
		if chosen > 0 and tool in ["hand", "pose"]:
			world.turn_person(chosen, PI * 0.25)
		return true
	if e.is_action("creative"):
		game.creative(not game.hud.me.get("creative", false))
		return true
	return false


# ------------------------------------------------------------- the eye above

func _process(dt: float) -> void:
	super(dt)
	var typing_ := get_viewport().gui_get_focus_owner() is LineEdit
	if not typing_:
		var i := Input.get_vector("left", "right", "forward", "back")
		if i.length() > 0.1:
			follow = false
			focus += Basis(Vector3.UP, turn) * Vector3(i.x, 0, i.y) * dt * maxf(dist, 8.0) * 1.1
		if Input.is_action_pressed("jump"):
			lift = minf(lift + dt * maxf(dist * 0.4, 6.0), 90.0)
		if Input.is_action_pressed("crouch"):
			lift = maxf(lift - dt * maxf(dist * 0.4, 6.0), -40.0)
	if follow:
		var to: Vector3 = world.feet_of(chosen) if chosen > 0 else world.player_spot()
		if to != Vector3.ZERO:
			focus = focus.lerp(to, 1.0 - exp(-dt * 6.0))
			lift = maxf(focus.y - world.land_at(focus), 0.0)
	else:
		# the eye keeps to the lie of the land
		focus.y = lerpf(focus.y, world.land_at(focus) + lift, 1.0 - exp(-dt * 5.0))
	var cam: Camera3D = game.player.cam
	var b := Basis.from_euler(Vector3(-tilt, turn, 0))
	var at := Transform3D(b, focus + b.z * dist)
	cam.global_transform = cam.global_transform.interpolate_with(at, 1.0 - exp(-dt * 12.0))
	cam.fov = lerpf(cam.fov, 55.0, 1.0 - exp(-dt * 8.0))
	cam.cull_mask = 1 | 2 | 4
	world.face(-cam.global_basis.z)
	_lid_t -= dt
	if _lid_t <= 0.0:
		_lid_t = 0.15
		world.lid(open_roofs, focus)
	_t -= dt
	if _t <= 0.0:
		_t = 0.3
		if chosen > 0:
			var w: Dictionary = world.person(chosen)
			if not w.is_empty():
				who = w
				var m: Dictionary = world.true_llm_of(chosen)
				if not m.is_empty():
					mind = m
			bench.think()
			droids.look()
	if held_id > 0:
		world.carry(held_id, _point() + Vector3(0, 0.75 + 0.06 * sin(age * 4.0), 0))
	_show_ghost()


func _ray() -> Array:
	var cam: Camera3D = game.player.cam
	return [cam.project_ray_origin(mouse), cam.project_ray_normal(mouse)]


## Where the pointer touches the ground, looking past people, and past whatever has been cut
## away.
func _point() -> Vector3:
	var r := _ray()
	var from: Vector3 = _under_lid(r[0], r[1])
	return from + r[1] * maxf(world.clear_to(from, r[1], 260.0) - 0.01, 0.1)


## With the roofs off a line of sight only begins below them.
func _under_lid(from: Vector3, dir: Vector3) -> Vector3:
	return from + dir * world.lid_to(from, dir) if open_roofs else from


func _show_ghost() -> void:
	_ghost.visible = false
	if _on_ui():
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
		"people", "items", "beasts", "arms", "droids", "cuckoos":
			_ghost.visible = true
			_ghost.scale = {"people": Vector3(0.5, 1.7, 0.5), "arms": Vector3(0.9, 0.12, 0.9), "droids": Vector3(0.6, 1.65, 0.6)}.get(tool, Vector3(0.4, 0.4, 0.4))
			_ghost.global_position = p + Vector3(0, _ghost.scale.y * 0.5, 0)


func _cell(p: Vector3) -> Vector3i:
	return Vector3i(p.floor())


func _on_ui() -> bool:
	for h in _hot:
		if h[0].has_point(mouse):
			return true
	return game.hud.under(mouse) != ""


# ------------------------------------------------------------- the hand

func _gui_input(e: InputEvent) -> void:
	if e is InputEventMouseMotion:
		mouse = e.position
		if _spin:
			turn = wrapf(turn - e.relative.x * 0.006, -PI, PI)
			tilt = clampf(tilt + e.relative.y * 0.005, 0.12, 1.5)
		elif _slide:
			follow = false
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
		if e.button_index == MOUSE_BUTTON_LEFT and not held.is_empty() and not _on_ui():
			if e.pressed:
				miss(e.button_index)
			accept_event()
			return
		if not _on_ui() and not (_aside and not e.pressed):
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
	_aim = world.pick(_under_lid(r[0], r[1]), r[1], 260.0)
	var kind: String = _aim.get("kind", "none")
	match tool:
		"look", "hand", "pose", "rope":
			if kind == "person":
				_choose(_aim["id"])
				if tool == "hand":
					held_id = chosen
				game.sound("pop", 0.5)
			elif tool == "rope" and chosen > 0 and kind == "block":
				var knot: Vector3 = _aim["at"]
				var d := knot.distance_to(world.feet_of(chosen) + Vector3(0, 1.0, 0))
				if world.tie(chosen, PARTS[part], knot, maxf(d, 0.6), chain) == 0:
					game.hud.toast("No. Not a child.", "warn")
				else:
					game.sound("knife", 0.6)
			elif tool == "look":
				chosen = 0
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
			else:
				bench.lay(_point())
		"droids":
			if kind == "person":
				_choose(_aim["id"])
			else:
				droids.set_down(world.settle(_point()))
		"cuckoos":
			if kind == "person":
				_choose(_aim["id"])
			else:
				brood.set_down(world.settle(_point()))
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
	mind = world.true_llm_of(id)
	age_text = "%d" % int(who.get("age", 0.0))
	bench.think()
	droids.look()


func _found() -> Array:
	if find == "":
		return items
	return items.filter(func(i): return find.to_lower() in String(i["name"]))


# ------------------------------------------------------------- the page

func paint() -> void:
	modulate.a = clampf(age / 0.15, 0.0, 1.0)
	_toolbar()
	_tools()
	_side = 0.0
	_panel(Rect2(LEFT + 8.0, BAR + 10.0, 388, 0))
	_stock = false
	if chosen > 0 and tool in WITH_THEM and not who.is_empty():
		_inspect(Rect2(size.x - 442, BAR + 10.0, 434, size.y - BAR - 20.0))
	_plate()
	_offering()
	# (a place on the belt is one like any other for as long as the things are on the page)
	moves = _stock
	if not held.is_empty() and not _still_there():
		held = {}


## What one is doing, at the foot of the page.
func _plate() -> void:
	var tip := ""
	for t in TOOLS:
		if t[0] == tool:
			tip = t[4]
	if tool == "sky":
		tip = "Move what should change."
	var tw := maxf(UI.width("OVERSEER VIEW", 21, "head") + 98.0, UI.width(tip, 14) + 60.0)
	var a := 520.0
	var b := size.x - (460.0 if chosen > 0 and tool in WITH_THEM else 14.0)
	var x := clampf(size.x * 0.5 - tw * 0.5 - 16.0, a, maxf(b - tw - 32.0, a))
	var r := UI.snap(Rect2(x, size.y - 72.0, tw + 32.0, 60.0))
	UI.shadow(self, r, 14, 0.4)
	draw_rect(r.grow(1.0), Color("00120e"))
	UI.ramp(self, r, Color("00513f"), Color("00291f"))
	UI.frame(self, r, Color("12a37d"), 1.5)
	UI.icon(self, r.position + Vector2(29, 23), "eye", 30.0)
	UI.lit(self, r.position + Vector2(54, 31), "OVERSEER VIEW", 21, UI.GLOW, "head")
	var k := Rect2(r.position + Vector2(66 + UI.width("OVERSEER VIEW", 21, "head"), 13), Vector2(maxf(UI.width(Prefs.hint("admin"), 13, "label") + 14.0, 32.0), 21))
	UI.ramp(self, k, Color("62f4ca"), Color("16a37c"))
	UI.text(self, Vector2(k.get_center().x, k.end.y - 6.0), Prefs.hint("admin"), 13, Color("063a2d"), "label", 1)
	hot("back", k, close, "Back into your own eyes")
	UI.text(self, r.position + Vector2(56, 50), tip, 14, UI.TEXT, "text", 0, r.size.x - 66.0)


# ------------------------------------------------------------- along the top

## A dark place let into the bar, with its picture and its name. Returns where the rest begins.
func _group(x: float, y: float, w: float, sign_name: String, word: String) -> float:
	var r := UI.snap(Rect2(x, y, w, 40.0))
	draw_rect(r, Color("000302"))
	UI.hair(self, Rect2(r.position.x, r.end.y, r.size.x, 1.0), Color("6a6c77"))
	UI.emblem(self, r.position + Vector2(17, 20), sign_name, 19.0)
	UI.text(self, r.position + Vector2(33, 25), word, 13, Color("4fcfa8"), "label")
	return x + 41.0 + UI.width(word, 13, "label")


## A key of the bar, with its picture.
func _word_key(id: String, r: Rect2, sign_name: String, s: String, fn: Callable, on := false, tip := "") -> void:
	r = UI.snap(r)
	var hover := warm(id) > 0.4
	draw_rect(r.grow(3.0), Color("000302"))
	if on:
		UI.halo(self, r, Color(UI.GLOW, 0.20), 6)
		UI.ramp(self, r, Color("16c795"), Color("0a7d5e"))
		UI.frame(self, r, Color("9ff5dc"), 1.5)
	else:
		UI.ramp(self, r, Color("006850") if hover else Color("004736"), Color("004b39") if hover else Color("003227"))
		UI.frame(self, r, Color("8fd8f2") if hover else Color("0c8462"), 1.0)
	var w := UI.width(s, 13, "label") + 24.0
	var x := r.get_center().x - w * 0.5
	UI.badge(self, Vector2(x + 8.0, r.get_center().y), sign_name, 18.0)
	UI.text(self, Vector2(x + 24.0, r.get_center().y + 5.0), s, 13, Color("052e24") if on else Color("5fe8c0"), "label")
	hot(id, r, fn, tip)


func _toolbar() -> void:
	var wide := 1556.0
	var x0 := (size.x - wide) * 0.5
	var bar := Rect2(x0, 0, wide, BAR)
	hot("bar", bar, Callable())
	UI.shadow(self, bar.grow_individual(-8, 0, -8, -8), 14, 0.45)
	UI.plate(self, "lintel", bar)
	var me: Dictionary = game.hud.me
	# ---- the hour, and how fast it goes
	var y := 12.0
	var x := x0 + 22.0
	var at := _group(x, y, 534, "hourglass", "TIME")
	for i in SPEEDS.size():
		var r := Rect2(at + i * 41.0, y + 4, 37, 32)
		UI.pane_key(self, r, SPEEDS[i][0], 2 if run == i else (1 if warm("run%d" % i) > 0.4 else 0), 19.0, Color("eafff8") if run == i else (UI.AMBER if i > 2 else UI.GLOW))
		hot("run%d" % i, r, _run.bind(i), SPEEDS[i][2])
	at += SPEEDS.size() * 41.0 + 10.0
	var hour: float = me.get("hour", 12.0)
	slider("hour", Rect2(at, y + 4, 150, 32), hour, 0.0, 23.95, func(v): world.set_hour(v); game.hud.me["hour"] = v)
	UI.lit(self, Vector2(x + 524, y + 26), me.get("time", ""), 15, UI.GLOW, "head", 2)
	x += 544.0
	# ---- the season, how fast they go by, and the weather
	var here: Dictionary = game.hud.mini.here
	var held: float = Prefs.v["season"]
	var which := wrapi(roundi(held if held >= 0.0 else float(here.get("season", 0.0))), 0, 4)
	at = _group(x, y, 364, SEASONS[which + 1][1], "SEASON")
	drop("season", Rect2(at, y + 5, 118, 30), SEASONS, which + 1 if held >= 0.0 else 0, _season, "", "Holding a season holds it for everyone. The calendar says which it ought to be")
	drop("turns", Rect2(at + 125, y + 5, x + 358 - at - 125, 30), TURNS, _turning(), _turn, "", "How the seasons go by. Nobody grows older for it")
	x += 374.0
	at = _group(x, y, 246, String(here.get("sky", "fair")), "WEATHER")
	drop("weather", Rect2(at, y + 5, x + 240 - at, 30), WEATHERS, weather, _weather)
	x += 256.0
	var each := (x0 + wide - 22.0 - x - 36.0 - 20.0) / 3.0
	_word_key("bright", Rect2(x + 3, y + 5, each + 30, 30), "bulb", "BRIGHT NIGHT", func(): Prefs.put("bright_night", not Prefs.v["bright_night"]), Prefs.v["bright_night"], "The sun still sets; it is only easier to see")
	x += each + 40.0
	_word_key("fly", Rect2(x + 3, y + 5, each - 12, 30), "wings", "FLY", func(): game.player.fly = not game.player.fly, game.player.fly, "Back in your own eyes you go where you look, through the air")
	x += each - 2.0
	_word_key("god", Rect2(x + 3, y + 5, x0 + wide - 25.0 - x - 3.0, 30), "crown", "GOD", func(): god = not god; world.god(god), god, "Your own God Mode: nothing hurts, nothing is wanted, everything breaks")
	# ---- what can be done at once
	y = 60.0
	x = x0 + 22.0
	_word_key("heal", Rect2(x + 3, y + 5, 78, 30), "medkit", "HEAL", _heal, false, "Whoever is chosen, or yourself")
	x += 90.0
	_word_key("coins", Rect2(x + 3, y + 5, 88, 30), "coin", "+¤500", _enrich, false, "For whoever is chosen, or yourself")
	x += 100.0
	at = _group(x, y, 256, "gift", "GIVE")
	_giving(Rect2(at, y + 5, x + 250 - at, 30))
	x += 266.0
	at = _group(x, y, 236, "paw", "SPAWN")
	drop("spawn", Rect2(at, y + 5, x + 230 - at, 30), beasts, -1, _spawn, "Spawn...", "Set down in the middle of what you see")
	x += 246.0
	at = _group(x, y, 236, "spark", "EVENT")
	drop("event", Rect2(at, y + 5, x + 230 - at, 30), EVENTS, -1, _happen, "Event...", "For the town you are looking at")
	x += 246.0
	_word_key("teleport", Rect2(x + 3, y + 5, 152, 30), "portal", "TELEPORT HERE", _teleport, false, "Stand in the middle of what you see. The world is saved when you get there")
	x += 164.0
	var room := x0 + wide - 22.0 - x
	at = _group(x, y, room, "company", "EVERYBODY")
	var third := (x + room - 6.0 - at) / 3.0
	for i in SWITCHES.size():
		var s: Array = SWITCHES[i]
		var r := Rect2(at + i * third, y + 4, third - 4.0, 32)
		UI.pane_key(self, r, s[2], 2 if decrees.get(s[0], false) else (1 if warm("all" + s[0]) > 0.4 else 0), 22.0)
		hot("all" + s[0], r, _ordain.bind(0, s[0]), "%s, for everybody alive and to come: %s" % [s[1], s[3].substr(0, 1).to_lower() + s[3].substr(1)])


func _run(i: int) -> void:
	run = i
	world.garden(i == 0)
	world.live(true, maxf(SPEEDS[i][1], 1.0))


func _season(i: int) -> void:
	if i == 0:
		_turn(0)
	else:
		Prefs.put("season", i - 1)


## Which of the ways the seasons can go it is now.
func _turning() -> int:
	if Prefs.v["season"] >= 0.0:
		return 1
	var times: float = game.hud.mini.here.get("turn", 1.0)
	for i in TURNS.size():
		if is_equal_approx(TURNS[i][2], times):
			return i
	return 0


func _turn(i: int) -> void:
	if i == 1:
		# as it is at this moment, and not the middle of it
		Prefs.put("season", float(world.around().get("season", 0.0)))
		return
	world.race(TURNS[i][2])
	game.hud.mini.here["turn"] = TURNS[i][2]
	Prefs.put("season", -1)


func _weather(i: int) -> void:
	weather = i
	if i == 0:
		world.free_weather()
		if tool == "sky":
			tool = "look"
	elif i == WEATHERS.size() - 1:
		tool = "sky"
		world.pin_weather(sky)
	else:
		for k in sky:
			sky[k] = WEATHERS[i][2].get(k, 0.0)
		world.pin_weather(WEATHERS[i][2])


func _heal() -> void:
	world.tweak(chosen if chosen > 0 else 1, "heal", 1.0)
	game.hud.toast("%s well again." % ("%s is" % who["given"] if chosen > 0 else "You are"), "word", "medkit")


func _enrich() -> void:
	var id := chosen if chosen > 0 else 1
	var has: float = who["coins"] if chosen > 0 else game.hud.me["coins"]
	world.tweak(id, "coins", has + 500.0)
	game.sound("coin", 0.7)
	if chosen > 0:
		who = world.person(chosen)


## A thing by its name, straight into one's bag.
func _giving(r: Rect2) -> void:
	draw_rect(r, UI.BLACK)
	UI.frame(self, r, Color("3f4a4c"), 1.0)
	field("give", r, give, func(t): give = t, "give an item...", false, func(): _hand_over(give), {"bare": true, "size": 14})
	_give_at = r


## What it could be is offered while one types: a list that lies on top of whatever else is open.
func _offering() -> void:
	var r := _give_at
	_offers = 0.0
	if give.length() < 2 or not (_fields["give"] as LineEdit).has_focus():
		return
	var w := give.to_lower()
	var v := (items.filter(func(i): return String(i["name"]).to_lower().contains(w)) + bench.called(w)).slice(0, 9)
	var y := r.end.y + 4.0
	if v.is_empty():
		return
	# (weapons have longer names than loaves, and one wants to know what sort of thing it is)
	var wide := 330.0 if v.any(func(s): return s.has("tone")) else r.size.x
	_offers = r.position.x + wide
	UI.shadow(self, Rect2(r.position.x, y, wide, v.size() * 32.0), 10)
	draw_rect(Rect2(r.position.x, y, wide, v.size() * 32.0).grow(1.5), Color("8fd8f2"))
	for i in v.size():
		var b := Rect2(r.position.x, y + i * 32.0, wide, 32.0)
		var k := "give%d" % i
		draw_rect(b, Color("00705a") if warm(k) > 0.3 else (Color("002c23") if i % 2 == 0 else Color("00261e")))
		var t := UI.pic(v[i], world, 26.0)
		if t:
			draw_texture_rect(t, Rect2(b.position + Vector2(4, 3), Vector2(26, 26)), false)
		var sort := ArmsCard.sort(ArmsCard.about(v[i], world))
		UI.text(self, Vector2(b.end.x - 8, b.position.y + 21), sort, 13, UI.DIM, "text", 2)
		UI.text(self, b.position + Vector2(36, 21), UI.titled(v[i]["name"]), 14, v[i].get("tone", UI.TEXT), "label", 0, b.size.x - 50.0 - UI.width(sort, 13))
		hot(k, b, _hand_over.bind(v[i]["name"]) if not v[i] in bench.called(w) else bench.pocket.bind(v[i]))


func _hand_over(s: String) -> void:
	s = s.strip_edges().to_lower()
	if s == "":
		return
	var n := 1
	var last := s.get_slice(" ", s.get_slice_count(" ") - 1)
	if last.is_valid_int() and s.contains(" "):
		# "bread 5"
		n = clampi(int(last), 1, 99)
		s = s.left(-last.length()).strip_edges()
	if world.gain(s, n):
		game.hud.toast("%s: it is in your bag." % (UI.titled(s) if n == 1 else "%d %s" % [n, s]), "gift")
		game.sound("pop", 0.5)
		give = ""
	else:
		game.hud.toast("There is no such thing as \"%s\"." % s, "warn")


func _spawn(i: int) -> void:
	beast = i
	tool = "beasts"
	world.loose_beast(i, world.settle(focus))
	game.sound("pop", 0.7)


func _happen(i: int) -> void:
	var town: String = world.name_at(focus)
	match EVENTS[i][2]:
		"raid":
			if world.raid_at(focus) == 0:
				game.hud.toast("They have nowhere to come from here.", "warn")
			else:
				game.hud.toast("They are on their way. Nobody has been told.", "omen")
		"bell":
			if not world.toll_at(focus):
				game.hud.toast("There is no bell out here.", "warn")
		"crew":
			_crew()
		"bolt":
			game.fx.strike(focus - game.player.cam.global_position)
		_:
			var k: Array = {"merry": [["joy", 1.0], ["fear", 0.0], ["sadness", 0.0]], "fear": [["fear", 1.0], ["joy", 0.0]], "hunger": [["food", 0.08]], "plenty": [["food", 1.0], ["water", 1.0], ["sleep", 1.0], ["relief", 1.0], ["wash", 1.0], ["company", 0.9], ["fun", 1.0], ["comfort", 1.0]]}[EVENTS[i][2]]
			var n := 0
			for q: Array in k:
				n = world.stir(focus, q[0], q[1])
			if n == 0:
				game.hud.toast("Nobody lives out here.", "warn")
			else:
				game.hud.toast("%s, in %s: %d people." % [EVENTS[i][0], town, n], "word", EVENTS[i][1])


## One's own body, set down in the middle of what one sees.
func _teleport() -> void:
	var at: Vector3 = world.settle(focus)
	world.player_at(at)
	close()
	game.hud.toast("You are in %s." % world.name_at(at), "word", "portal")
	game.keep()


func _crew() -> void:
	var at: Vector3 = world.call_crew(focus, 6)
	if at == Vector3.ZERO:
		game.hud.toast("No plot stands empty near here.", "warn")
		return
	focus = at
	follow = false
	game.hud.toast("The builders have been sent for.", "word", "bricks")


# ------------------------------------------------------------- down the left

func _tools() -> void:
	var n := TOOLS.size() + 2
	var room := size.y - BAR - 24.0 - 122.0
	var h := minf((room - 24.0) / n, 58.0)
	var r := Rect2(0, BAR + 12.0 + (room - h * n - 24.0) * 0.5, LEFT, h * n + 24.0)
	hot("jamb", r, Callable())
	UI.shadow(self, r.grow_individual(8, -6, -4, -6), 12, 0.45)
	UI.plate(self, "jamb", r)
	var y := r.position.y + 8.0
	for i in n:
		if i == TOOLS.size():
			y += 8.0
		var b := Rect2(9, y, 66, h - 3.0)
		y += h
		if i < TOOLS.size():
			var t: Array = TOOLS[i]
			var id: String = "tool" + t[0]
			UI.pane_key(self, b, t[1], 2 if tool == t[0] else (1 if warm(id) > 0.4 else 0), minf(h - 14.0, 36.0))
			hot(id, b, func(): tool = t[0]; _from = null; find = "", t[2])
		elif i == TOOLS.size():
			UI.pane_key(self, b, "cutaway", 2 if open_roofs else (1 if warm("roofs") > 0.4 else 0), minf(h - 14.0, 36.0))
			hot("roofs", b, func(): open_roofs = not open_roofs, "Put the roofs back on" if open_roofs else "Take the roofs off. %s and %s go up and down a storey" % [Prefs.hint("jump"), Prefs.hint("crouch")])
		else:
			UI.pane_key(self, b, "focus", 2 if follow else (1 if warm("follow") > 0.4 else 0), minf(h - 14.0, 36.0))
			hot("follow", b, func(): follow = not follow, "Stay with whoever is chosen, or with yourself")


func _cultures(at: Vector2, w: float) -> float:
	var h := UI.heading(self, at, "Whose people", w)
	for i in FOLK.size():
		button("cu%d" % i, Rect2(at + Vector2((i % 3) * (w + 5.0) / 3.0, h + (i / 3) * 33), Vector2((w - 10.0) / 3.0, 29)), FOLK[i], func(): culture = i; designs = BloomWorld.designs(i); design = 0, {"on": culture == i, "size": 14})
	return h + 107.0


func _panel(r: Rect2) -> void:
	if tool in ["look", "hand", "erase"]:
		return
	var h: float = {"pose": 610.0, "rope": 344.0, "people": 600.0, "beasts": 560.0, "house": 640.0, "blocks": 640.0, "items": 640.0, "arms": 560.0, "droids": 640.0, "cuckoos": 640.0, "sky": 396.0}[tool]
	r.size.y = minf(h, size.y - r.position.y - 124.0)
	_side = r.end.x
	var name := "Weather"
	var icon := "cloudy"
	for t in TOOLS:
		if t[0] == tool:
			icon = t[1]
			name = t[3]
	var q := pane("panel", r, name, icon, func(): tool = "look", "Put it away", "lamp_green")
	var x := q.position.x
	var y := q.position.y
	var w := q.size.x
	match tool:
		"pose":
			y += UI.heading(self, q.position, "Stance", w)
			var v := BloomWorld.stances()
			rows("st", Rect2(x, y, w, 192), v.size(), 32.0, func(i, b): choice("s%d" % i, b, i, UI.titled(v[i]), stance == i, _pose.bind(i, act)))
			y += 204.0
			y += UI.heading(self, Vector2(x, y), "Gesture", w)
			rows("ac", Rect2(x, y, w, q.end.y - y), acts.size(), 29.0, func(i, b): choice("a%d" % i, b, i, acts[i].replace("_", " ").capitalize(), act == i, _pose.bind(stance, i)))
		"rope":
			y += UI.heading(self, q.position, "Held by", w)
			for i in 4:
				button("pt%d" % i, Rect2(x + (i % 2) * (w * 0.5 + 3), y + (i / 2) * 38, w * 0.5 - 3, 33), PARTS[i].capitalize(), func(): part = i, {"on": part == i, "size": 15})
			toggle("chain", Rect2(x, y + 84, w, 30), "Chain rather than rope", chain, func(v): chain = v)
			var got = world.ropes()
			if got != null:
				_cords = got.filter(func(r): return r["id"] > 0) # (not the line of the rod)
			var all := _cords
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
			rows("tr", Rect2(x, y, w, q.end.y - y), v.size(), 30.0, func(i, b): choice("t%d" % i, b, i, UI.titled(v[i]), trade == i, func(): trade = i))
		"beasts":
			y += UI.heading(self, q.position, "What to let loose", w)
			rows("be", Rect2(x, y, w, q.end.y - y), beasts.size(), 30.0, func(i, b): choice("e%d" % i, b, i, beasts[i], beast == i, func(): beast = i))
		"house":
			y += _cultures(q.position, w)
			slider("tier", Rect2(x, y, w - 160, 32), tier, 0.0, 4.0, func(v): tier = int(v), TIERS[tier], 1.0)
			button("dice", Rect2(x + w - 34, y, 34, 32), "", func(): seed_value = randi() % 100000, {"icon": "swap", "tip": "Another of the same"})
			y += 42.0
			field("find", Rect2(x, y, w, 32), find, func(t): find = t, "look for")
			var v := designs.filter(func(d): return find == "" or find.to_lower() in String(d["name"]).to_lower())
			y += 40.0
			rows("ds", Rect2(x, y, w, q.end.y - y - 46), v.size(), 29.0, func(i, b): choice("d%d" % i, b, i, UI.titled(v[i]["name"]), designs.find(v[i]) == design, func(): design = designs.find(v[i]); tier = clampi(tier, v[i]["least"], v[i]["most"])))
			button("crew", Rect2(x, q.end.y - 38, w, 38), "Have a crew build the nearest plot", _crew, {"emblem": "bricks", "size": 14, "tone": "amber", "tip": "The town's own builders, one block at a time"})
		"blocks":
			slider("high", Rect2(x, y, w - 96, 32), high, 1.0, 24.0, func(v): high = v, "%d high" % int(high), 1.0)
			field("find", Rect2(x, y + 42, w, 32), find, func(t): find = t, "look for")
			var ix := []
			for i in blocks.size():
				if find == "" or find.to_lower() in blocks[i]:
					ix.append(i)
			y += 82.0
			rows("bl", Rect2(x, y, w, q.end.y - y), ix.size(), 36.0, func(i, b):
				choice("b%d" % i, b, i, UI.titled(blocks[ix[i]]), block == ix[i], func(): block = ix[i], 48.0)
				var t: Texture2D = world.icon(BloomWorld.block_id(blocks[ix[i]]), 0)
				if t:
					draw_texture_rect(t, Rect2(b.position + Vector2(9, 2), Vector2(32, 32)), false))
		"items":
			field("find", Rect2(x, y, w, 32), find, func(t): find = t; item = 0, "look for")
			var v := _found()
			var cols := 6
			var px := (w - 15.0) / cols - UI.GAP
			y += 42.0
			rows("it", Rect2(x, y, w, q.end.y - y - 46), ceili(v.size() / float(cols)), px + UI.GAP, func(i, b):
				for j in cols:
					var n: int = i * cols + j
					if n >= v.size():
						break
					var c := Rect2(b.position + Vector2(2 + j * (px + UI.GAP), 2), Vector2(px, px))
					var id := "i%d" % n
					UI.slot(self, c, n == item, warm(id) > 0.3)
					UI.stack(self, c, v[n], world)
					hot(id, c, func(): item = n, UI.titled(v[n]["name"])))
			if v.size() > 0:
				button("mine", Rect2(x, q.end.y - 38, w, 38), "Put one in my bag", func(): _hand_over(v[mini(item, v.size() - 1)]["name"]), {"emblem": "gift", "size": 16})
		"arms":
			bench.paint(q)
		"droids":
			droids.paint(q)
		"cuckoos":
			brood.paint(q)
		"sky":
			var k := 0
			for n: Array in [["cloud", "cloudy", "Cloud", 0.0, 1.2, "%.2f"], ["rain", "rain", "Rain", 0.0, 1.0, "%.2f"], ["wind", "windy", "Wind", 0.0, 26.0, "%.0f m/s"], ["temp", "warmth", "Warmth", -20.0, 38.0, "%.0f°C"], ["fog", "foggy", "Fog", 0.0, 1.0, "%.2f"], ["snow", "snowing", "Snow", 0.0, 1.0, "%.2f"]]:
				var b := Rect2(x, y + k * 46, w, 44)
				UI.row(self, b, k)
				UI.emblem(self, b.position + Vector2(17, 22), n[1], 20.0)
				UI.text(self, b.position + Vector2(33, 27), n[2], 15, UI.TEXT, "text", 0, 66)
				slider("w" + n[0], Rect2(x + 98, b.position.y + 7, w - 194, 30), sky[n[0]], n[3], n[4], _sky.bind(n[0]), n[5] % sky[n[0]])
				k += 1
			button("free", Rect2(x, q.end.y - 38, w, 38), "Let the weather go its own way", _weather.bind(0), {"size": 15, "emblem": "windy"})


func _sky(v: float, k: String) -> void:
	sky[k] = v
	weather = WEATHERS.size() - 1
	world.pin_weather(sky)


func _pose(s: int, a: int) -> void:
	stance = s
	act = a
	if chosen > 0:
		world.pose(chosen, BloomWorld.stances()[s], acts[a])


# ------------------------------------------------------------- whoever is chosen

func _inspect(r: Rect2) -> void:
	var q := pane("who", r, who["name"], "lens", func(): chosen = 0; follow = false, "Let them be", "lamp_green" if who["alive"] else "lamp_red")
	var x := q.position.x
	var y := q.position.y
	var w := q.size.x
	var c := Rect2(x, y, w, 70)
	UI.card(self, c)
	UI.lit(self, c.position + Vector2(12, 26), who["name"], 20, UI.GLOW, "label", 0, w - 24)
	para(c.position + Vector2(12, 27), "%s. %s." % [sentence(who["role"]), sentence(who["status"])], w - 24, 14, UI.TEXT, 2)
	y += 78
	y += _mind_of_their_own(x, y, w)
	var made: bool = who["droid"]
	# (nobody chooses clothes for a child from up here)
	var pages := [["How it is" if made else "How they are", "anatomy", 0]]
	if who["adult"]:
		pages.append(["Wears" if made else "Wear", "suit", 1])
	if made:
		pages.append(["Parts", "part", 2])
	pages.append(["Mind", "cog", 3])
	var at := 0
	for i in pages.size():
		if pages[i][2] == leaf:
			at = i
	# (four of them have no room for a picture each)
	tabs("whom", Rect2(x, y, w, 32), pages.map(func(p): return p.slice(0, 2 if pages.size() < 4 else 1)), at, func(i): leaf = pages[i][2])
	y += 40
	match int(pages[at][2]):
		1:
			_wardrobe(Rect2(x, y, w, q.end.y - y))
			return
		2:
			droids.chosen(Rect2(x, y, w, q.end.y - y))
			return
		3:
			_what_goes_on_in_there(Rect2(x, y, w, q.end.y - y))
			return
	if who["droid"]:
		# (it was grown the day it was made, and there is no more to be typed about that)
		UI.text(self, Vector2(x + 2, y + 22), "%s, %s" % [sentence(who["what"]), who["model"]], 15, UI.TEXT, "bold", 0, 186.0)
	else:
		# an age is a number somebody types
		UI.text(self, Vector2(x + 2, y + 22), "Age", 15, UI.TEXT, "bold")
		field("age", Rect2(x + 40, y, 66, 32), age_text, func(t): age_text = t)
		button("apply", Rect2(x + 112, y, 76, 32), "Apply", func():
			if age_text.is_valid_float():
				world.set_age(chosen, float(age_text))
				who = world.person(chosen), {"off": not age_text.is_valid_float(), "size": 15})
	button("look", Rect2(x + 194, y, w - 194, 32), "Look into them", func(): var i := chosen; game.open("person", {"id": i, "above": true}), {"emblem": "lens", "size": 15})
	y += 38
	var posed: bool = world.is_posed(chosen)
	var half_ := (w - 6.0) * 0.5
	button("wake", Rect2(x, y, half_, 32), "Give them back their mind" if posed else "They are themselves", func(): world.waken(chosen), {"icon": "mind", "off": not posed, "tone": "amber", "size": 14})
	# (whoever they have no use for they do not fetch, and it says why)
	brood.fetching(Rect2(x + half_ + 6.0, y, half_, 32))
	y += 38
	# side by side: what may happen to this one
	var fate: Dictionary = who["fate"]
	for i in SWITCHES.size():
		var n: Array = SWITCHES[i]
		button("sw%d" % i, Rect2(x + i * (w + 5.0) / 3.0, y, (w - 10.0) / 3.0, 32), n[1], _ordain.bind(chosen, n[0]), {"on": fate[n[0]], "emblem": n[2], "size": 13, "tip": n[3]})
	y += 38
	for i in 4:
		button("do%d" % i, Rect2(x + i * (w + 5.0) / 4.0, y, (w - 15.0) / 4.0, 30), ["Heal", "Kill", "Follow", "+¤500"][i], _act_on.bind(i), {"tone": "red" if i == 1 else "metal", "size": 14})
	y += 38
	y += UI.heading(self, Vector2(x, y), "Needs", w)
	var half := w * 0.5
	var needs: Array = who["needs"]
	for i in needs.size():
		var p := Vector2(x + (i % 2) * (half + 4), y + (i / 2) * 27 - 5)
		var v: float = needs[i]["v"]
		UI.emblem(self, p + Vector2(10, 13), Hud.NEEDS[i][1], 18.0)
		slider("n%d" % i, Rect2(p + Vector2(26, 0), Vector2(half - 40, 26)), v, 0.0, 1.0, _need.bind(needs[i]["name"]))
		hot("nt%d" % i, Rect2(p, Vector2(22, 26)), Callable(), "%s: %d%%" % [UI.titled(needs[i]["name"]), roundi(v * 100.0)])
	y += ceili(needs.size() / 2.0) * 27
	# the other half of company: how much of it they have had
	UI.emblem(self, Vector2(x + 10, y + 8), "alarm" if who["crowded"] > 0.6 else "company", 18.0)
	slider("crowd", Rect2(x + 26, y - 5, half - 40, 26), who["crowded"], 0.0, 1.0, _need.bind("crowded"))
	UI.text(self, Vector2(x + half + 6, y + 13), "tired of people" if who["crowded"] > 0.6 else ("pining for them" if needs[5]["v"] < 0.3 else "easy in company"), 15, UI.TEXT)
	hot("ct", Rect2(x, y - 5, 22, 26), Callable(), "How much of other people they have had: it wears off alone. %s" % _sociable(who["warm"]))
	y += 27
	y += UI.heading(self, Vector2(x, y), "Feelings", w)
	var moods: Array = who["moods"]
	for i in moods.size():
		var p := Vector2(x + (i % 2) * (half + 4), y + (i / 2) * 25 - 5)
		UI.text(self, p + Vector2(1, 18), UI.titled(moods[i]["name"]), 14, UI.TEXT)
		slider("m%d" % i, Rect2(p + Vector2(66, 0), Vector2(half - 80, 26)), moods[i]["v"], 0.0, 1.0, _need.bind(moods[i]["name"]))


## Whether a language model is this one's mind, and no one else's; and the way in behind their eyes. Returns how much room that took.
func _mind_of_their_own(x: float, y: float, w: float) -> float:
	var on: bool = mind.get("on", false)
	var no: String = mind.get("not", "")
	var half := (w - 6.0) * 0.5
	button("llm", Rect2(x, y, half, 36), "True LLM Mode", _think_for_them, {
		"on": on, "emblem": "cog", "size": 16, "off": no != "" and not on,
		"tip": no if no != "" and not on else ("A model is their mind: it decides, plans, remembers and speaks for them. Press to give them back their own wits. Nothing is forgotten" if on else "For this one alone: a language model becomes their mind, and decides, plans, remembers and speaks for them. They get a folder in agent_npcs. It is off for everybody to begin with")})
	button("eyes", Rect2(x + half + 6.0, y, half, 36), "Background / idle", func(): game.look_out_of(chosen), {
		"icon": "eye", "size": 16, "off": not who["alive"],
		"tip": "See the world out of their eyes, wherever they go, for as long as you like. %s shows what goes on in there, %s brings you back" % [Prefs.hint("mind"), Prefs.hint("admin")]})
	var s := MindCard.state(mind, who["status"]) if not mind.is_empty() else ""
	var busy: bool = on and mind.get("asks", "") != ""
	draw_circle(Vector2(x + 7.0, y + 49.0), 4.0, UI.GLOW if on and mind.get("up", false) else (UI.AMBER if on else UI.FAINT))
	if busy:
		draw_circle(Vector2(x + 7.0, y + 49.0), 7.0, Color(UI.CYAN, 0.25 + 0.2 * sin(age * 7.0)))
	UI.text(self, Vector2(x + 18, y + 54), s, 14, UI.CYAN if busy else (UI.TEXT if on else UI.DIM), "text", 0, w - 18.0)
	return 64.0


func _think_for_them() -> void:
	var r: Dictionary = world.true_llm(chosen, not mind.get("on", false))
	game.hud.toast(r["text"], "word" if r["ok"] else "warn", "cog")
	if r["ok"] and not mind.get("on", false):
		leaf = 3
	mind = world.true_llm_of(chosen)


## Who they say they are, what they want, how far they have got with it; and what it has taken so far.
func _what_goes_on_in_there(r: Rect2) -> void:
	var x := r.position.x
	var y := r.position.y
	var w := r.size.x
	if not mind.get("kept", false):
		UI.emblem(self, Vector2(x + 14, y + 16), "cog", 24.0)
		var down := para(Vector2(x + 36, y), "%s has never had a model for a mind. In True LLM Mode it decides what they do, plans over days, thinks twice, remembers in words, hires, buys and sells, writes and speaks for them, out of everything the world knows of them: what they are like, what they need, whom they love and what has been done to them. Whoever has it answers to what happens, whether you are there or not." % who["given"], w - 40.0, 15, UI.TEXT)
		para(Vector2(x + 36, y + down + 14.0), "Switched off again they go on by their own wits, and keep what they remember. The model is the one in Settings, under Model%s." % ("" if mind.get("up", false) or mind.is_empty() else "; nobody has been heard from there yet"), w - 40.0, 15, UI.DIM)
		return
	if mind["story"] != "":
		y += UI.heading(self, Vector2(x, y), "As they would tell it", w)
		y += MindCard.para(self, Vector2(x, y - 4.0), mind["story"], w, 14, UI.TEXT, 6) + 6.0
	y += UI.heading(self, Vector2(x, y), "What they are after", w)
	MindCard.aims(self, Rect2(x, y - 4.0, w, r.end.y - y - 66.0), mind["aims"], mind["words"], age)
	y = r.end.y - 58.0
	UI.hair(self, Rect2(x, y, w, 1.0), UI.FAINT)
	var v := [["memories", mind["memories"]], ["lines of talk", mind["lines"]], ["thoughts", mind["thoughts"]], ["steps done", mind["done"]], ["for nothing", mind["failed"]], ["held back", mind["better"]]]
	for i in v.size():
		var p := Vector2(x + (i % 3) * w / 3.0, y + 17.0 + (i / 3) * 17.0)
		UI.text(self, p, "%d" % v[i][1], 14, UI.GLOW, "label")
		UI.text(self, p + Vector2(UI.width("%d" % v[i][1], 14, "label") + 5.0, 0), v[i][0], 13, UI.DIM, "text", 0, w / 3.0 - 34.0)
	UI.text(self, Vector2(x, y + 53.0), "agent_npcs / %s" % mind["folder"] if mind["folder"] != "" else "Their folder comes with the first saving.", 12, UI.DIM, "mono", 0, w - 74.0)
	if mind["folder"] != "":
		button("folder", Rect2(x + w - 70.0, y + 37.0, 70, 22), "Open", func(): OS.shell_open(ProjectSettings.globalize_path("%s/%s" % [Worlds.MINDS, mind["folder"]])), {"size": 12, "tone": "metal", "tip": "Show their folder"})


## What they have on, to be taken off and put on again; what they carry and what one carries oneself, to be moved from the one to the other; and the skins they could wear instead. It runs on down the
## page a row at a time, under the wheel.
func _wardrobe(r: Rect2) -> void:
	_stock = true
	var x := r.position.x
	var w := r.size.x - 12.0
	var adult: bool = who["adult"]
	var v := []  # [how high, what draws it there]
	if adult:
		_worn_rows(v, x, w)
	if chosen > 1:
		_things_rows(v, "Their", chosen, "me", x, w)
	_things_rows(v, "Your", "me", chosen if chosen > 1 else null, x, w)
	# (the skins are last, and take what they need, but never so much that nothing is left to turn the wheel over)
	var shelf := 0.0
	var skins_top := [0.0]
	if adult:
		var n := maxi(int(w / 46.0), 1)
		if _skins.is_empty():
			_skins = Skins.all()
		shelf = minf(24.0 + ceilf(maxi(_skins.size(), 1) / float(n)) * 78.0 + 38.0, maxf(r.size.y - 90.0, 150.0))
		v.append([shelf, func(y: float):
			var h := UI.heading(self, Vector2(x, y), "Skins", w)
			if ceilf(maxi(_skins.size(), 1) / float(n)) * 78.0 > shelf - h - 40.0:
				skins_top[0] = y
			skins("skin", Rect2(x + 1, y + h + 2, w, shelf - h - 2), chosen, func(): who = world.person(chosen))])
	_pile("stock", r, v, skins_top)


## Every place there is to wear something, as places to drag from and to, like those of a bag.
func _worn_rows(v: Array, x: float, w: float) -> void:
	const COLS := 7
	var px := floorf((w - 2.0) / 9.0) - UI.GAP
	var all: Array = who["wear"]
	v.append([24.0, func(y: float): UI.heading(self, Vector2(x, y), "Wearing", w)])
	var rows_ := ceili(all.size() / float(COLS))
	for row in rows_:
		v.append([px + UI.GAP + (12.0 if row == rows_ - 1 else 0.0), func(y: float):
			for n in range(row * COLS, mini((row + 1) * COLS, all.size())):
				var g: Dictionary = all[n]
				var b := Rect2(x + 1 + (n % COLS) * (px + UI.GAP), y + UI.GAP * 0.5, px, px)
				var k := "worn/%d" % n
				UI.slot(self, b, false, warm(k) > 0.3)
				var tip: String = String(g["slot"]).capitalize()
				if g.has("item"):
					var mine: bool = not held.is_empty() and str(held["box"]) == "worn" and held["i"] == n
					UI.stack(self, b, g["item"], world, g["off"] or mine)
					tip = "%s%s" % [UI.titled(g["item"]["name"]), ": it stays on" if g["item"].get("locked", false) else ""]
				hot(k, b, _grab_worn.bind(n), tip, _toggle_worn.bind(n))
				if over == k and g.has("item") and held.is_empty():
					_card = [g["item"], ""]])


## A press on one of those: pick up what is there, or put down what the cursor carries.
func _grab_worn(n: int) -> void:
	var g: Dictionary = who["wear"][n]
	if not held.is_empty():
		if str(held["box"]) != "worn" and held["item"]["kind"] == "clothing" and world.dress(chosen, held["box"], held["i"]):
			game.sound("leaves", 0.5)
		held = {}
	elif g.has("item") and not g["item"].get("locked", false):
		if Input.is_key_pressed(KEY_SHIFT):
			var bag := things(chosen)
			for j in bag.size():
				if not bag[j] is Dictionary:
					if world.strip(chosen, g["slot"], chosen, j):
						game.sound("pop", 0.5)
					break
		else:
			held = {"box": "worn", "i": n, "n": 1, "item": g["item"], "new": true}
			game.sound("tick", 0.4)
	stale()
	who = world.person(chosen)


## The other button: open it or do it up again, as it was.
func _toggle_worn(n: int) -> void:
	var g: Dictionary = who["wear"][n]
	if held.is_empty() and g.has("item") and not g["item"].get("locked", false):
		world.undress(chosen, g["slot"], not g["off"])
		who = world.person(chosen)


## The belt of one bag and then the rest of it, as the inventory has them. `send` is where Shift-click sends a thing.
func _things_rows(v: Array, whose: String, b: Variant, send: Variant, x: float, w: float) -> void:
	var px := floorf((w - 2.0) / 9.0) - UI.GAP
	var n := things(b).size()
	for part in [["hotbar", 0, mini(n, 9)], ["inventory", 9, n]]:
		if part[2] <= part[1]:
			continue
		v.append([24.0, func(y: float): UI.heading(self, Vector2(x, y), "%s %s" % [whose, part[0]], w)])
		var lines := ceili((part[2] - part[1]) / 9.0)
		for line in lines:
			var first: int = part[1] + line * 9
			v.append([px + UI.GAP + (10.0 if line == lines - 1 else 0.0), func(y: float):
				var at := Vector2(x + 1.0, y + UI.GAP * 0.5)
				var mark: int = int(game.hud.me.get("slot", -1)) if str(b) == "me" and first == 0 else -1
				grid(b, at, first, mini(9, things(b).size() - first), 9, px, send, mark)
				for i in range(mini(9, things(b).size() - first), 9):
					UI.stud(self, Rect2(at + Vector2(i * (px + UI.GAP), 0.0), Vector2(px, px)))
				if first == 0:
					for i in 9:
						UI.text(self, at + Vector2(i * (px + UI.GAP) + 3.0, 10.5), str(i + 1), 10, Color("2aa583"), "label")
				if _card is Array and DroidCard.is_part(_card[0]) and _card[0]["somebody"]:
					_card[1] = "Press twice for the page about it."])


## Rows of different heights under one another, as many as there is room for, turned by the wheel like any list. `low`: where the last of them begins, if it has a wheel of its own there.
func _pile(id: String, r: Rect2, v: Array, low: Array) -> void:
	var most := maxi(v.size() - 1, 0)
	var room := 0.0
	for i in range(v.size() - 1, -1, -1):
		room += v[i][0]
		if room > r.size.y:
			break
		most = i
	var top: int = clampi(_rolls.get(id, 0), 0, most)
	_rolls[id] = top
	var wheel_over := [r, "roll:" + id, Callable(), Callable(), ""]
	_hot.append(wheel_over)
	var y := r.position.y
	for i in range(top, v.size()):
		if y + v[i][0] > r.end.y + 12.5:
			break
		v[i][1].call(y)
		y += v[i][0]
	if low[0] > 0.0:
		wheel_over[0] = Rect2(r.position, Vector2(r.size.x, low[0] - r.position.y))
	if most > 0:
		var t := Rect2(r.end.x - 9, r.position.y, 8, r.size.y)
		UI.inset(self, t)
		var k := maxf(r.size.y * (v.size() - most) / v.size(), 18.0)
		UI.plate(self, "cap", Rect2(t.position.x, t.position.y + (r.size.y - k) * top / most, 8, k))


## Is what the cursor carries still where it was taken from? (People use what they have.)
func _still_there() -> bool:
	if not _stock:
		return false
	var i: int = held["i"]
	if str(held["box"]) == "worn":
		var on: Array = who.get("wear", [])
		return i < on.size() and on[i].has("item") and on[i]["item"]["id"] == held["item"]["id"]
	var v := things(held["box"])
	return i < v.size() and v[i] is Dictionary and v[i]["id"] == held["item"]["id"]


func _shift_thing(from: Variant, i: int, to: Variant, j: int, n: int) -> bool:
	if str(from) == "worn":
		var ok: bool = world.strip(chosen, who["wear"][i]["slot"], to, j)
		who = world.person(chosen)
		return ok
	return world.arrange_item(from, i, to, j, n)


func _pass_thing(b: Variant, i: int, to: Variant) -> void:
	world.arrange_send(b, i, to)


## Pressed twice, as in the bag: one's own thing is eaten, read, put on or taken in the hand; and a garment of theirs they put on.
func twice(id: String) -> bool:
	var b := id.get_slice("/", 0)
	if not _stock or (b != "me" and b != str(chosen)):
		return false
	var i := int(id.get_slice("/", 1))
	# (the first press has picked it up)
	held = {}
	stale()
	var v := things("me" if b == "me" else chosen)
	var s = v[i] if i < v.size() else null
	if not s is Dictionary:
		return true
	if b != "me":
		if who["adult"] and s["kind"] == "clothing" and world.dress(chosen, chosen, i):
			game.sound("leaves", 0.5)
		who = world.person(chosen)
	elif DroidCard.is_part(s) and s["somebody"]:
		game.open("droid", {"id": s["soul"]})
	else:
		var d: Dictionary = world.use_from(i)
		if d.has("wear"):
			if world.wear(1, "", i):
				game.sound("leaves", 0.5)
		elif d.has("hand"):
			game.sound("tick", 0.5)
		else:
			game.outcome(d)
	stale()
	return true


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
