extends "res://scripts/ui/works_page.gd"
## The Store. Everything in it has come through that door, and has its number on it. On the left the shelves, one under the other, and the boards one walks past; on the right whatever has
## been taken down and lies under the lamp: what it was, off whom, which machine had it, and whether there is anybody left to ask.
##
## An arm can be held against whoever stands beside one: then there is a stand under the lamp with them on it, and that arm on them. Nobody is bought by that. A price comes down when somebody asks
## whether that is the last word, or it does not. The same page stands for the shop of a house that makes them; there it buys as well.

const GLASS := Vector2(196, 236)
const RIGHT := 418.0
const CELL := Vector2(121, 128)

var board := "parts"
var pick := ""  # by its key
var against := 0  # who it is held against
var tried := {}
var selling := false
var stand: Stand
var _dolls := {}  # what they look like, by who it is
var _turn_ := 0.0
var _new := 0.0  # how long ago it was taken down


## A turntable under a lamp, with a doll on it that is somebody.
class Stand:
	extends SubViewport

	var rig := NpcRig.new()
	var cam := Camera3D.new()
	var is_ := ""
	var turn := 0.0
	var tall := 1.65
	var _t := 0.0

	func _init(px: Vector2i) -> void:
		size = px
		own_world_3d = true
		transparent_bg = true
		msaa_3d = Viewport.MSAA_4X
		render_target_update_mode = SubViewport.UPDATE_DISABLED
		var env := Environment.new()
		env.background_mode = Environment.BG_CLEAR_COLOR
		env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
		cam.environment = env
		cam.fov = 30.0
		add_child(cam)
		add_child(rig)
		for l: Array in [[Vector3(-1.6, 5.0, -2.6), 1.25, Color(1.0, 0.93, 0.80)], [Vector3(3.4, 0.8, -1.0), 0.28, Color(0.6, 0.78, 1.0)]]:
			var lamp := DirectionalLight3D.new()
			lamp.look_at_from_position(l[0], Vector3.ZERO)
			lamp.light_energy = l[1]
			lamp.light_color = l[2]
			add_child(lamp)

	func show_one(look: String, how_tall: float) -> void:
		if look == is_:
			return
		is_ = look
		rig.visible = look != "" and rig.wear_likeness(look)
		tall = clampf(how_tall, 0.24, 3.4)
		_t = 0.0

	func turn_on(dt: float, awake: bool) -> void:
		if is_ == "":
			return
		_t += dt
		var far := maxf(2.05 * tall + 0.35, 1.0)
		cam.position = Vector3(0, tall * 0.62, -far)
		cam.look_at(Vector3(0, tall * 0.50, 0))
		var to := turn + 0.6 * sin(_t * 0.5)
		rig.puppet(dt, {"act": "", "gaze": Vector3(0, tall * 0.9, -far).rotated(Vector3.UP, -to), "mood": {"fear": 0.35} if awake else {}})
		rig.rotation.y = to


func begin(o: Dictionary) -> void:
	keeps = "bag"
	lot = o.get("lot", Vector2i.ZERO)
	board = String(o.get("board", "parts"))
	_glass_for(GLASS)
	stand = Stand.new(Vector2i(GLASS * 2.0))
	add_child(stand)
	_look()
	if _those().is_empty():
		for b: Dictionary in d.get("boards", []):
			if int(b["n"]) > 0:
				board = b["id"]
				break


func _look() -> void:
	d = world.works_store(lot)
	house = int(d.get("house", 0))
	var v := _those()
	if not v.any(func(q): return q["key"] == pick):
		pick = String(v[0]["key"]) if not v.is_empty() else ""
		tried = {}
	var w: Array = d.get("with", [])
	if not w.any(func(q): return int(q["id"]) == against):
		against = 0
		tried = {}
	var q := _it()
	var id := int(q.get("id", 0))
	_sit(id if q.get("in_sight", false) and board != "cubes" and not _is_made(q) else 0, float(q.get("tall", 1.65)))


func _those() -> Array:
	return d.get("things", []).filter(func(q): return q["board"] == board)


func _it() -> Dictionary:
	for q: Dictionary in d.get("things", []):
		if q["key"] == pick:
			return q
	return {}


