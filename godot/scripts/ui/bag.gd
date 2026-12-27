extends Screen
## Pockets, clothes, whatever has been opened, and whatever can be made.

## Where on the body, which side of the figure, how far down, and its sign.
const WORN := [
	["Hat", 0, 0, "hat"], ["Face", 0, 1, "mask"], ["Neck", 0, 2, "pendant"], ["Jacket", 0, 3, "jacket"], ["OuterTop", 0, 4, "shirt"], ["InnerTop", 0, 5, "vest"], ["Back", 0, 6, "pack"],
	["Hands", 1, 0, "glove"], ["Waist", 1, 1, "belt"], ["OuterBottom", 1, 2, "trousers"], ["InnerBottom", 1, 3, "briefs"], ["FeetInner", 1, 4, "sock"], ["FeetOuter", 1, 5, "boot"],
]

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
	doll = Mirror.new(Vector2i(436, 750))
	# (one's double, who stands up straight for it whatever one is doing oneself)
	doll.world_3d = game.player.studio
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
	doll.face(Vector3.ZERO, 0.0, 3.6, 0.86, 0.35 + turn, 30.0, dt)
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
				game.hud.toast(made.get("done", "Made %s." % made["name"]), "hammer")
			refresh()


func paint() -> void:
	dim(0.35)
	var wide := 1290.0
	var r := Rect2((size - Vector2(wide, 672)) * 0.5 + Vector2(0, 2), Vector2(wide, 672))
	var q := sheet(r, _title(), "crate" if box != null else ("wrench" if bench > 0 else ("eye" if grooming else "bag")))
	_clothes(Rect2(q.position, Vector2(432, q.size.y)))
	var x := q.position.x + 452
	var w := 389.0
	UI.heading(self, Vector2(x, q.position.y), "Belt", w)
	grid("me", Vector2(x, q.position.y + 27), 0, 9, 9, 40.55, _other())
	UI.heading(self, Vector2(x, q.position.y + 84), "Inventory", w)
	grid("me", Vector2(x, q.position.y + 111), 9, 27, 6, 62.4, _other())
	for i in 3:
		# three places in the rack that there is no room behind
		UI.stud(self, Rect2(Vector2(x + (3 + i) * 65.4, q.position.y + 111 + 4 * 65.4), Vector2(62.4, 62.4)))
	var me: Dictionary = game.hud.me
	var b := Rect2(x, q.end.y - 152, w, 44)
	UI.card(self, b, UI.CARD_LOW, UI.EDGE)
	UI.beacon(self, b.position + Vector2(24, 22), "coin", 24, UI.AMBER, 0.4)
	UI.text(self, b.position + Vector2(46, 27), "Coins", 16, UI.TEXT)
	UI.lit(self, Vector2(b.end.x - 12, b.position.y + 29), "%.1f" % me.get("coins", 0.0), 22, UI.AMBER, "label", 2)
	var tips := [["Shift-click", "sends it across"], ["Right-click", "takes half"], ["Click outside", "throws it away"]]
	for i in tips.size():
		UI.text(self, Vector2(x + 2, q.end.y - 78 + i * 21), tips[i][0], 14, UI.GLOW, "label")
		UI.text(self, Vector2(x + 118, q.end.y - 78 + i * 21), tips[i][1], 15, UI.DIM)
	var right := Rect2(q.position.x + 862, q.position.y, q.size.x - 862, q.size.y)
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
	var f := Rect2(r.position + Vector2(70, 0), Vector2(292, r.size.y - 66))
	draw_rect(f, Color("021712"))
	for i in 12:
		UI.hair(self, Rect2(f.position.x, f.position.y + 22 + i * 44.0, f.size.x, 1), Color(UI.GLOW, 0.06))
	for i in 6:
		UI.hair(self, Rect2(f.position.x + 24 + i * 48.0, f.position.y, 1, f.size.y), Color(UI.GLOW, 0.05))
	var t := doll.get_texture()
	var k := minf(f.size.x / t.get_width(), f.size.y / t.get_height())
	var s := Vector2(t.get_width(), t.get_height()) * k
	draw_texture_rect(t, Rect2(f.get_center() - s * 0.5, s), false)
	UI.scan(self, f, 0.8)
	UI.frame(self, f, UI.EDGE)
	UI.brackets(self, f.grow(-6), UI.DIM, 16.0, 1.5)
	hot("spin", f, Callable(), "Drag to turn")
	if _down == "spin":
		turn += (mouse.x - _down_at.x) * 0.01
		_down_at = mouse
	var by := {}
	for w in _look.get("wear", []):
		by[w["slot"]] = w
	for s0 in WORN:
		var p := r.position + Vector2(2 if s0[1] == 0 else 370, 2 + s0[2] * 76)
		var b := Rect2(p, Vector2(60, 60))
		var id := "worn/" + String(s0[0])
		var w: Dictionary = by.get(s0[0], {})
		UI.slot(self, b, false, warm(id) > 0.3)
		if w.has("item"):
			UI.stack(self, b, w["item"], world, w["off"])
			if over == id:
				_card = [w["item"], "Click to take it off." if not (s0[0] in ["InnerTop", "InnerBottom"]) else "It stays on."]
		else:
			UI.icon(self, b.get_center(), s0[3], 30, Color(UI.GLOW, 0.22))
		# a wire from the slot to the figure
		var from := Vector2(b.end.x + 2.0, b.get_center().y) if s0[1] == 0 else Vector2(b.position.x - 2.0, b.get_center().y)
		UI.hair(self, Rect2(from.x - (0.0 if s0[1] == 0 else 6.0), from.y - 0.5, 6.0, 1.0), UI.EDGE)
		hot(id, b, _wear.bind(String(s0[0])), _slot_name(s0[0]))
	# what is wrong, under the figure
	var hurts: PackedStringArray = _look.get("hurts", PackedStringArray())
	var line := ", ".join(hurts) if hurts.size() > 0 else "Nothing wrong that a night's sleep would not mend."
	var c := Rect2(r.position.x, r.end.y - 56, r.size.x, 56)
	UI.card(self, c, UI.CARD_LOW if hurts.is_empty() else UI.WINE, UI.EDGE if hurts.is_empty() else UI.RED.darkened(0.4))
	UI.icon(self, c.position + Vector2(24, 28), "bandage", 24, UI.GLOW if hurts.is_empty() else UI.RED)
	para(c.position + Vector2(46, 2 if line.length() > 58 else 12), line, c.size.x - 58, 15, UI.TEXT if hurts.is_empty() else Color("ffc2cc"), 2)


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
		UI.heading(self, r.position, "By hand", r.size.x)
		var got := []
		for i in 4:
			var b := Rect2(r.position + Vector2(2 + (i % 2) * 65, 29 + (i / 2) * 65), Vector2(62, 62))
			var id := "lap/%d" % i
			UI.slot(self, b, false, warm(id) > 0.3)
			UI.stack(self, b, cells[i], world)
			got.append(cells[i])
			hot(id, b, _lay.bind(i, 1), "", _lay.bind(i, -1))
		var k: int = world.lap(got)
		UI.icon(self, r.position + Vector2(168, 93), "arrow", 34, UI.GLOW if k >= 0 else UI.FAINT)
		var out := Rect2(r.position + Vector2(208, 55), Vector2(76, 76))
		UI.slot(self, out, k >= 0, warm("lap/out") > 0.3)
		if k >= 0:
			for c in recipes:
				if c["index"] == k:
					UI.stack(self, out, c.get("item", {"id": c["id"], "n": c["n"], "max": 99, "q": 1}), world)
					hot("lap/out", out, _make.bind(c), "Make %s" % c["name"])
		top += 172
	elif not place.is_empty():
		top += _premises(r)
	var h := r.end.y - top - 128
	toggle("only", Rect2(r.position.x, top - 4, r.size.x, 26), "Only what I can make", only, func(v): only = v)
	var v := recipes.filter(func(c): return c["can"] or not only)
	pick = clampi(pick, 0, maxi(v.size() - 1, 0))
	# (several ways to the same thing are told apart by what goes into them)
	var ways := {}
	for c in v:
		ways[c["id"]] = ways.get(c["id"], 0) + 1
	rows("recipes", Rect2(r.position.x, top + 30, r.size.x, h - 30), v.size(), 42.0, func(i: int, b: Rect2):
		var c: Dictionary = v[i]
		var id := "r%d" % i
		UI.row(self, b, i, i == pick, warm(id) > 0.3)
		var t: Texture2D = world.icon(c["id"], c.get("look", 0))
		if t:
			draw_texture_rect(t, Rect2(b.position + Vector2(8, 3), Vector2(36, 36)), false, Color(1, 1, 1, 1.0 if c["can"] else 0.4))
		if c.has("item"):
			# something of one's own that wants seeing to
			draw_rect(Rect2(b.position, Vector2(3, b.size.y)), c["item"]["tone"])
			if b.has_point(mouse):
				_card = [c["item"], ""]
		var more: String = "  x%d" % c["n"] if c["n"] > 1 else ""
		if ways[c["id"]] > 1 and c["need"].size() > 0:
			more += "  (%s)" % c["need"][0]["name"]
		UI.text(self, b.position + Vector2(52, 27), UI.title(c["name"]) if c.has("item") else String(c["name"]).capitalize() + more, 16, (UI.GLOW if i == pick else UI.TEXT) if c["can"] else UI.DIM.darkened(0.2), "text", 0, b.size.x - 84)
		if c["can"]:
			UI.icon(self, Vector2(b.end.x - 15, b.get_center().y), "check", 13, UI.GLOW)
		hot(id, b, func(): pick = i))
	if v.is_empty():
		para(Vector2(r.position.x, top + 34), "Nothing here can be made from what you carry." if only else "This bench wants a trade you have not learned.", r.size.x, 16, UI.DIM)
		return
	var c: Dictionary = v[pick]
	var y := r.end.y - 92
	var x := r.position.x
	var each := minf(80.0, r.size.x / maxi(c["need"].size(), 1))
	for n in c["need"]:
		var enough: bool = n["have"] >= n["n"]
		var b := Rect2(x + 1, y, each - 4, 34)
		UI.card(self, b, UI.CARD if enough else UI.WINE)
		var t: Texture2D = world.icon(n["id"], 0)
		if t:
			draw_texture_rect(t, Rect2(b.position + Vector2(2, 2), Vector2(30, 30)), false)
		UI.text(self, Vector2(b.position.x + 34, y + 22), "%d/%d" % [n["have"], n["n"]], 14, UI.GLOW if enough else UI.RED, "label", 0, each - 38)
		if b.has_point(mouse):
			_tip = n.get("name", "")
		x += each
	if making >= 0.0:
		UI.bar(self, Rect2(r.position.x, r.end.y - 42, r.size.x, 32), making / minf(made["secs"] * 0.4, 5.0), "amber")
	else:
		button("make", Rect2(r.position.x, r.end.y - 48, r.size.x, 48), "Put it right" if c.has("item") else "Make it", _make.bind(c), {"icon": "hammer", "off": not c["can"], "tone": "amber", "size": 19})


