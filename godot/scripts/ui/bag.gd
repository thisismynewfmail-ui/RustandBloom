extends Screen
## What one wears and carries, and what can be made of it. On the left the figure and its
## clothes; in the middle a few squares to put things together in, the pack, and the belt; on the
## right the recipes, or whatever chest or bench or mirror has been opened; and in creative mode
## everything there is (`plenty.gd`).

## Where on the body, and the sign for a place with nothing in it, four to a row.
const WORN := [
	["Hat", "hat"], ["Face", "mask"], ["Neck", "pendant"], ["Back", "pack"],
	["Jacket", "jacket"], ["OuterTop", "shirt"], ["InnerTop", "vest"], ["Hands", "glove"],
	["OuterBottom", "trousers"], ["InnerBottom", "briefs"], ["Waist", "belt"], ["FeetInner", "sock"],
	["FeetOuter", "boot"],
]
const NAMES := {"InnerTop": "Undershirt", "OuterTop": "Top", "InnerBottom": "Underwear", "OuterBottom": "Trousers or skirt", "FeetInner": "Socks", "FeetOuter": "Shoes"}
const PAGES := [["Recipes", "plans"], ["Skills", "medal"], ["Body", "anatomy"]]
const ALL := 3  # and the page with everything there is, in creative mode
const GRADES := ["", "Q1", "Q2", "Q3", "Q4", "Q5"]
## The body on the page about it, part by part, on a field 60 wide and 100 high: head, trunk,
## arms and legs, as `harm` counts them.
const FIGURE := [
	[[Vector2(-6, -46), Vector2(6, -46), Vector2(9, -43), Vector2(9, -34), Vector2(5, -29), Vector2(-5, -29), Vector2(-9, -34), Vector2(-9, -43)]],
	[[Vector2(-12, -26), Vector2(12, -26), Vector2(14, -21), Vector2(11, -6), Vector2(-11, -6), Vector2(-14, -21)], [Vector2(-10, -4), Vector2(10, -4), Vector2(12, 5), Vector2(-12, 5)]],
	[[Vector2(-15, -26), Vector2(-16, -20), Vector2(-17, -8), Vector2(-22, -8), Vector2(-21, -23)], [Vector2(-17, -6), Vector2(-16, 9), Vector2(-21, 9), Vector2(-22, -6)]],
	[[Vector2(15, -26), Vector2(21, -23), Vector2(22, -8), Vector2(17, -8), Vector2(16, -20)], [Vector2(17, -6), Vector2(22, -6), Vector2(21, 9), Vector2(16, 9)]],
	[[Vector2(-12, 7), Vector2(-1.5, 7), Vector2(-2, 24), Vector2(-10, 24)], [Vector2(-10, 26), Vector2(-2, 26), Vector2(-3, 45), Vector2(-9, 45)]],
	[[Vector2(1.5, 7), Vector2(12, 7), Vector2(10, 24), Vector2(2, 24)], [Vector2(2, 26), Vector2(10, 26), Vector2(9, 45), Vector2(3, 45)]],
]
const PX := 49.0  # a place for one thing

var box = null  # an open container
var bench := -1
var bench_name := ""
var grooming := false
var doll: Mirror
var turn := 0.0
var page := 0
var find := ""
var cells := [null, null, null, null]  # laid out by hand
var recipes := []
var pick := -1  # or the recipe that is laid out, by its number
var _first := [Vector2.ZERO, Vector2.ZERO]  # where the belt begins, and the pack
var making := -1.0
var made := {}
var place := {}  # the bench, and the business round it
var all: Plenty  # in creative mode: whatever one could wish for
var _t := 0.0
var _since := 0.0
var _look := {}


func begin(o: Dictionary) -> void:
	keeps = "desk"
	moves = true
	box = o.get("box")
	bench = o.get("bench", -1)
	bench_name = o.get("name", "")
	grooming = o.get("mirror", false)
	_help_oneself()
	if o.has("page") or all == null:
		page = clampi(int(o.get("page", 0)), 0, ALL if all else 2)
	doll = Mirror.new(Vector2i(404, 474))
	# (one's double, who stands up straight for it whatever one is doing oneself)
	doll.world_3d = game.player.studio
	add_child(doll)
	refresh()


func finish() -> void:
	held = {}


## Creative mode has a page of its own, for as long as it lasts: one may switch it on and off while the bag is open.
## True if it has just been switched.
func _help_oneself() -> bool:
	var on: bool = game.hud.me.get("creative", false) and Plenty.there(world)
	if on == (all != null):
		return false
	all = null
	if on:
		all = Plenty.new()
		all.begin(self)
	elif held.get("box") is String and held["box"] == Plenty.BOX:
		held = {}
	page = ALL if on and box == null and bench <= 0 and not grooming else (0 if page == ALL else page)
	return true