func _take(k: String) -> void:
	pick = k
	tried = {}
	_new = 0.0
	said = ""
	game.sound("metal" if board in ["parts", "metal", "plates"] else "tick", 0.35)
	if against > 0:
		_try(against)
	_look()


func _try(id: int) -> void:
	against = id
	tried = world.works_try(lot, pick, id)
	if tried.get("word", "") != "":
		_came(tried["word"], "")
	else:
		_came("", "servo", tried.get("words", ""))


func _process(dt: float) -> void:
	super(dt)
	_new += dt
	_turn_ += dt
	var q := _it()
	var look := ""
	var tall := 1.65
	if tried.get("look", "") != "":
		look = tried["look"]
		for w: Dictionary in d.get("with", []):
			if int(w["id"]) == against:
				tall = float(w.get("tall", 1.65))
	elif int(q.get("id", 0)) > 0 and not _there and not _is_made(q):
		var id := int(q["id"])
		if not _dolls.has(id):
			_dolls[id] = world.works_doll(id)
		look = _dolls[id]
		tall = float(q.get("tall", 1.65))
	stand.render_target_update_mode = SubViewport.UPDATE_ALWAYS if look != "" else SubViewport.UPDATE_DISABLED
	if look != "":
		stand.show_one(look, tall)
		stand.turn_on(dt, q.get("on", false))


func paint() -> void:
	dim(0.35)
	var r := middle(1240, 724)
	var q := sheet(r, UI.fit(UI.cut(d.get("name", "The Store")), 15, "title", 420.0), "knapsack", "lamp")
	if d.is_empty():
		nothing(q, "bag", "There is nothing for sale here.")
		return
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	var x := q.end.x - 180.0
	if d.get("mill", false):
		button("tally", Rect2(x - 194, q.position.y + 3, 194, 36), "The counting-house", func(): _on_to("works_tally"), {"emblem": "atlas", "size": 14})
		button("intake", Rect2(x - 340, q.position.y + 3, 136, 36), "The Intake", func(): _on_to("works_intake"), {"emblem": "letter", "size": 14})
		if d.get("makes", false):
			button("pickup", Rect2(x - 470, q.position.y + 3, 120, 36), "Pickup", func(): _on_to("works_pickup"), {"emblem": "doorway", "size": 14})
	else:
		button("sell", Rect2(x - 194, q.position.y + 3, 194, 36), "What they have" if selling else "What you have", func(): selling = not selling, {"emblem": "coin", "size": 14, "on": selling})
	_short_of(Rect2(q.position.x + 2, q.position.y + 8, x - (482.0 if d.get("makes", false) else 352.0) - q.position.x, 28))
	var b := Rect2(q.position + Vector2(-6, 46), q.size - Vector2(-12, 50))
	Iron.slab(self, b, house)
	b = b.grow(-14.0)
	var left := Rect2(b.position, Vector2(b.size.x - RIGHT - 16.0, b.size.y))
	if selling:
		_yours(left)
	else:
		_boards(Rect2(left.position, Vector2(left.size.x, 34.0)))
		_shelves(Rect2(left.position + Vector2(0, 44), left.size - Vector2(0, 44)))
	_under_the_lamp(Rect2(b.end.x - RIGHT, b.position.y, RIGHT, b.size.y))


func _on_to(page: String, more := {}) -> void:
	var o := {"lot": lot}
	o.merge(more)
	game.shut(self)
	game.open(page, o)


# ------------------------------------------------------------- the shelves

## The boards one walks past: enamel, with a number for how much there is on the shelf under it.
func _boards(r: Rect2) -> void:
	var v: Array = d.get("boards", [])
	var all := 0.0
	var wide := []
	for t: Dictionary in v:
		var w := UI.width(t["name"], 14, "label") + 38.0
		wide.append(w)
		all += w
	var gap := (r.size.x - all) / maxf(v.size() - 1.0, 1.0)
	var k := 1.0
	if gap < 4.0:
		k = (r.size.x - 4.0 * (v.size() - 1)) / all
		gap = 4.0
	var x := r.position.x
	for i in v.size():
		var t: Dictionary = v[i]
		var id: String = t["id"]
		var b := Rect2(x, r.position.y, wide[i] * k, r.size.y - 4.0)
		var dead := int(t["n"]) == 0
		Iron.label(self, b, "%s %d" % [t["name"], int(t["n"])] if not dead else t["name"], house, board == id, dead, 14, 1)
		hot("board" + id, b, func():
			board = id
			pick = ""
			tried = {}
			said = ""
			game.sound("tick", 0.4)
			_look(), "There is nothing under that one today." if dead else "")
		x += b.size.x + gap


