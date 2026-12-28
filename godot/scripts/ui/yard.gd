extends DroidPage
## A yard. What is in the heaps and on the racks, and what is asked for it; the shelves, where whoever is still in one of the
## heads looks back; and the belt, on which whatever one brings goes the same way as everything else here. What one has oneself
## lies on the right, with what they would give for it.

const TABS := [["Parts", "part"], ["Heads", "droid"], ["The belt", "press"]]
const GLASS := Vector2(316, 316)

var lot := Vector2i.ZERO
var d := {}
var tab := 0
var pick := 0  # which head, or whoever is to go onto the belt
var them := {}  # and all there is to know of whoever that is
var said := ""
var bad := false
var _t := 0.0
var _run := 0.0  # how far the belt has gone


func begin(o: Dictionary) -> void:
	keeps = "desk"
	moves = false
	lot = o.get("lot", Vector2i.ZERO)
	tab = clampi(int(o.get("tab", o.get("page", 0))), 0, 2)
	_glass_for(GLASS)
	_look()


func _look() -> void:
	d = world.yard(lot)
	stale()
	var v: Array = d.get("heads" if tab == 1 else "with", [])
	if tab == 0 or not v.any(func(h): return int(h["id"]) == pick):
		pick = int(v[0]["id"]) if tab > 0 and not v.is_empty() else 0
	them = world.droid(pick) if pick > 0 else {}
	_sit(pick if them.get("in_sight", false) else 0, them.get("tall", 0.4))


func _process(dt: float) -> void:
	super(dt)
	_run += dt * 26.0
	_t -= dt
	if _t <= 0.0:
		_t = 0.7
		_look()


func _turn_to(i: int) -> void:
	tab = i
	said = ""
	pick = 0
	_look()


# ------------------------------------------------------------- the page

func paint() -> void:
	dim(0.35)
	var r := middle(1330, 736)
	var q := sheet(r, UI.fit(UI.cut(d.get("name", "The yard")), 15, "title", 380.0), "bin", "lamp_red" if tab == 2 else "lamp")
	r.position = q.position - Vector2(23, 24)
	tabs("t", Rect2(q.position + Vector2(0, 5), Vector2(420, 34)), TABS, tab, _turn_to)
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	if said != "":
		UI.text(self, Vector2(q.position.x + 436, q.position.y + 27), said, 15, UI.AMBER if bad else UI.GLOW, "text", 0, q.size.x - 436.0 - 186.0)
	var z := Rect2(q.position + Vector2(0, 50), q.size - Vector2(0, 50))
	match tab:
		0: _heaps(z, r)
		1: _shelves(z)
		2: _belt(z)


## What is asked for something, under it: red when that is more than one has.
func _ticket(b: Rect2, price: float, theirs := true) -> void:
	var ok: bool = not theirs or price <= d.get("coins", 0.0)
	var c := Rect2(b.position.x, b.end.y, b.size.x, 16)
	draw_rect(c, LINE if ok else Color("3a0616"))
	UI.text(self, Vector2(c.get_center().x, c.end.y - 3.5), _coins(price), 12, UI.COIN if ok else LACK, "label", 1, c.size.x)


## So many places side by side, with a price under each thing.
func _rack(id: String, r: Rect2, v: Array, cols: int, theirs: bool, fn: Callable, word: String) -> void:
	var px := (r.size.x - UI.GAP * cols - (15.0 if v.size() > cols * int(r.size.y / 60.0) else 0.0)) / cols
	var step := px + 16.0 + UI.GAP * 2.0
	var fit := maxi(int(r.size.y / step), 1)
	rows(id, r, maxi(ceili(v.size() / float(cols)), fit), step, func(line: int, b: Rect2):
		for j in cols:
			var n := line * cols + j
			var c := UI.snap(Rect2(b.position + Vector2(1.0 + j * (px + UI.GAP), 1.0), Vector2(px, px)))
			if n >= v.size():
				UI.stud(self, c)
				continue
			var s: Dictionary = v[n]
			var k := "%s/%d" % [id, n]
			UI.slot(self, c, false, warm(k) > 0.3)
			UI.stack(self, c, s, world)
			_ticket(c, s["price"], theirs)
			hot(k, Rect2(c.position, Vector2(px, px + 16.0)), fn.bind(s))
			if over == k:
				_card = [s, word])


