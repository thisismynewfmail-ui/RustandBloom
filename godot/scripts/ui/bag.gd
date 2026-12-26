extends Screen
## Pockets, clothes, whatever has been opened, and whatever can be made.

const WORN := [["Hat", 0, 0], ["Face", 0, 1], ["Neck", 0, 2], ["Jacket", 0, 3], ["OuterTop", 0, 4], ["InnerTop", 0, 5], ["Back", 0, 6], ["Hands", 1, 0], ["Waist", 1, 1], ["OuterBottom", 1, 2], ["InnerBottom", 1, 3], ["FeetInner", 1, 4], ["FeetOuter", 1, 5]]

var box = null  # an open container
var bench := -1
var bench_name := ""
var grooming := false
var doll: Mirror
var turn := 0.0
var cells := [null, null, null, null]
var recipes := []
var pick := 0
var making := -1.0
var made := {}
var only := false  # hide what cannot be made
var _t := 0.0
var _look := {}
var place := {}  # the bench, and the business round it


func begin(o: Dictionary) -> void:
	box = o.get("box")
	bench = o.get("bench", -1)
	bench_name = o.get("name", "")
	grooming = o.get("mirror", false)
	doll = Mirror.new(Vector2i(290, 470))
	add_child(doll)
	refresh()


func refresh() -> void:
	recipes = world.recipes(maxi(bench, 0))
	recipes.sort_custom(func(a, b): return a["can"] and not b["can"])
	_look = world.person(1)
	place = world.bench_info() if bench > 0 else {}
	stale()


func _process(dt: float) -> void:
	super(dt)
	var h: Transform3D = game.player.hold.get("head", Transform3D.IDENTITY)
	var at: Vector3 = game.player.move.get("pos", Vector3.ZERO)
	doll.face(Vector3(h.origin.x, at.y, h.origin.z), game.player.yaw, 3.6, 0.86, 0.35 + turn, 30.0, dt)
	_t -= dt
	if _t <= 0.0:
		_t = 0.5
		_look = world.person(1)
	if making >= 0.0:
		making += dt
		if int(making * 3.0) != int((making - dt) * 3.0):
			game.sound("hammer" if bench > 0 else "tick", 0.4)
		if making >= minf(made["secs"] * 0.4, 5.0):
			making = -1.0
			if world.make(made["index"]):
				game.sound("pop", 0.7)
				game.hud.toast("Made %s." % made["name"], "hammer")
			refresh()


func paint() -> void:
	dim(0.35)
	var wide := 1220.0
	var r := Rect2((size - Vector2(wide, 640)) * 0.5 + Vector2(0, 6), Vector2(wide, 640))
	var q := sheet(r, _title(), "bag")
	_clothes(Rect2(q.position, Vector2(430, q.size.y)))
	var x := q.position.x + 450
	UI.text(self, Vector2(x, q.position.y + 12), "Belt", 15, UI.PALE, "bold")
	grid("me", Vector2(x, q.position.y + 20), 0, 9, 9, 39.0, _other())
	UI.text(self, Vector2(x, q.position.y + 86), "Bag", 15, UI.PALE, "bold")
	grid("me", Vector2(x, q.position.y + 94), 9, 27, 6, 60.0, _other())
	var me: Dictionary = game.hud.me
	UI.icon(self, Vector2(x + 14, q.end.y - 34), "coin", 28, UI.SUN)
	UI.text(self, Vector2(x + 34, q.end.y - 27), "%.1f coins" % me.get("coins", 0.0), 19, UI.SUN, "round")
	UI.text(self, Vector2(x, q.end.y - 2), "Shift-click sends across. Right-click takes half. Click outside to throw.", 13, Color(UI.PALE, 0.8))
	var right := Rect2(q.position.x + 860, q.position.y, q.size.x - 860, q.size.y)
	if box != null:
		_box(right)
	elif grooming:
		_groom(right)
	else:
		_craft(right)