func refresh() -> void:
	recipes = world.recipes(maxi(bench, 0))
	# whatever of one's own wants seeing to, then what can be made, and the rest by name
	recipes.sort_custom(func(a, b): return a.has("item") if a.has("item") != b.has("item") else (a["can"] if a["can"] != b["can"] else a["name"] < b["name"]))
	_look = world.person(1)
	place = world.bench_info() if bench > 0 else {}
	stale()


func _process(dt: float) -> void:
	super(dt)
	doll.face(Vector3.ZERO, 0.0, 3.6, 0.86, 0.30 + turn, 30.0, dt)
	_t -= dt
	if _t <= 0.0:
		_t = 0.5
		_look = world.person(1)
	if _help_oneself():
		# (nobody asks for a trade there, and so there is more to be made at a bench)
		refresh()
	_since = dt
	if making >= 0.0:
		making += dt
		if int(making * 3.0) != int((making - dt) * 3.0):
			game.sound("hammer" if bench > 0 else "tick", 0.4)
		if making >= _long():
			making = -1.0
			if world.make(made["index"]):
				game.sound("pop", 0.7)
				game.hud.toast(made.get("done", "Made %s." % made["name"]), "gift", "toolbox")
			refresh()


## (How long the thing takes that is being made.)
func _long() -> float:
	return minf(made["secs"] * 0.4, 5.0)


func paint() -> void:
	var r := middle(1140, 602)
	sheet(r, _title(), _sign())
	var p := r.position
	_equip(Rect2(p + Vector2(22, 22), Vector2(214, 477)))
	para(p + Vector2(22, 506), "Drag garments onto a slot, or double-click to wear them.", 214, 13, Color("4fa88e"))
	_craft(Rect2(p + Vector2(248, 22), Vector2(212, 132)))
	var tips := [["Shift-click", "moves a stack at once"], ["Right-drag", "takes half of it"], ["Double-click", "wears, reads or uses"], ["Drop outside", "throws it away"]]
	for i in tips.size():
		var y := p.y + 95.0 + i * 18.4
		UI.text(self, Vector2(p.x + 474, y), tips[i][0], 13, Color("3fd0a4"), "bold")
		UI.text(self, Vector2(p.x + 478 + UI.width(tips[i][0], 13, "bold"), y), tips[i][1], 13, Color("5f9f8d"))
	_pack(Rect2(p + Vector2(248, 164), Vector2(463, 238)))
	if not place.is_empty():
		_premises(Rect2(p + Vector2(248, 412), Vector2(463, r.size.y - 412 - 24)))
	else:
		_about(Rect2(p + Vector2(248, 416), Vector2(463, r.size.y - 416 - 30)))
	var right := Rect2(p + Vector2(722, 22), Vector2(r.size.x - 722 - 70, r.size.y - 46))
	if box != null and page != ALL:
		_box(right)
	elif grooming:
		_groom(right)
	else:
		_pages(right, r)
	if all:
		all.fly(_since, _seat)


func _title() -> String:
	if box != null and page != ALL:
		return world.box_name(box)
	if bench > 0:
		return bench_name
	return "In the mirror" if grooming else "Inventory"


func _sign() -> String:
	return "box" if box != null and page != ALL else ("plans" if bench > 0 else ("figure" if grooming else "toolbox"))


# ------------------------------------------------------------- what one has on

func _equip(r: Rect2) -> void:
	var q := UI.panel(self, r, "Equip")
	var f := UI.snap(Rect2(q.position, Vector2(202, 236)))
	_blue(f)
	draw_texture_rect(doll.get_texture(), f, false)
	_lines(f)
	hot("spin", f, Callable(), "Drag to turn")
	if _down == "spin":
		turn += (mouse.x - _down_at.x) * 0.01
		_down_at = mouse
	var by := {}
	for w in _look.get("wear", []):
		by[w["slot"]] = w
	var at := Vector2(f.position.x + 1.0, f.end.y + 4.0)
	var px := 48.75
	for i in 16:
		var b := Rect2(at + Vector2((i % 4) * (px + UI.GAP), (i / 4) * (px + UI.GAP)), Vector2(px, px))
		if i >= WORN.size():
			UI.stud(self, b)
			continue
		var slot: String = WORN[i][0]
		var id := "worn/" + slot
		var w: Dictionary = by.get(slot, {})
		# whatever the cursor holds, where could it go?
		var fits: bool = not held.is_empty() and held["item"]["kind"] == "clothing"
		UI.slot(self, b, false, warm(id) > 0.3)
		if w.has("item"):
			var it: Dictionary = w["item"].duplicate()
			it["q"] = 1  # (how good it is stands beside it in letters)
			UI.stack(self, b, it, world, w["off"])
			UI.over(self, Vector2(b.position.x + 4.0, b.end.y - 5.0), GRADES[clampi(w["item"]["q"], 1, 5)], 10, Color("b4e08e"), "label")
			if over == id:
				_card = [w["item"], "Click to take it off." if not (slot in ["InnerTop", "InnerBottom"]) else "It stays on."]
		else:
			UI.icon(self, b.get_center(), WORN[i][1], 29.0, Color("0c7a5c") if not fits else Color(UI.GLOW, 0.5 + 0.2 * sin(age * 6.0)))
		hot(id, b, _wear.bind(slot), NAMES.get(slot, slot) if not w.has("item") else "")