func _heaps(r: Rect2, _whole: Rect2) -> void:
	var a := Rect2(r.position, Vector2(700, r.size.y))
	var g := UI.panel(self, a, "In the heaps and on the racks")
	draw_rect(g, UI.BLACK)
	var parts: Array = d.get("parts", [])
	if parts.is_empty():
		nothing(g, "part_leg", "Somebody has been through it already. More comes in when somebody has no more use for somebody.")
	else:
		_rack("p", g.grow_individual(-4, -4, -4, -26), parts, 9, true, _take, "Press to have it.")
		UI.text(self, Vector2(g.position.x + 6, g.end.y - 8), "%d of them. What is broken fits nobody until a works has mended it." % parts.size(), 13, UI.DIM)
	_yours(Rect2(a.end.x + 14, r.position.y, r.end.x - a.end.x - 14, r.size.y))


## What one has brought, and what they give for it.
func _yours(r: Rect2) -> void:
	var g := UI.panel(self, r, "What you have brought")
	draw_rect(g, UI.BLACK)
	var v: Array = d.get("yours", [])
	var top := para(Vector2(g.position.x + 6, g.position.y + 2), "They give %d in the hundred of what a part will be worth when it has been on somebody and come off again." % roundi(d.get("pays", 0.0) * 100.0), g.size.x - 12.0, 13, UI.DIM, 2) + 8.0
	# ---- what is chalked on the board by the gate
	var wants: PackedStringArray = d.get("wants", PackedStringArray())
	var foot := 0.0
	if not wants.is_empty():
		foot = 32.0 + wants.size() * 20.0
		var y := g.end.y - foot
		y += UI.heading(self, Vector2(g.position.x + 6, y), "Short of, this week", g.size.x - 12.0, UI.AMBER)
		for w in wants:
			UI.text(self, Vector2(g.position.x + 10, y + 10), sentence(w), 14, SUB, "text", 0, g.size.x - 20.0)
			y += 20.0
	var room := Rect2(g.position + Vector2(4, top), g.size - Vector2(8, top + foot + 4.0))
	if v.is_empty():
		nothing(room, "bag", "No loose parts in your bag.")
		return
	_rack("y", room, v, 7, false, _sell, "Press to sell it.")


func _done(word: String, noise: String, well: String) -> void:
	bad = word != ""
	said = word if bad else well
	game.sound("click" if bad else noise, 0.7)
	_look()


func _take(s: Dictionary) -> void:
	_done(world.yard_take(lot, int(s["at"])), "coin", "The %s is in your bag." % s["name"])


func _sell(s: Dictionary) -> void:
	var b: Dictionary = world.yard_sell(lot, int(s["at"]))
	_done(b["word"], "coin", "%s for the %s." % [_coins(b["coins"]), s["name"]])


# ------------------------------------------------------------- the shelves