## What they would like to have: as much of it as there is room for, and all of it when one points at it.
func _short_of(r: Rect2) -> void:
	var v: PackedStringArray = d.get("wants", PackedStringArray())
	var t := "Everything has its number on it. Everything came through that door."
	var n := v.size()
	while n > 0:
		var more := v.size() - n
		t = "They are short of: %s%s" % ["; ".join(v.slice(0, n)), "; and of %d more things" % more if more > 1 else ("; and of something else" if more == 1 else "")]
		if n == 1 or UI.width(t, 14) <= r.size.x:
			break
		n -= 1
	UI.text(self, r.position + Vector2(0, 19), t, 14, SUB, "text", 0, r.size.x)
	if n < v.size() or UI.width(t, 14) > r.size.x:
		hot("wants", r, Callable(), (sentence("; ".join(v)) + ".") if not v.is_empty() else t)


func _shelves(r: Rect2) -> void:
	var v := _those()
	Iron.well(self, r, house, Color("0b0c0e"))
	var g := r.grow(-8.0)
	if v.is_empty():
		nothing(g, "bag", "There is nothing on that shelf today. It is filled from below.")
		return
	var cols := maxi(int(g.size.x / (CELL.x + 4.0)), 1)
	var gap := (g.size.x - 14.0 - cols * CELL.x) / maxf(cols, 1.0)
	var lines := ceili(v.size() / float(cols))
	rows("things", g, lines, CELL.y + 12.0, func(n: int, b: Rect2):
		_shelf(Rect2(b.position.x, b.position.y, b.size.x, CELL.y + 8.0))
		for i in range(n * cols, mini((n + 1) * cols, v.size())):
			_on_it(Rect2(b.position + Vector2((i % cols) * (CELL.x + gap) + gap * 0.5, 0), CELL), v[i], i))


## A board of the shelf, or a rail with hooks: what is under it stands on it, or hangs.
func _shelf(r: Rect2) -> void:
	var m := _iron()
	UI.ramp(self, Rect2(r.position, Vector2(r.size.x, r.size.y - 6.0)), Color(0.10, 0.10, 0.11), Color(0.045, 0.045, 0.05))
	if board in ["parts", "clothes"]:
		draw_line(r.position + Vector2(0, 7), Vector2(r.end.x, r.position.y + 7), Color(0, 0, 0, 0.6), 5.0)
		draw_line(r.position + Vector2(0, 5), Vector2(r.end.x, r.position.y + 5), m["edge"], 3.0)
	else:
		UI.ramp(self, Rect2(r.position.x, r.end.y - 9.0, r.size.x, 6.0), m["edge"], m["plate"][1])