## The blue behind a figure on a screen, and the lines over it.
func _blue(f: Rect2) -> void:
	UI.ramp(self, f, Color("3f719c"), Color("234766"))


func _lines(f: Rect2) -> void:
	var y := f.position.y + 1.0
	while y < f.end.y:
		UI.hair(self, Rect2(f.position.x, y, f.size.x, 1.0), Color(0.0, 0.05, 0.12, 0.17))
		y += 3.0
	UI.frame(self, f, Color(0.02, 0.07, 0.10, 0.9), 1.0)


func _wear(slot: String) -> void:
	if all and all.carried():
		all.put_on(slot)
	elif not held.is_empty():
		if str(held["box"]) == "me" and held["item"]["kind"] == "clothing":
			if world.wear(1, slot, held["i"]):
				game.sound("leaves", 0.5)
		held = {}
	elif world.wear(1, slot, -1):
		game.sound("leaves", 0.5)
	refresh()


## What one carries out of the page with everything on it is in no bag yet.
func _grab(b: Variant, i: int, send: Variant, half: bool) -> void:
	if not (all and all.carried()):
		super(b, i, send, half)
	elif str(b) == "me":
		all.put(i, half)


func key(e: InputEventKey) -> bool:
	return all != null and page == ALL and all.key(e)


## Pressed twice: eaten, read, put on, or taken in the hand.
func twice(id: String) -> bool:
	if not id.begins_with("me/"):
		return false
	var i := int(id.get_slice("/", 1))
	# (the first press has picked it up)
	held = {}
	var s = things("me")[i] if i < things("me").size() else null
	if DroidCard.is_part(s) and s["somebody"]:
		# (that is no thing in a bag, but somebody one is carrying about)
		game.open("droid", {"id": s["soul"]})
		return true
	var d: Dictionary = world.use_from(i)
	if d.has("wear"):
		if world.wear(1, "", i):
			game.sound("leaves", 0.5)
	elif d.has("hand"):
		game.sound("tick", 0.5)
	else:
		game.outcome(d)
	refresh()
	return true


# ------------------------------------------------------------- the pack

func _pack(r: Rect2) -> void:
	UI.panel(self, r, "Pack")
	var s := Rect2(r.position + Vector2(72, 4), Vector2(236, 18))
	UI.ramp(self, s, Color("00503c"), Color("003d2e"))
	UI.hair(self, Rect2(s.position, Vector2(s.size.x, 1)), Color("001c15"))
	draw_polyline([s.position + Vector2(8, 5), s.position + Vector2(12, 9), s.position + Vector2(8, 13)], UI.DIM, 1.6, true)
	var weight := 0.0
	var n := 0
	for x in things("me"):
		if x is Dictionary:
			weight += x["weight"]
			n += 1
	UI.text(self, s.position + Vector2(19, 13.6), "What you carry: %d of 36, %.1f kg" % [n, weight], 13, Color("2fae88"), "label", 0, 212.0)
	UI.text(self, Vector2(r.position.x + 374, r.position.y + 18), "¤%.2f" % game.hud.me.get("coins", 0.0), 14, Color("e8a33c"), "label", 2, 62.0)
	var k := Rect2(r.end.x - 81, r.position.y + 2, 73, 22)
	UI.plate(self, "gkey_hot" if warm("sort") > 0.4 else "gkey", k)
	UI.emblem(self, k.position + Vector2(18, 11), "sort", 14.0)
	UI.text(self, k.position + Vector2(31, 15.6), "SORT", 13, UI.TEXT, "label")
	hot("sort", k, func(): world.tidy(); held = {}; refresh(), "Like with like, and stacks poured together")
	var g := r.position + Vector2(7, 27)
	grid("me", g, 9, 27, 9, PX - 0.95, box)
	var b := g + Vector2(0, 3 * (PX + 1.05) + 7.0)
	grid("me", b, 0, 9, 9, PX - 0.95, box)
	if _card is Array and DroidCard.is_part(_card[0]) and _card[0]["somebody"]:
		_card[1] = "Press twice for the page about it."
	for i in 9:
		UI.text(self, b + Vector2(i * (PX + 1.05) + 3.0, 10.5), str(i + 1), 10, Color("2aa583"), "label")
	_first = [b, g]