func _title() -> String:
	if box != null:
		return world.box_name(box)
	if bench > 0:
		return bench_name.capitalize()
	return "In the mirror" if grooming else "What you carry"


func _other() -> Variant:
	return box


# ------------------------------------------------------------- what one has on

func _clothes(r: Rect2) -> void:
	UI.well(self, Rect2(r.position + Vector2(66, 0), Vector2(292, r.size.y - 56)), 14, UI.DEEP)
	draw_texture_rect(doll.get_texture(), Rect2(r.position + Vector2(67, 2), Vector2(290, r.size.y - 60)), false)
	hot("spin", Rect2(r.position + Vector2(67, 2), Vector2(290, r.size.y - 60)), Callable(), "Drag to turn")
	if _down == "spin":
		turn += (mouse.x - _down_at.x) * 0.01
		_down_at = mouse
	var by := {}
	for w in _look.get("wear", []):
		by[w["slot"]] = w
	for s in WORN:
		var p := r.position + Vector2(0 if s[1] == 0 else 366, s[2] * 66)
		var b := Rect2(p, Vector2(58, 58))
		var id := "worn/" + String(s[0])
		var w: Dictionary = by.get(s[0], {})
		UI.slot(self, b, false, warm(id) > 0.3)
		if w.has("item"):
			UI.stack(self, b, w["item"], world, w["off"])
			if over == id:
				_card = [w["item"], "click to take off" if not (s[0] in ["InnerTop", "InnerBottom"]) else "stays on"]
		else:
			UI.icon(self, b.get_center(), "shirt", 26, Color(1, 1, 1, 0.12))
		hot(id, b, _wear.bind(String(s[0])), _slot_name(s[0]))
	# health and warmth under the figure
	var hurts: PackedStringArray = _look.get("hurts", PackedStringArray())
	var line := ", ".join(hurts) if hurts.size() > 0 else "Nothing wrong that a night's sleep would not mend."
	para(r.position + Vector2(2, r.size.y - 50), line, 420, 15, UI.PAPER if hurts.is_empty() else UI.SUN, 3)


func _slot_name(s: String) -> String:
	return {"InnerTop": "Undershirt", "OuterTop": "Top", "InnerBottom": "Underwear", "OuterBottom": "Trousers or skirt", "FeetInner": "Socks", "FeetOuter": "Shoes"}.get(s, s)


func _wear(slot: String) -> void:
	if not held.is_empty():
		if str(held["box"]) == "me" and held["item"]["kind"] == "clothing":
			if world.wear(1, slot, held["i"]):
				game.sound("leaves", 0.5)
		held = {}
	elif world.wear(1, slot, -1):
		game.sound("leaves", 0.5)
	refresh()


# ------------------------------------------------------------- making