func _on_it(b: Rect2, q: Dictionary, i: int) -> void:
	var k := "thing%d" % i
	var mine: bool = q["key"] == pick
	var h := warm(k)
	if h > 0.02 or mine:
		draw_texture_rect(Leaf.grain(), b.grow(-1.0), false, Color(1.0, 0.85, 0.6, 0.05 + 0.05 * h + (0.05 if mine else 0.0)))
	var hangs := board in ["parts", "clothes"]
	var f := Rect2(b.position + Vector2(13, 8.0 if hangs else 4.0), Vector2(b.size.x - 26.0, b.size.y - 42.0))
	if hangs:
		draw_arc(Vector2(b.get_center().x, b.position.y + 9.0), 4.0, -PI * 0.5, PI, 10, _iron()["edge"].lightened(0.2), 1.6, true)
	_thing(f, q)
	# ---- the ticket on it: a number, and what they want for it
	var t := UI.snap(Rect2(b.position.x + 3, b.end.y - 33.0, b.size.x - 6.0, 27.0))
	UI.ramp(self, t, Color(Iron.ZINC[0]).darkened(0.12), Color(Iron.ZINC[1]).darkened(0.12))
	if int(q["lot"]) > 0:
		Iron.punched(self, Vector2(t.position.x + 5, t.position.y + 12), Iron.spaced(int(q["lot"])), 12)
	else:
		UI.text(self, Vector2(t.position.x + 5, t.position.y + 12), "no number", 12, Color(0.1, 0.1, 0.12, 0.8))
	# (a long name is written smaller, and not cut off)
	var px := 12
	while px > 9 and UI.width(q["name"], px, "label") > t.size.x - 9.0:
		px -= 1
	UI.text(self, Vector2(t.position.x + 5, t.end.y - 4.0), q["name"], px, Color("14161a"), "label", 0, t.size.x - 9.0)
	var price := _coins(q["asks"])
	var w := UI.width(price, 13, "label") + 10.0
	var p := Rect2(t.end.x - w + 4.0, t.position.y - 9.0, w, 17.0)
	draw_rect(p, Iron.ROUTE if q["asks"] >= q["price"] - 0.01 else Color("d8452e"))
	UI.text(self, Vector2(p.get_center().x, p.end.y - 4.0), price, 13, Color("120e04"), "label", 1)
	if mine:
		UI.brackets(self, b.grow(1.0), UI.AMBER, 9.0, 1.6)
	elif h > 0.02:
		UI.brackets(self, b.grow(1.0), Color(UI.ICE, h), 9.0, 1.4)
	hot(k, b, func(): _take(q["key"]))


## Something that somebody has been made into lies there as that, whoever is in it.
func _is_made(q: Dictionary) -> bool:
	return board == "made" and int(q.get("look", 0)) != 0


## Whatever it is, as large as there is room for it.
func _thing(f: Rect2, q: Dictionary) -> void:
	if _is_made(q):
		var t := ArmsCard._dry(BloomWorld.good_picture(q["look"], roundi(f.size.x * UI.k), roundi(f.size.y * UI.k)))
		if t:
			draw_texture_rect(t, f, false)
	elif q.has("part"):
		DroidCard.picture(self, f, q, world, 1.0 if q["on"] or int(q["id"]) == 0 else 0.6)
	elif q.has("thing"):
		var s := minf(f.size.x, f.size.y)
		UI.stack(self, Rect2(f.get_center() - Vector2(s, s) * 0.5, Vector2(s, s)), q["thing"], world)
	else:
		# (iron, by the kilo: a heap of it)
		UI.emblem(self, f.get_center(), {"metal": "cog", "plates": "bricks", "cubes": "cube"}.get(board, "box"), minf(f.size.x, f.size.y) * 0.62)


## What is in one's own bag, where they buy as well.
func _yours(r: Rect2) -> void:
	var v: Array = d.get("yours", [])
	var g := UI.panel(self, r, "What they would give for what you have")
	if v.is_empty():
		nothing(g, "bag", "There is no part of anybody in your bag.")
		return
	rows("yours", g.grow(-3.0), v.size(), 62.0, func(i: int, b: Rect2):
		var h: Dictionary = v[i]
		var l := _line(b, true, warm("yours%d" % i) > 0.3)
		var e := _cell(l)
		DroidCard.picture(self, e.grow(-2.0), h, world, 1.0)
		UI.text(self, Vector2(e.end.x + 10, l.position.y + 24), h["name"], 16, NAME, "label", 0, l.end.x - e.end.x - 150.0)
		UI.text(self, Vector2(e.end.x + 10, l.position.y + 43), h["note"] if h["note"] != "" else sentence(h["state"]), 13, SUB, "text", 0, l.end.x - e.end.x - 150.0)
		button("yours%d" % i, Rect2(l.end.x - 128.0, l.position.y + 12.0, 120.0, 34.0), "Sell, %s" % _coins(h["pays"]), func():
			var a: Dictionary = world.works_part_sold(lot, int(h["slot"]))
			_came(a.get("word", ""), "coin", "They have it, and you have %s." % _coins(a.get("coins", 0.0))), {"size": 14}))