## Where a place in the bag is to be seen: the belt is under the pack.
func _seat(i: int) -> Rect2:
	var px := PX - 0.95
	var j := i if i < 9 else i - 9
	return Rect2(_first[0 if i < 9 else 1] + Vector2(j % 9, j / 9) * (px + UI.GAP), Vector2(px, px))


# ------------------------------------------------------------- putting things together

func _picked() -> Dictionary:
	for c in recipes:
		if c["index"] == pick:
			return c
	return {}


func _craft(r: Rect2) -> void:
	UI.panel(self, r, bench_name if bench > 0 else "Craft")
	var c := _picked()
	var got := []
	for i in 4:
		var b := Rect2(r.position + Vector2(7 + (i % 2) * (PX + 1.0), 27 + (i / 2) * (PX + 1.0)), Vector2(PX - 1.0, PX - 1.0))
		var id := "lap/%d" % i
		UI.slot(self, b, false, warm(id) > 0.3)
		if not c.is_empty():
			# a recipe laid out: what goes into it, and how much of that there is
			if i < c["need"].size():
				var n: Dictionary = c["need"][i]
				var enough: bool = n["have"] >= n["n"]
				var t: Texture2D = world.icon(n["id"], 0)
				if t:
					draw_texture_rect(t, b.grow(-4.0), false, Color(1, 1, 1, 0.85 if enough else 0.35))
				UI.over(self, b.end - Vector2(3, 4), "%d/%d" % [mini(n["have"], 99), n["n"]], 11, Color("c8ffec") if enough else UI.RED, "label", 2)
				hot(id, b, func(): pick = -1, n["name"])
			else:
				hot(id, b, func(): pick = -1)
		else:
			UI.stack(self, b, cells[i], world)
			got.append(cells[i])
			if bench <= 0:
				hot(id, b, _lay.bind(i, 1), "", _lay.bind(i, -1))
	if c.is_empty() and bench <= 0:
		var k: int = world.lap(got)
		for x in recipes:
			if x["index"] == k and k >= 0:
				c = x
	var ready_: bool = not c.is_empty() and c["can"]
	var m := r.position + Vector2(130.0, 78.0)
	draw_polyline([m + Vector2(-5, -10), m + Vector2(4, 0), m + Vector2(-5, 10)], Color(0, 0.05, 0.04, 0.9), 6.0, true)
	draw_polyline([m + Vector2(-5, -10), m + Vector2(4, 0), m + Vector2(-5, 10)], UI.GLOW if ready_ else UI.DIM, 3.2, true)
	var out := Rect2(r.position + Vector2(155, 52), Vector2(PX - 1.0, PX - 1.0))
	UI.slot(self, out, ready_ and making < 0.0, warm("lap/out") > 0.3)
	if making >= 0.0:
		var a := clampf(making / _long(), 0.0, 1.0)
		UI.ramp(self, Rect2(out.position.x, out.end.y - out.size.y * a, out.size.x, out.size.y * a), Color("ffb84a"), Color("a8560c"))
		_result(out, made, 0.7)
	elif not c.is_empty():
		_result(out, c, 1.0 if ready_ else 0.35)
		if ready_:
			hot("lap/out", out, _make.bind(c), "Make %s" % c["name"] if not c.has("item") else _meant(c))
	var word := "Making it" if making >= 0.0 else (_meant(c) if ready_ else ("Not enough" if not c.is_empty() else ""))
	UI.text(self, Vector2(out.get_center().x, out.end.y + 15.0), word, 11, UI.AMBER if making >= 0.0 else UI.SILVER, "label", 1)


## The picture of what a recipe comes to: a weapon of one's own that is put right is that very one.
func _drawing(c: Dictionary, px: float) -> Texture2D:
	return UI.pic(c["item"], world, px) if c.has("item") else world.icon(c["id"], 0)


func _meant(c: Dictionary) -> String:
	return "Put it right" if c.has("item") else "Make it"


func _result(b: Rect2, c: Dictionary, a: float) -> void:
	var t := _drawing(c, b.size.x - 8.0)
	if t:
		draw_texture_rect(t, b.grow(-4.0), false, Color(1, 1, 1, a))
	if c["n"] > 1:
		UI.over(self, b.end - Vector2(4, 5), str(c["n"]), 13, Color("f4fffb"), "label", 2)


func _lay(i: int, n: int) -> void:
	pick = -1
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


# ------------------------------------------------------------- the pages on the right

func _pages(r: Rect2, whole: Rect2) -> void:
	var top := Rect2(r.position + Vector2(0, 5), Vector2(r.size.x, 34))
	if all:
		_leaves(top)
	else:
		tabs("page", top, PAGES, page, func(i): page = i)
	var q := Rect2(r.position + Vector2(0, 47), r.size - Vector2(0, 47))
	match page:
		0: _recipes(q, whole)
		1: _skills(q)
		2: _body(q)
		ALL: all.paint(q, whole)