## Every one of them is somebody. The one chosen is behind glass, alive; and all of them turn their eyes to whoever stands there.
func _shelves(r: Rect2) -> void:
	var v: Array = d.get("heads", [])
	var a := Rect2(r.position, Vector2(736, r.size.y))
	var g := UI.panel(self, a, "On the shelves")
	draw_rect(g, Color("010c0a"))
	if v.is_empty():
		nothing(g, "part_head", "The shelves are empty. The marks of where they stood are still there.")
		return
	var cols := 6
	var px := (g.size.x - 14.0) / cols
	var step := px + 26.0
	rows("h", Rect2(g.position + Vector2(6, 6), g.size - Vector2(12, 10)), ceili(v.size() / float(cols)), step, func(line: int, b: Rect2):
		# the board they stand on
		var y := b.position.y + px + 1.0
		UI.ramp(self, Rect2(b.position.x, y, b.size.x, 6), Color("5a5e6a"), Color("2c2f38"))
		draw_rect(Rect2(b.position.x, y + 6, b.size.x, 3), Color(0, 0, 0, 0.6))
		for j in cols:
			var n := line * cols + j
			if n >= v.size():
				break
			var h: Dictionary = v[n]
			var k := "h/%d" % n
			var c := Rect2(b.position + Vector2(j * px + 6.0, 4.0), Vector2(px - 12.0, px - 3.0))
			var on: bool = int(h["id"]) == pick
			if on or warm(k) > 0.2:
				UI.aura(self, c.grow(8.0), Color(UI.CYAN, 0.5 if on else 0.3))
			var t := ArmsCard._dry(world.part_picture(h["lump"], roundi(c.size.x * UI.k), roundi(c.size.y * UI.k)))
			if t:
				# (whoever is off is only a shape there)
				draw_texture_rect(t, c, false, Color.WHITE if h["on"] else Color(0.45, 0.48, 0.55))
			UI.text(self, Vector2(c.get_center().x, y + 23.0), h["called"], 13, (UI.TEXT if h["on"] else UI.DIM) if not on else UI.GLOW, "label", 1, px - 6.0)
			hot(k, Rect2(c.position, Vector2(c.size.x, px + 22.0)), _pick.bind(int(h["id"])))
			if over == k:
				_tip = "%s, a %s. %s" % [h["called"], h["sort"], _coins(h["price"])])
	var one := v.filter(func(h): return int(h["id"]) == pick)
	if not one.is_empty():
		_one(Rect2(a.end.x + 14, r.position.y, r.end.x - a.end.x - 14, r.size.y), one[0], false)


func _pick(id: int) -> void:
	pick = id
	said = ""
	_look()


## Whoever has been chosen: a face, a few words of their own, and what can be done about it.
func _one(r: Rect2, h: Dictionary, belt: bool) -> void:
	var f := UI.snap(Rect2(r.position + Vector2((r.size.x - GLASS.x) * 0.5, 0), GLASS))
	_behind_glass(f, "")
	if not _there:
		# (too far off for the glass: then as it was when it was written down)
		DroidCard.picture(self, f.grow(-50.0), h, world, 0.9)
	var y := f.end.y + 8.0
	UI.lit(self, Vector2(r.position.x + 2, y + 18), h["called"], 19, UI.GLOW if h["on"] else Color("d8a8b0"), "head", 0, r.size.x - 4.0)
	y += 26.0
	y += para(Vector2(r.position.x + 2, y - 4), sentence(h["body"]) + ".", r.size.x - 4.0, 14, SUB, 2) + 4.0
	var b := UI.snap(Rect2(r.position.x, y, r.size.x, 70))
	draw_rect(b, Color("001a22") if h["on"] else LINE_DEAD)
	UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.CYAN if h["on"] else UI.FAINT)
	var v := UI.flow("\"%s\"" % h["say"] if h["say"] != "" else "There is nobody in to ask.", 15, b.size.x - 26.0).slice(0, 3)
	for i in v.size():
		UI.text(self, Vector2(b.position.x + 14, b.get_center().y + 5.0 + (i - (v.size() - 1) * 0.5) * 20.0), v[i], 15, UI.CYAN if h["on"] else UI.DIM)
	var id := int(h["id"])
	var w := (r.size.x - 8.0) * 0.5
	var foot := r.end.y - 48.0
	# ---- how long it can go on being awake there, and how it bears that
	y = b.end.y + 8.0
	if int(them.get("id", 0)) == id and y + 87.0 < foot - 44.0:
		var c: float = them["charge"]
		_meter(Rect2(r.position.x, y, r.size.x, 29), 0, "energy%d" % clampi(ceili(c * 3.0), 0, 3), "Cell", c, UI.tone(c), "empty" if c <= 0.0 else ("about %s left" % long(them["lasts"]) if them["on"] else "switched off"))
		_meter(Rect2(r.position.x, y + 29, r.size.x, 29), 1, "part", "Whole", them["health"], UI.tone(them["health"]), them["grade_name"])
		_meter(Rect2(r.position.x, y + 58, r.size.x, 29), 2, "uneasy" if them["dread"] > 0.3 else "comfort", "Bears it", 1.0 - them["dread"], UI.tone(1.0 - them["dread"]), them["bears"])
	button("ask", Rect2(r.position.x, foot - 42, w, 36), "Talk", func(): game.open("meet", {"id": id, "talk": true}), {"emblem": "talk", "size": 15, "off": not h["on"]})
	button("over", Rect2(r.position.x + w + 8.0, foot - 42, w, 36), "Look it over", func(): game.open("droid", {"id": id}), {"emblem": "lens", "size": 15})
	if belt:
		_twice_over("belt", Rect2(r.position.x, foot, r.size.x, 46), "Onto the belt, for %s" % _coins(h["price"]), "That is the end of %s" % h["given"], _end_of.bind(id, String(h["called"])), {"emblem": "press", "tone": "red", "size": 17})
	else:
		var short: bool = h["price"] > d.get("coins", 0.0)
		button("buy", Rect2(r.position.x, foot, r.size.x, 46), "Take %s away, %s" % [h["given"], _coins(h["price"])], _buy.bind(id), {"emblem": "coin", "tone": "amber", "size": 17, "off": short, "tip": "You have not got that" if short else ""})