# ------------------------------------------------------------- under the lamp

func _under_the_lamp(r: Rect2) -> void:
	var q := _it()
	var f := UI.snap(Rect2(r.position + Vector2(3, 3), GLASS))
	Iron.well(self, f, house)
	if q.is_empty() or selling:
		UI.ramp(self, f, Color("0b0f12"), Color("050607"))
		UI.icon(self, f.get_center(), "hook", 54.0, Color(UI.DIM, 0.3))
		para(Vector2(f.end.x + 16.0, r.position.y + 14.0), "Nothing lies under the lamp." if not selling else "They look at it, turn it over once, and say a price.", r.end.x - f.end.x - 18.0, 15, UI.DIM, 4)
		_foot(Rect2(r.position.x, f.end.y + 14.0, r.size.x, 40.0))
		return
	# ---- the lamp comes on over it
	var lit := clampf(_new / 0.35, 0.0, 1.0)
	UI.ramp(self, f, Color("2b2417").lerp(Color("4a3d24"), lit), Color("0a0907"))
	draw_colored_polygon(PackedVector2Array([Vector2(f.get_center().x - 24, f.position.y), Vector2(f.get_center().x + 24, f.position.y), f.end, Vector2(f.position.x, f.end.y)]), Color(1.0, 0.82, 0.48, 0.10 * lit))
	if stand.is_ != "" and stand.render_target_update_mode == SubViewport.UPDATE_ALWAYS:
		draw_texture_rect(stand.get_texture(), f, false)
	elif _there:
		draw_texture_rect(face.get_texture(), f, false)
	else:
		_thing(f.grow(-14.0), q)
	UI.scan(self, f, 0.4)
	hot("spin", f, Callable(), "Drag to turn" if stand.is_ != "" else "")
	if _down == "spin":
		stand.turn += (mouse.x - _down_at.x) * 0.01
		turn += (mouse.x - _down_at.x) * 0.01
		_down_at = mouse
	# ---- what is written about it
	var x := f.end.x + 16.0
	var w := r.end.x - x
	var y := r.position.y + 20.0
	var called := sentence(q["name"])
	var big := 20
	while big > 13 and UI.width(called, big, "head") > w:
		big -= 1
	UI.over(self, Vector2(x, y), called, big, UI.GLOW, "head", 0, w)
	y += 10.0
	x += Iron.wheels(self, Vector2(x, y), float(q["lot"]), 6, 24.0, house) + 10.0
	if q["kg"] > 0.05:
		UI.emboss(self, Vector2(x, y + 20), "%.1f kg" % q["kg"], 14, 0, r.end.x - x, _iron()["edge"].lightened(0.25), "label")
	x = f.end.x + 16.0
	y += 38.0
	if q.has("grade") and int(q["id"]) == 0:
		DroidCard.pips(self, Vector2(x + 26, y + 7), int(q["grade"]), q.get("hue", UI.GLOW))
		UI.text(self, Vector2(x + 62, y + 12), q.get("grade_name", ""), 14, q.get("hue", UI.GLOW), "label")
		y += 22.0
	para(Vector2(x, y), q["words"], w, 14, UI.TEXT, 2)
	# ---- what is asked for it
	var c := Rect2(x, f.end.y - 107.0, w, 107.0)
	var was: float = q["price"]
	var asks: float = q["asks"]
	UI.over(self, Vector2(c.end.x - 2.0, c.position.y + 26), _coins(asks), 26, UI.AMBER, "head", 2)
	if asks < was - 0.01:
		var s := _coins(was)
		var e := c.end.x - UI.width(_coins(asks), 26, "head") - 14.0
		UI.text(self, Vector2(e, c.position.y + 24), s, 15, UI.DIM, "label", 2)
		draw_line(Vector2(e - UI.width(s, 15, "label") - 2.0, c.position.y + 19), Vector2(e + 2.0, c.position.y + 17), Iron.SEALING, 1.8, true)
	button("last", Rect2(c.position.x, c.position.y + 34, w, 29), "Is that the last word?", _less, {"size": 13})
	button("buy", Rect2(c.position.x, c.position.y + 69, w, 38), "Have it", _have, {"emblem": "coin", "tone": "amber", "off": d.get("coins", 0.0) < asks, "tip": "You have not got that." if d.get("coins", 0.0) < asks else ""})
	# ---- its story, on a sheet that hangs from it
	var with: Array = d.get("with", [])
	var trying: bool = q.get("seat", "") in ["left_arm", "right_arm", "left_leg", "right_leg", "torso"] and int(q["id"]) == 0 and board != "cubes"
	var low := r.end.y - (122.0 if trying else 0.0)
	var t := Rect2(r.position.x + 4.0, f.end.y + 14.0, r.size.x - 8.0, low - f.end.y - 24.0)
	Iron.sheet(self, t, house)
	var ink: Color = _iron()["print"]
	UI.text(self, t.position + Vector2(16, 25), "What it was", 15, ink, "title")
	UI.hair(self, Rect2(t.position.x + 16, t.position.y + 33, t.size.x - 32, 1.3), Color(ink, 0.6))
	var yy := t.position.y + 37.0
	for l: String in q.get("story", PackedStringArray()):
		for s in UI.flow(l, 15, t.size.x - 32.0):
			if yy + 19.0 > t.end.y - 30.0:
				break
			UI.text(self, Vector2(t.position.x + 16, yy + 16), s, 15, Color(ink, 0.95))
			yy += 19.5
		yy += 4.0
	if said != "":
		var v := UI.flow(said, 14, t.size.x - 32.0)
		for i in mini(v.size(), 2):
			UI.text(self, Vector2(t.position.x + 16, t.end.y - 28.0 + i * 17.0 - (17.0 if v.size() > 1 else 0.0) + 14.0), v[i], 14, Iron.SEALING if bad else PEN)
	if trying:
		_against(Rect2(r.position.x, low, r.size.x, 122.0), with)