## In creative mode: everything there is, and the other pages as far to the right as they go, with only their signs on them. (With a
## box open there is only that beside it.)
func _leaves(r: Rect2) -> void:
	tabs("plenty", r, [["Creative", "cube"]], 0 if page == ALL else -1, func(_i): page = ALL)
	var v: Array = PAGES if box == null else [[world.box_name(box), "box"]]
	for i in v.size():
		var b := UI.snap(Rect2(r.end.x - (v.size() - i) * 37.0 + 3.0, r.position.y + 5.0, 34.0, r.size.y - 6.5))
		var k := "page%d" % i
		var on: bool = page == i
		var hover := warm(k) > 0.4
		UI.ramp(self, b, Color("007256") if on else (Color("003d2f") if hover else Color("00271e")), Color("004a38") if on else (Color("002e23") if hover else Color("001a14")))
		UI.frame(self, b, Color("12b088") if on else (Color("0a5f4a") if hover else Color("073f31")), 1.0)
		UI.emblem(self, b.get_center(), v[i][1], 18.0, 1.0 if on or hover else 0.75)
		hot(k, b, func(): page = i, v[i][0])


func _recipes(r: Rect2, whole: Rect2) -> void:
	var f := Rect2(r.position, Vector2(r.size.x, 32))
	draw_rect(f, UI.BLACK)
	UI.frame(self, f, Color("3f4a4c") if not typing() else UI.EDGE, 1.0)
	field("find", f, find, func(t): find = t; roll_to("recipes", 0), "Search hand recipes..." if bench <= 0 else "Search what this bench makes...", false, Callable(), {"bare": true, "size": 15})
	var v := recipes
	if find != "":
		var w := find.to_lower()
		v = recipes.filter(func(c): return String(c["name"]).to_lower().contains(w) or c["need"].any(func(n): return String(n["name"]).to_lower().contains(w)))
	var list := Rect2(r.position + Vector2(0, 38), r.size - Vector2(0, 38))
	if v.is_empty():
		para(list.position + Vector2(4, 6), "Nothing like that can be made here." if find != "" else "Nothing is made here.", r.size.x - 8, 15, UI.DIM)
		return
	rows("recipes", list, v.size(), 43.4, _recipe.bind(v), false)
	pager("recipes", whole)


func _recipe(i: int, b: Rect2, v: Array) -> void:
	var c: Dictionary = v[i]
	var id := "r%d" % i
	var can: bool = c["can"]
	var on: bool = c["index"] == pick
	var hover := warm(id) > 0.3
	b = UI.snap(Rect2(b.position, b.size - Vector2(0, 4.0)))
	draw_rect(b, (Color("005c46") if on or hover else Color("002e24")) if can else (Color("00281f") if on or hover else Color("001711")))
	if on:
		UI.frame(self, b, UI.GLOW if can else UI.DIM, 1.0)
	var q := Rect2(b.position + Vector2(4, 4.7), Vector2(30, 30))
	draw_rect(q, UI.BLACK)
	UI.frame(self, q, Color("0a4a3a") if can else Color("05281f"), 1.0)
	var t := _drawing(c, 26.0)
	if t:
		draw_texture_rect(t, q.grow(-2.0), false, Color(1, 1, 1, 1.0 if can else 0.55))
	if c.has("item"):
		UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), c["item"]["tone"])
		if over == id:
			_card = [c["item"], ""]
	UI.text(self, b.position + Vector2(43, 16.4), "%s%s" % [UI.titled(c["name"]), " ×%d" % c["n"] if c["n"] > 1 else ""], 15, Color("2fe0ae") if can else Color("4b8674"), "label", 0, b.size.x - 52.0)
	# what goes into it: in red whatever there is not enough of
	var x := b.position.x + 43.0
	for k in c["need"].size():
		var n: Dictionary = c["need"][k]
		var s := "%d %s%s" % [n["n"], UI.titled(n["name"]), ", " if k < c["need"].size() - 1 else ""]
		var w := UI.width(s, 13)
		if x + w > b.end.x - 6.0:
			UI.text(self, Vector2(x, b.position.y + 32.6), "...", 13, UI.DIM)
			break
		UI.text(self, Vector2(x, b.position.y + 32.6), s, 13, Color("8fcdb8") if n["have"] >= n["n"] else Color("e8687e"))
		x += w
	hot(id, b, _choose.bind(c), "" if can or c.has("item") else "What is red is missing")


## Lay a recipe out; pressed again, make it.
func _choose(c: Dictionary) -> void:
	if pick == c["index"]:
		_make(c)
		return
	pick = c["index"]
	cells = [null, null, null, null]