func _buy(id: int) -> void:
	var b: Dictionary = world.showroom_buy(lot, {"id": id})
	if b.get("word", "") != "":
		_done(b["word"], "", "")
		return
	game.sound("coin", 0.9)
	var who: Dictionary = world.droid(id)
	# (off the shelf, and into one's hands, if one has them free)
	var up: String = world.droid_lift(id) if who.get("portable", false) else "."
	game.hud.toast("%s is yours%s." % [who.get("name", "It"), ", and in your hands" if up == "" else ""], "gift", "droid")
	close()


# ------------------------------------------------------------- the belt

## Where everything here goes in the end. Whoever is on it is awake, if nobody has switched them off.
func _belt(r: Rect2) -> void:
	var v: Array = d.get("with", [])
	var a := Rect2(r.position, Vector2(736, r.size.y))
	var g := UI.panel(self, a, "The belt")
	draw_rect(g, UI.BLACK)
	# it runs, whether there is anything on it or not
	var y := g.end.y - 128.0
	UI.ramp(self, Rect2(g.position.x, y, g.size.x, 34), Color("30333c"), Color("16181e"))
	var x := g.position.x + fposmod(_run, 34.0) - 34.0
	while x < g.end.x:
		if x > g.position.x:
			draw_line(Vector2(x, y + 1), Vector2(minf(x + 10.0, g.end.x), y + 33), Color("4a4e5a"), 2.0)
		x += 34.0
	for i in 9:
		draw_circle(Vector2(g.position.x + 40.0 + i * (g.size.x - 80.0) / 8.0, y + 46.0), 10.0, Color("24262e"))
	# what lies on it: whatever was brought in this morning, on its way
	var parts: Array = d.get("parts", [])
	for i in mini(parts.size(), 7):
		var at := fposmod(_run + i * 104.0, 730.0) - 60.0
		if at > g.size.x - 128.0 or at < 0.0:
			continue
		var t := ArmsCard._dry(world.part_picture(parts[i]["lump"], roundi(96 * UI.k), roundi(60 * UI.k)))
		if t:
			draw_texture_rect(t, Rect2(g.position.x + at, y - 56.0, 96, 60), false)
	_jaws(Rect2(g.end.x - 116.0, y - 150.0, 104.0, 196.0))
	para(Vector2(g.position.x + 14, g.position.y + 8), "Whatever goes onto it comes out at the other end by the kilo. They pay %d in the hundred of what it was worth." % roundi(d.get("pays", 0.0) * 100.0), g.size.x - 28.0, 15, SUB, 3)
	para(Vector2(g.position.x + 14, g.end.y - 62), "The shelves face this way. Nobody has ever said why.", g.size.x - 28.0, 14, UI.DIM, 2)
	# whoever is with one
	var top := g.position.y + 70.0
	if v.is_empty():
		nothing(Rect2(g.position.x, top, g.size.x - 130.0, y - top - 60.0), "people", "Nobody who is yours to put on it.")
		return
	for i in mini(v.size(), 5):
		var h: Dictionary = v[i]
		var k := "w%d" % i
		var b := Rect2(g.position.x + 14.0, top + i * 52.0, g.size.x - 190.0, 48)
		var on: bool = int(h["id"]) == pick
		draw_rect(b, Color("4a0a1c") if on else (Color("33222a") if warm(k) > 0.3 else Color("20151b")))
		UI.stack(self, Rect2(b.position + Vector2(4, 4), Vector2(40, 40)), h, world)
		UI.text(self, b.position + Vector2(54, 20), h["called"], 16, Color("ffc2cc"), "label", 0, b.size.x - 160.0)
		UI.text(self, b.position + Vector2(54, 39), sentence(h["body"]) + ("" if h["on"] else ", switched off"), 13, Color("c88a98"), "text", 0, b.size.x - 160.0)
		UI.text(self, Vector2(b.end.x - 10, b.get_center().y + 5), _coins(h["price"]), 15, UI.COIN, "label", 2)
		hot(k, b, _pick.bind(int(h["id"])))
	var one := v.filter(func(h): return int(h["id"]) == pick)
	if not one.is_empty():
		_one(Rect2(a.end.x + 14, r.position.y, r.end.x - a.end.x - 14, r.size.y), one[0], true)