## Whoever stands beside one: it can be held against any of them.
func _against(r: Rect2, v: Array) -> void:
	var g := UI.panel(self, r, "Held against whoever is with you")
	if v.is_empty():
		UI.text(self, g.position + Vector2(12, 24), "Nobody is with you who was made.", 14, UI.DIM)
		return
	for i in mini(v.size(), 4):
		var h: Dictionary = v[i]
		var k := "against%d" % i
		var w := (g.size.x - 16.0) / 4.0
		var b := Rect2(g.position + Vector2(5.0 + i * (w + 2.0), 5.0), Vector2(w, g.size.y - 10.0))
		var on: bool = int(h["id"]) == against and not tried.is_empty()
		draw_rect(b, LINE if on or warm(k) > 0.2 else LINE_LOW)
		var e := Rect2(b.get_center().x - 24.0, b.position.y + 3.0, 48.0, 48.0)
		DroidCard.picture(self, e, h, world, 1.0 if h["on"] else 0.5)
		UI.text(self, Vector2(b.get_center().x, b.end.y - 7.0), UI.fit(h["name"], 13, "label", w - 8.0), 13, NAME, "label", 1)
		if on:
			UI.frame(self, b, UI.AMBER, 1.4)
		hot(k, b, func():
			if on:
				against = 0
				tried = {}
				said = ""
			else:
				_try(int(h["id"])), "Put it back on the shelf" if on else "")


func _less() -> void:
	var a: Dictionary = world.works_haggle(lot, pick)
	if a.get("word", "") != "":
		_came(a["word"], "")
		return
	_came("", "coin" if a["down"] else "tick", "%s, then. Because it is you." % _coins(a["asks"]) if a["down"] else "No. It is what is on it.")


func _have() -> void:
	var a: Dictionary = world.works_buy(lot, pick)
	if _came(a.get("word", ""), "coin", a.get("said", "")):
		tried = {}
		against = 0


func _leaf_by(i: int) -> void:
	var v: Array = d.get("boards", []).filter(func(b): return int(b["n"]) > 0)
	if v.is_empty():
		return
	var at := v.find_custom(func(b): return b["id"] == board)
	board = v[posmod(at + i, v.size())]["id"]
	pick = ""
	tried = {}
	game.sound("tick", 0.4)
	_look()