const SKILL_SIGNS := {
	"craft": "toolbox", "metalwork": "cog", "cooking": "food", "farming": "wild", "medicine": "medkit", "trade": "coin", "talk": "talk", "fighting": "foes", "marksmanship": "pistol", "stealth": "hidden", "science": "tube", "art": "spark",
	"building": "bricks", "animals": "paw", "faith": "purpose", "endurance": "suit",
}

func _skills(r: Rect2) -> void:
	var v: Array = _look.get("skills", [])
	var y := r.position.y
	var h := minf((r.size.y - 34.0) / maxi(v.size(), 1), 33.0)
	for i in v.size():
		var b := UI.snap(Rect2(r.position.x, y, r.size.x, h - 2.0))
		var m := b.get_center().y
		draw_rect(b, Color("002e24") if i % 2 == 0 else Color("00231b"))
		var name: String = v[i]["name"]
		UI.emblem(self, Vector2(b.position.x + 17, m), SKILL_SIGNS.get(name.to_lower(), "medal"), 18.0)
		UI.text(self, Vector2(b.position.x + 35, m + 5.0), name.capitalize(), 14, Color("2fe0ae"), "label", 0, 112.0)
		var x: float = clampf(v[i]["v"], 0.0, 1.0) * clampf((age - 0.05 - i * 0.02) / 0.35, 0.0, 1.0)
		UI.bar(self, Rect2(b.position.x + 150, m - 7.0, b.size.x - 200, 14), x, "green")
		UI.text(self, Vector2(b.end.x - 8, m + 5.0), str(roundi(v[i]["v"] * 100.0)), 14, UI.TEXT, "label", 2)
		y += h
	UI.text(self, Vector2(r.position.x + 2, r.end.y - 14.0), "Doing a thing is how one gets better at it.", 14, UI.DIM)


func _body(r: Rect2) -> void:
	var me: Dictionary = game.hud.me
	if me.is_empty():
		return
	var f := UI.snap(Rect2(r.position, Vector2(132, 214)))
	draw_rect(f, Color("02120e"))
	for i in 11:
		UI.hair(self, Rect2(f.position.x, f.position.y + 10 + i * 20.0, f.size.x, 1), Color(UI.GLOW, 0.06))
	for i in 6:
		UI.hair(self, Rect2(f.position.x + 16 + i * 20.0, f.position.y, 1, f.size.y), Color(UI.GLOW, 0.05))
	_figure(f.get_center() + Vector2(0, 2), me)
	var sweep := fposmod(age * 0.42, 1.35)
	if sweep < 1.0:
		UI.hair(self, Rect2(f.position.x, f.position.y + f.size.y * sweep, f.size.x, 1.2), Color(UI.GLOW, 0.45))
	UI.frame(self, f, UI.EDGE, 1.0)
	var x := f.end.x + 10.0
	var w := r.end.x - x
	var y := r.position.y
	for v: Array in [["Health", me["health"], ""], ["Blood", clampf((me["blood"] - 0.35) / 0.65, 0.0, 1.0), ""], ["Breath", me["wind"], ""], ["Wits", me["wits"], ""], ["Pain", 1.0 - me["pain"], "%d%%" % roundi(me["pain"] * 100.0)], ["Warmth", 1.0 - clampf(absf(me["heat"] - 37.0) / 3.0, 0.0, 1.0), "%.1f°" % me["heat"]]]:
		UI.text(self, Vector2(x, y + 17), v[0], 14, UI.TEXT, "label")
		UI.bar(self, Rect2(x + 62, y + 4, w - 112, 16), v[1], UI.tone(v[1]))
		UI.text(self, Vector2(r.end.x - 2, y + 17), v[2] if v[2] != "" else str(roundi(v[1] * 100.0)), 13, UI.mood(v[1]), "label", 2)
		y += 28.0
	UI.text(self, Vector2(x, y + 18), "Mostly you feel %s." % _feeling(me["mood"]), 14, UI.DIM)
	# what is wrong, line by line
	y = f.end.y + 12.0
	y += UI.heading(self, Vector2(r.position.x, y), "What is wrong", r.size.x)
	var hurts: PackedStringArray = _look.get("hurts", PackedStringArray())
	if hurts.is_empty():
		para(Vector2(r.position.x + 2, y - 6), "Nothing that a night's sleep would not mend.", r.size.x - 4, 15, UI.TEXT)
		return
	for i in hurts.size():
		if y + 28.0 > r.end.y:
			UI.text(self, Vector2(r.position.x + 6, y + 14), "and %d more" % (hurts.size() - i), 14, UI.DIM)
			break
		var b := UI.snap(Rect2(r.position.x, y, r.size.x, 26))
		draw_rect(b, Color("3a0616"))
		UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.RED)
		UI.emblem(self, b.position + Vector2(17, 13), "bleeding", 16.0)
		UI.text(self, b.position + Vector2(32, 18), sentence(hurts[i]), 14, Color("ffc2cc"), "text", 0, b.size.x - 40.0)
		y += 29.0