## What stands at the end of it, and does not stand still: steel above and steel below, and the light of the furnace between.
func _jaws(r: Rect2) -> void:
	var bite := pow(absf(sin(age * 1.9)), 0.6)
	var gap := 10.0 + 58.0 * bite
	var mid := r.end.y - 66.0
	draw_rect(r, Color("0a0406"))
	UI.halo(self, Rect2(r.position.x + 8.0, mid - gap * 0.5 - 6.0, r.size.x - 16.0, gap + 12.0), Color(1.0, 0.28, 0.12, 0.10 + 0.10 * bite), 10)
	UI.ramp(self, Rect2(r.position.x + 6.0, mid - gap * 0.5, r.size.x - 12.0, gap), Color("5a1408"), Color("a83a14"))
	var w := (r.size.x - 8.0) / 5.0
	for side: float in [-1.0, 1.0]:
		var edge := mid + side * gap * 0.5
		var far := r.position.y if side < 0.0 else r.end.y
		var b := Rect2(r.position.x + 4.0, minf(edge, far), r.size.x - 8.0, absf(far - edge))
		UI.ramp(self, b, Color("6c7078") if side < 0.0 else Color("4a4d56"), Color("3a3d45") if side < 0.0 else Color("24262c"))
		for i in 5:
			var x := b.position.x + i * w
			var tooth := PackedVector2Array([Vector2(x, edge), Vector2(x + w * 0.5, edge - side * 17.0), Vector2(x + w, edge)])
			draw_colored_polygon(tooth, Color("7c808a") if side < 0.0 else Color("565a64"))
			draw_polyline(PackedVector2Array([tooth[0], tooth[1]]), Color("b4b8c2"), 1.2, true)
		# (the stripes that say: not your hand)
		var s := Rect2(b.position.x, edge + side * 14.0 - (7.0 if side > 0.0 else 0.0), b.size.x, 7.0)
		draw_rect(s, Color("1a1408"))
		var k := s.position.x + 2.0
		while k < s.end.x - 8.0:
			draw_colored_polygon(PackedVector2Array([Vector2(k, s.end.y), Vector2(k + 5.0, s.position.y), Vector2(k + 11.0, s.position.y), Vector2(k + 6.0, s.end.y)]), Color("c8961e"))
			k += 14.0
	UI.frame(self, r, Color("05060a"), 2.0)


func _end_of(id: int, name: String) -> void:
	var b: Dictionary = world.yard_belt(lot, id)
	_done(b["word"], "crunch", "%s. That was %s." % [_coins(b["coins"]), name])