## Whose bench it is, how good it is, and how trade goes. Returns the height it took.
func _premises(r: Rect2) -> float:
	var y := r.position.y
	UI.heading(self, Vector2(r.position.x, y), "A %s bench" % place["grade"], r.size.x)
	y += 26
	if place["top"]:
		UI.text(self, Vector2(r.position.x, y + 14), "There is nothing left to improve on it.", 14, UI.DIM)
	else:
		var can := true
		var x := r.position.x
		for n in place["need"]:
			var enough: bool = n["have"] >= n["n"]
			can = can and enough
			var b := Rect2(x, y - 3, 62, 28)
			UI.card(self, b, UI.CARD if enough else UI.WINE)
			var t: Texture2D = world.icon(n["id"], 0)
			if t:
				draw_texture_rect(t, Rect2(b.position + Vector2(2, 2), Vector2(24, 24)), false)
			UI.text(self, Vector2(b.position.x + 27, b.position.y + 19), "%d/%d" % [n["have"], n["n"]], 12, UI.GLOW if enough else UI.RED, "label", 0, 34)
			if b.has_point(mouse):
				_tip = n["name"]
			x += 66
		button("better", Rect2(r.end.x - 40, y - 5, 40, 32), "", func():
			var e: String = world.improve_bench()
			game.hud.toast(e if e != "" else "That will make better work.", "hammer")
			refresh(), {"icon": "up2", "off": not can, "tip": "Improve the bench"})
	y += 34
	if not place.has("room"):
		return 66.0
	var b := Rect2(r.position.x, y, r.size.x, 108)
	UI.card(self, b, UI.CARD_LOW, UI.EDGE)
	UI.lit(self, b.position + Vector2(10, 21), place["name"], 16, UI.GLOW, "label", 0, r.size.x - 20)
	UI.text(self, b.position + Vector2(10, 42), "%.0f coins in the till, %d on the shelves" % [place["till"], place["stock"]], 14, UI.TEXT)
	var who := ", ".join(place["hands"])
	UI.text(self, b.position + Vector2(10, 61), who if who != "" else ("Wants a %s: ask somebody" % place["want"] if place["want"] != "" else "Nobody works here"), 14, UI.DIM, "text", 0, r.size.x - 20)
	var id: int = place["room"]
	var w := (r.size.x - 28.0) / 3.0
	button("shelf", Rect2(b.position.x + 8, b.end.y - 36, w, 29), "Shelves", func(): box = place["box"]; stale(), {"size": 13})
	button("in", Rect2(b.position.x + 14 + w, b.end.y - 36, w, 29), "Put in 20", func(): world.till(id, 20.0); refresh(), {"size": 13, "tip": "Flour has to be bought before bread can be sold"})
	button("out", Rect2(b.position.x + 20 + w * 2.0, b.end.y - 36, w, 29), "Take all", func(): world.till(id, -1e9); game.sound("coin", 0.7); refresh(), {"size": 13})
	return 66.0 + 118.0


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
	UI.heading(self, r.position, world.box_name(box), r.size.x)
	var px := (r.size.x - 4.0) / 5.0 - UI.GAP
	var n := mini(v.size(), 35)
	grid(box, r.position + Vector2(2, 29), 0, n, 5, px, "me")
	for i in range(n, ceili(n / 5.0) * 5):
		UI.stud(self, Rect2(r.position + Vector2(2, 29) + Vector2(i % 5, i / 5) * (px + UI.GAP), Vector2(px, px)))
	if bench > 0:
		button("back", Rect2(r.position.x, r.end.y - 98, r.size.x, 42), "Back to the bench", func(): box = null; refresh(), {"icon": "back", "tone": "metal"})
	button("all", Rect2(r.position.x, r.end.y - 48, r.size.x, 48), "Take everything", _take_all, {"icon": "hand", "size": 18})