static func _feeling(s: String) -> String:
	return {"joy": "cheerful", "sadness": "sad", "anger": "angry", "fear": "afraid", "boredom": "bored", "shame": "ashamed", "pain": "how much it hurts", "love": "fond of somebody", "pride": "proud", "grief": "grief", "surprise": "surprised", "disgust": "disgusted"}.get(s, s if s != "" else "nothing much")


## The body as a scanner sees it: green where it is whole, then amber, then red.
func _figure(c: Vector2, me: Dictionary) -> void:
	var h: Array = me.get("harm", [0, 0, 0, 0, 0, 0])
	for i in FIGURE.size():
		# (it faces one: the left arm is the one at the right)
		var v := float(h[[0, 1, 3, 2, 5, 4][i]])
		var col := UI.GLOW.lerp(UI.AMBER, clampf(v * 3.0, 0.0, 1.0)).lerp(UI.RED, clampf(v * 1.8 - 0.3, 0.0, 1.0))
		var blink := 1.0 if v < 0.55 else 0.65 + 0.35 * sin(age * 8.0)
		for q in FIGURE[i]:
			var p := PackedVector2Array()
			for a in q:
				p.append(c + a * 2.05)
			draw_colored_polygon(p, Color(col, (0.28 + 0.25 * clampf(v * 2.0, 0.0, 1.0)) * blink))
			p.append(p[0])
			draw_polyline(p, Color(col, 0.95 * blink), 1.5, true)
	draw_circle(c + Vector2(6.0, -34.0), 2.4 + 1.6 * pow(absf(sin(age * 3.4)), 6.0), Color(UI.RED, 0.9), true, -1, true)


# ------------------------------------------------------------- under the pack

## Whatever the pointer is on, in a few words more than fit on a card.
func _about(r: Rect2) -> void:
	var c := _picked()
	if c.is_empty():
		return
	UI.card(self, r, UI.CARD_LOW, UI.EDGE)
	var q := Rect2(r.position + Vector2(10, 10), Vector2(64, 64))
	draw_rect(q, UI.BLACK)
	var t := _drawing(c, 56.0)
	if t:
		UI.aura(self, q)
		draw_texture_rect(t, q.grow(-4.0), false)
	UI.lit(self, r.position + Vector2(86, 28), "%s%s" % [UI.titled(c["name"]), " ×%d" % c["n"] if c["n"] > 1 else ""], 17, UI.GLOW, "label", 0, r.size.x - 240)
	UI.text(self, r.position + Vector2(86, 49), "Practises %s. Takes %s." % [c.get("skill", "craft"), "a moment" if c["secs"] < 5.0 else ("a little while" if c["secs"] < 12.0 else "some time")], 14, UI.DIM)
	if making >= 0.0:
		UI.bar(self, Rect2(r.position + Vector2(86, 58), Vector2(r.size.x - 240, 16)), making / _long(), "amber")
	button("make", Rect2(r.end.x - 142, r.position.y + 12, 132, 44), _meant(c), _make.bind(c), {"emblem": "toolbox", "off": not c["can"] or making >= 0.0, "size": 16})
	var y := r.position.y + 84.0
	for n in c["need"]:
		var enough: bool = n["have"] >= n["n"]
		if y + 20.0 > r.end.y:
			break
		UI.emblem(self, Vector2(r.position.x + 20, y + 9), "tick" if enough else "warn", 14.0)
		UI.text(self, Vector2(r.position.x + 34, y + 14), "%d %s, and you have %d" % [n["n"], n["name"], n["have"]], 14, UI.TEXT if enough else Color("e8687e"), "text", 0, r.size.x - 44)
		y += 20.0