func _craft(r: Rect2) -> void:
	var top := r.position.y
	if bench <= 0:
		UI.text(self, r.position + Vector2(0, 12), "By hand", 15, UI.PALE, "bold")
		var got := []
		for i in 4:
			var b := Rect2(r.position + Vector2((i % 2) * 65, 20 + (i / 2) * 65), Vector2(60, 60))
			var id := "lap/%d" % i
			UI.slot(self, b, false, warm(id) > 0.3)
			UI.stack(self, b, cells[i], world)
			got.append(cells[i])
			hot(id, b, _lay.bind(i, 1), "", _lay.bind(i, -1))
		UI.icon(self, r.position + Vector2(160, 82), "arrow", 34)
		var k: int = world.lap(got)
		var out := Rect2(r.position + Vector2(190, 48), Vector2(70, 70))
		UI.slot(self, out, k >= 0, warm("lap/out") > 0.3)
		if k >= 0:
			for c in recipes:
				if c["index"] == k:
					UI.stack(self, out, {"id": c["id"], "n": c["n"], "max": 99, "q": 1}, world)
					hot("lap/out", out, _make.bind(c), "Make %s" % c["name"])
		top += 168
	elif not place.is_empty():
		top += _premises(r)
	var h := r.end.y - top - 118
	toggle("only", Rect2(r.position.x, top - 6, r.size.x, 26), "Only what I can make", only, func(v): only = v)
	var v := recipes.filter(func(c): return c["can"] or not only)
	pick = clampi(pick, 0, maxi(v.size() - 1, 0))
	rows("recipes", Rect2(r.position.x, top + 26, r.size.x, h - 26), v.size(), 46.0, func(i: int, b: Rect2):
		var c: Dictionary = v[i]
		var id := "r%d" % i
		draw_style_box(UI.box(UI.DEEP.lerp(UI.ENAMEL, 0.5 if i == pick else snappedf(warm(id), 0.25) * 0.4), UI.BRASS if i == pick else UI.INK, 2, 9), b.grow_individual(0, 0, -4, -4))
		var t: Texture2D = world.icon(c["id"], 0)
		if t:
			draw_texture_rect(t, Rect2(b.position + Vector2(5, 3), Vector2(36, 36)), false, Color(1, 1, 1, 1.0 if c["can"] else 0.45))
		UI.text(self, b.position + Vector2(48, 27), "%s%s" % [String(c["name"]).capitalize(), " x%d" % c["n"] if c["n"] > 1 else ""], 16, UI.PAPER if c["can"] else Color(UI.PALE, 0.6))
		hot(id, b, func(): pick = i))
	if v.is_empty():
		para(Vector2(r.position.x, top + 30), "Nothing here can be made from what you carry." if only else "This bench wants a trade you have not learned.", r.size.x, 15, UI.PALE)
		return
	var c: Dictionary = v[pick]
	var y := r.end.y - 88
	var x := r.position.x
	for n in c["need"]:
		var t: Texture2D = world.icon(n["id"], 0)
		if t:
			draw_texture_rect(t, Rect2(x, y, 30, 30), false)
		UI.text(self, Vector2(x + 32, y + 22), "%d/%d" % [n["have"], n["n"]], 14, UI.LEAF.lightened(0.3) if n["have"] >= n["n"] else UI.BLOOD.lightened(0.3), "bold")
		if Rect2(x, y, 70, 30).has_point(mouse):
			_tip = n.get("name", "")
		x += 76
	if making >= 0.0:
		UI.tube(self, Rect2(r.position.x, r.end.y - 42, r.size.x, 26), making / minf(made["secs"] * 0.4, 5.0), UI.BRASS)
	else:
		button("make", Rect2(r.position.x, r.end.y - 48, r.size.x, 40), "Make it", _make.bind(c), {"icon": "hammer", "off": not c["can"]})


## Whose bench it is, how good it is, and how trade goes. Returns the height it took.
func _premises(r: Rect2) -> float:
	var y := r.position.y
	UI.text(self, Vector2(r.position.x, y + 12), "A %s bench" % place["grade"], 15, UI.PALE, "bold")
	if place["top"]:
		UI.text(self, Vector2(r.end.x, y + 12), "nothing left to improve", 13, UI.PALE, "text", 2)
	else:
		var can := true
		var x := r.position.x + 118.0
		for n in place["need"]:
			can = can and n["have"] >= n["n"]
			var t: Texture2D = world.icon(n["id"], 0)
			if t:
				draw_texture_rect(t, Rect2(x, y - 4, 24, 24), false)
			UI.text(self, Vector2(x + 24, y + 13), "%d/%d" % [n["have"], n["n"]], 12, UI.LEAF.lightened(0.3) if n["have"] >= n["n"] else UI.BLOOD.lightened(0.3), "bold")
			if Rect2(x, y - 4, 56, 24).has_point(mouse):
				_tip = n["name"]
			x += 58
		button("better", Rect2(r.end.x - 34, y - 6, 34, 28), "", func():
			var e: String = world.improve_bench()
			game.hud.toast(e if e != "" else "That will make better work.", "hammer")
			refresh(), {"icon": "grow", "off": not can, "tip": "Improve the bench"})
	y += 24
	if not place.has("room"):
		return 40.0
	var b := Rect2(r.position.x, y, r.size.x, 96)
	UI.well(self, b, 10, UI.DEEP)
	UI.text(self, b.position + Vector2(10, 20), place["name"], 16, UI.SUN, "round", 0, r.size.x - 20)
	UI.text(self, b.position + Vector2(10, 40), "%.0f coins in the till, %d on the shelves" % [place["till"], place["stock"]], 13, UI.PAPER)
	var who := ", ".join(place["hands"])
	UI.text(self, b.position + Vector2(10, 58), who if who != "" else ("Wants a %s: ask somebody" % place["want"] if place["want"] != "" else "Nobody works here"), 12, UI.PALE, "text", 0, r.size.x - 20)
	var id: int = place["room"]
	button("shelf", Rect2(b.position.x + 8, b.end.y - 30, 82, 24), "Shelves", func(): box = place["box"]; stale(), {"size": 13})
	button("in", Rect2(b.position.x + 96, b.end.y - 30, 92, 24), "Put in 20", func(): world.till(id, 20.0); refresh(), {"size": 13, "tip": "Flour has to be bought before bread can be sold"})
	button("out", Rect2(b.position.x + 194, b.end.y - 30, 92, 24), "Take all", func(): world.till(id, -1e9); game.sound("coin", 0.7); refresh(), {"size": 13})
	return 40.0 + 100.0