func _take_all() -> void:
	for i in things(box).size():
		world.send_item(box, i, "me")
	game.sound("pop", 0.6)
	refresh()


# ------------------------------------------------------------- hair and paint

func _groom(r: Rect2) -> void:
	var g: Dictionary = world.grooming()
	var y := r.position.y
	y += UI.heading(self, Vector2(r.position.x, y), "Hair and paint", r.size.x)
	var n := 0
	for k in [["style", "Hair"], ["length", "Length"], ["fringe", "Fringe"], ["part", "Parting"], ["tie", "Tied"], ["makeup", "Paint"]]:
		if not g.has(k[0]):
			continue
		if n % 2 == 0:
			draw_rect(Rect2(r.position.x, y, r.size.x, 40), UI.ROW)
		UI.text(self, Vector2(r.position.x + 8, y + 25), k[1], 16, UI.TEXT)
		slider("g" + k[0], Rect2(r.position.x + 82, y + 4, r.size.x - 96, 30), g[k[0]], 0.0, 1.0, func(v): world.groom(k[0], v))
		y += 40
		n += 1
	button("roll", Rect2(r.position.x, y + 8, r.size.x, 42), "Something else entirely", func(): world.groom("any", randf()), {"icon": "swap"})
	y += 62
	y += UI.heading(self, Vector2(r.position.x, y), "Skins", r.size.x)
	skins("skin", Rect2(r.position.x + 2, y + 2, r.size.x - 4, 0), 1, refresh)


func finish() -> void:
	held = {}