## Whose bench it is, how good it is, and how trade goes.
func _premises(r: Rect2) -> void:
	var c := _picked()
	if not c.is_empty():
		_about(r)
		return
	var q := UI.panel(self, r, "%s bench" % place["grade"])
	draw_rect(q, UI.BLACK)
	var x := q.position.x + 8.0
	var y := q.position.y + 6.0
	if place["top"]:
		UI.text(self, Vector2(x, y + 15), "There is nothing left to improve on it.", 14, UI.DIM)
	else:
		UI.text(self, Vector2(x, y + 18), "To better it:", 14, UI.DIM)
		x += 80.0
		var can := true
		for n in place["need"]:
			var enough: bool = n["have"] >= n["n"]
			can = can and enough
			var b := Rect2(x, y, 66, 28)
			UI.card(self, b, UI.CARD if enough else UI.WINE)
			var t: Texture2D = world.icon(n["id"], 0)
			if t:
				draw_texture_rect(t, Rect2(b.position + Vector2(2, 2), Vector2(24, 24)), false)
			UI.text(self, Vector2(b.position.x + 28, b.position.y + 19), "%d/%d" % [n["have"], n["n"]], 12, UI.GLOW if enough else UI.RED, "label", 0, 36)
			if b.has_point(mouse):
				_tip = n["name"]
			x += 70
		button("better", Rect2(q.end.x - 106, y - 1, 98, 30), "Improve", func():
			var e: String = world.improve_bench()
			if e != "":
				game.hud.toast(e, "warn")
			else:
				game.hud.toast("That will make better work.", "word", "toolbox")
			refresh(), {"off": not can, "size": 13, "icon": "up2"})
	if not place.has("room"):
		return
	y += 38.0
	x = q.position.x + 8.0
	UI.hair(self, Rect2(q.position.x, y - 4.0, q.size.x, 1.0), UI.FAINT)
	UI.lit(self, Vector2(x, y + 15), place["name"], 16, UI.GLOW, "label", 0, 200)
	UI.text(self, Vector2(q.end.x - 8, y + 15), "¤%.2f in the till, %d on the shelves" % [place["till"], place["stock"]], 13, UI.TEXT, "text", 2)
	var who := ", ".join(place["hands"])
	UI.text(self, Vector2(x, y + 34), who if who != "" else ("Wants a %s: ask somebody" % place["want"] if place["want"] != "" else "Nobody works here"), 14, UI.DIM, "text", 0, q.size.x - 16)
	var id: int = place["room"]
	var w := (q.size.x - 28.0) / 3.0
	y = minf(y + 44.0, q.end.y - 34.0)
	button("shelf", Rect2(x, y, w, 28), "Shelves", func(): box = place["box"]; stale(), {"size": 13, "emblem": "box"})
	button("in", Rect2(x + 6 + w, y, w, 28), "Put in 20", func(): world.till(id, 20.0); refresh(), {"size": 13, "emblem": "coin", "tip": "Flour has to be bought before bread can be sold"})
	button("out", Rect2(x + 12 + w * 2.0, y, w, 28), "Take all", func(): world.till(id, -1e9); game.sound("coin", 0.7); refresh(), {"size": 13, "emblem": "jar2"})


# ------------------------------------------------------------- somebody else's shelves

func _box(r: Rect2) -> void:
	var v := things(box)
	var cols := 7
	var px := (r.size.x - 14.0 - UI.GAP * (cols - 1)) / cols
	var n := mini(v.size(), cols * 7)
	var lines := maxi(ceili(n / float(cols)), 1)
	var h := lines * (px + UI.GAP) + 38.0
	UI.panel(self, Rect2(r.position, Vector2(r.size.x, h)), world.box_name(box))
	var at := r.position + Vector2(7, 28)
	grid(box, at, 0, n, cols, px, "me")
	for i in range(n, lines * cols):
		UI.stud(self, Rect2(at + Vector2(i % cols, i / cols) * (px + UI.GAP), Vector2(px, px)))
	var y := r.position.y + h + 10.0
	button("all", Rect2(r.position.x, y, r.size.x, 40), "Take everything", _take_all, {"emblem": "palm", "size": 16, "off": not v.any(func(s): return s is Dictionary)})
	if all:
		button("plenty", Rect2(r.position.x, y + 46, r.size.x, 34), "Everything there is", func(): page = ALL, {"emblem": "cube", "size": 14})
		y += 40.0
	if bench > 0:
		button("back", Rect2(r.position.x, y + 46, r.size.x, 36), "Back to the bench", func(): box = null; refresh(), {"icon": "back", "tone": "metal"})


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
	if g.has("named"):
		UI.text(self, Vector2(r.position.x + 10, y + 15), str(g.named).capitalize(), 14, UI.DIM, "label")
		y += 22
	for k in [["style", "Hair"], ["length", "Length"], ["volume", "Fullness"], ["part", "Parting"], ["dye", "Dye"], ["beard", "Beard"], ["makeup", "Paint"]]:
		if not g.has(k[0]):
			continue
		draw_rect(Rect2(r.position.x, y, r.size.x, 34), Color("002e24") if n % 2 == 0 else Color("00231b"))
		UI.text(self, Vector2(r.position.x + 10, y + 22), k[1], 15, UI.TEXT, "label")
		slider("g" + k[0], Rect2(r.position.x + 90, y + 2, r.size.x - 104, 30), g[k[0]], 0.0, 1.0, func(v): world.groom(k[0], v))
		y += 36
		n += 1
	button("roll", Rect2(r.position.x, y + 6, r.size.x, 38), "Something else entirely", func(): world.groom("any", randf()), {"icon": "swap"})
	y += 56
	y += UI.heading(self, Vector2(r.position.x, y), "Skins", r.size.x)
	skins("skin", Rect2(r.position.x + 2, y + 2, r.size.x - 4, r.end.y - y - 2), 1, refresh)