func _lay(i: int, n: int) -> void:
	if held.is_empty():
		if n < 0 and cells[i]:
			cells[i]["n"] -= 1
			if cells[i]["n"] <= 0:
				cells[i] = null
		else:
			cells[i] = null
		return
	if cells[i] and cells[i]["id"] == held["item"]["id"]:
		cells[i]["n"] += 1
	else:
		cells[i] = held["item"].duplicate()
		cells[i]["n"] = 1
	game.sound("tick", 0.4)


func _make(c: Dictionary) -> void:
	if making < 0.0 and c["can"]:
		made = c
		making = 0.0


# ------------------------------------------------------------- somebody else's shelves

func _box(r: Rect2) -> void:
	var v := things(box)
	UI.text(self, r.position + Vector2(0, 12), world.box_name(box), 16, UI.PALE, "bold")
	var px := 60.0
	grid(box, r.position + Vector2(0, 20), 0, mini(v.size(), 35), 5, px, "me")
	if bench > 0:
		button("back", Rect2(r.position.x, r.end.y - 94, r.size.x, 38), "Back to the bench", func(): box = null; refresh(), {"icon": "arrow"})
	button("all", Rect2(r.position.x, r.end.y - 48, r.size.x, 40), "Take everything", _take_all, {"icon": "hand"})


func _take_all() -> void:
	for i in things(box).size():
		world.send_item(box, i, "me")
	game.sound("pop", 0.6)
	refresh()


# ------------------------------------------------------------- hair and paint

func _groom(r: Rect2) -> void:
	var g: Dictionary = world.grooming()
	var y := r.position.y + 10
	for k in [["style", "Hair"], ["length", "Length"], ["fringe", "Fringe"], ["part", "Parting"], ["tie", "Tied"], ["makeup", "Paint"]]:
		if not g.has(k[0]):
			continue
		UI.text(self, Vector2(r.position.x, y + 6), k[1], 15, UI.PALE, "bold")
		slider("g" + k[0], Rect2(r.position.x, y + 12, r.size.x - 20, 30), g[k[0]], 0.0, 1.0, func(v): world.groom(k[0], v))
		y += 58
	button("roll", Rect2(r.position.x, y + 8, r.size.x, 40), "Something else entirely", func(): world.groom("any", randf()), {"icon": "swap"})
	y += 62
	UI.text(self, Vector2(r.position.x, y + 8), "Skins", 15, UI.PALE, "bold")
	skins("skin", Rect2(r.position.x, y + 16, r.size.x, 0), 1, refresh)


func finish() -> void:
	held = {}
