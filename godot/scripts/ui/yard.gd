extends DroidPage
## A yard. What is in the heaps and on the racks, and what is asked for it; the shelves, where whoever is still in one of the
## heads looks back; the rail behind the counter, with those on it whom somebody has thought worth more as they are; and the form at the other
## counter, on which one ticks what is to become of whoever one has brought. What one has oneself lies on the right, with what they would give for it.

const TABS := [["Parts", "part"], ["Heads", "droid"], ["On the rail", "people"], ["Hand in", "press"]]
## What can be ticked, as the counter has it (`yard_hand_in`), what it says on the form, and what is printed under that, smaller.
const WISHES := [
	["", "No instructions", "The yard decides. It has a lamp for that."],
	["whole", "Whole", "Put it on the rail behind the counter. Somebody may want it."],
	["apart", "To pieces", "Limbs to the cloakroom, the head to the others."],
	["remade", "To pieces, and something else under the head", "Whatever is there. It will not be asked what it would like."],
	["box", "The box", "As large as a stool. It is not switched off for that."],
	["hammer", "The hammer", "Flat. They stack better."],
	["jaw", "All the way down", "There is nothing left to sign for."],
]
const GLASS := Vector2(316, 316)

var lot := Vector2i.ZERO
var d := {}
var tab := 0
var pick := 0  # which head, or whoever is to go onto the belt
var them := {}  # and all there is to know of whoever that is
var said := ""
var bad := false
var _t := 0.0
var _run := 0.0  # how far the rail has gone
var _rail := []  # who hangs on it
var _wish := 0  # what has been ticked
var _signed := ""  # and whom one has just signed for
var _signed_t := 0.0


func begin(o: Dictionary) -> void:
	keeps = "desk"
	moves = false
	lot = o.get("lot", Vector2i.ZERO)
	tab = clampi(int(o.get("tab", o.get("page", 0))), 0, 3)
	_glass_for(GLASS)
	_look()


func _look() -> void:
	d = world.yard(lot)
	_rail = world.yard_whole(lot) if tab == 2 else []
	stale()
	var v: Array = _rail if tab == 2 else d.get("heads" if tab == 1 else "with", [])
	if tab == 0 or not v.any(func(h): return int(h["id"]) == pick):
		pick = int(v[0]["id"]) if tab > 0 and not v.is_empty() else 0
	them = world.droid(pick) if pick > 0 else {}
	_sit(pick if them.get("in_sight", false) else 0, them.get("tall", 0.4))


func _process(dt: float) -> void:
	super(dt)
	_run += dt * 20.0
	_signed_t -= dt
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
	var q := sheet(r, UI.fit(UI.cut(d.get("name", "The yard")), 15, "title", 380.0), "bin", "lamp_red" if tab == 3 else "lamp")
	r.position = q.position - Vector2(23, 24)
	tabs("t", Rect2(q.position + Vector2(0, 5), Vector2(540, 34)), TABS, tab, _turn_to)
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	if said != "":
		UI.text(self, Vector2(q.position.x + 556, q.position.y + 27), said, 15, UI.AMBER if bad else UI.GLOW, "text", 0, q.size.x - 556.0 - 186.0)
	var z := Rect2(q.position + Vector2(0, 50), q.size - Vector2(0, 50))
	match tab:
		0: _heaps(z, r)
		1: _shelves(z)
		2: _on_the_rail(z)
		3: _form(z)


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
		_twice_over("belt", Rect2(r.position.x, foot, r.size.x, 46), "Sign, for %s" % _coins(h["price"]), "Yes. That is %s" % h["given"], _hands_in.bind(id, String(h["given"])), {"emblem": "pen" if BloomArt.has_emblem("pen") else "press", "tone": "red", "size": 17})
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


# ------------------------------------------------------------- the rail behind the counter

## They hang there by the neck, switched on, and go round. Somebody has thought that they are worth more as they are.
func _on_the_rail(r: Rect2) -> void:
	var a := Rect2(r.position, Vector2(736, r.size.y))
	var g := UI.panel(self, a, "On the rail")
	draw_rect(g, Color("0a0907"))
	# the rail itself, along the top, and what the chain does
	UI.ramp(self, Rect2(g.position.x, g.position.y + 12, g.size.x, 9), Color("7a7e8a"), Color("3a3d47"))
	var x := g.position.x + fposmod(_run, 26.0)
	while x < g.end.x - 6.0:
		draw_rect(Rect2(x, g.position.y + 14, 9, 4), Color("a8acb8"))
		x += 26.0
	if _rail.is_empty():
		nothing(Rect2(g.position + Vector2(0, 30), g.size - Vector2(0, 30)), "people", "Nobody hangs there today. The yokes go round empty.")
		return
	var step := 78.0
	rows("w", Rect2(g.position + Vector2(6, 30), g.size - Vector2(12, 34)), _rail.size(), step, func(n: int, b: Rect2):
		var h: Dictionary = _rail[n]
		var k := "w/%d" % n
		var on: bool = int(h["id"]) == pick
		b = UI.snap(Rect2(b.position, b.size - Vector2(0, 5)))
		draw_rect(b, Color("0f3a2d") if on else (Color("15241e") if warm(k) > 0.3 else Color("0d1613")))
		UI.frame(self, b, UI.GLOW if on else Color("23443a"), 1.0)
		# the hook it hangs by
		draw_line(Vector2(b.position.x + 40, b.position.y - 5), Vector2(b.position.x + 40, b.position.y + 6), Color("8a8e9a"), 2.0)
		UI.stack(self, Rect2(b.position + Vector2(8, 5), Vector2(64, 64)), h, world)
		UI.text(self, b.position + Vector2(86, 25), h["called"], 18, UI.GLOW if h["on"] else UI.DIM, "head", 0, b.size.x - 220.0)
		UI.text(self, b.position + Vector2(86, 45), sentence(h["body"]), 14, SUB, "text", 0, b.size.x - 220.0)
		UI.text(self, b.position + Vector2(86, 63), "\"%s\"" % h["say"] if h["say"] != "" else "It hangs still.", 13, UI.CYAN if h["on"] else UI.FAINT, "text", 0, b.size.x - 220.0)
		UI.text(self, Vector2(b.end.x - 14, b.get_center().y + 6), _coins(h["price"]), 19, UI.COIN if h["price"] <= d.get("coins", 0.0) else LACK, "label", 2)
		hot(k, b, _pick.bind(int(h["id"]))))
	var one := _rail.filter(func(h): return int(h["id"]) == pick)
	if not one.is_empty():
		_one(Rect2(a.end.x + 14, r.position.y, r.end.x - a.end.x - 14, r.size.y), one[0], false)


# ------------------------------------------------------------- the form

## One sheet of paper to each. It asks for a name, and has a box for what is to become of them, and it is all quite clearly printed.
func _form(r: Rect2) -> void:
	var v: Array = d.get("with", [])
	var a := Rect2(r.position, Vector2(736, r.size.y))
	var g := UI.panel(self, a, "Intake")
	draw_rect(g, Color("15120d"))
	# ---- whoever is with one
	var side := Rect2(g.position + Vector2(8, 8), Vector2(212, g.size.y - 16))
	UI.text(self, side.position + Vector2(2, 14), "You have brought", 13, UI.AMBER, "label")
	if v.is_empty():
		para(side.position + Vector2(2, 26), "Nobody who is yours to bring.", side.size.x, 14, UI.DIM, 3)
	for i in mini(v.size(), 8):
		var h: Dictionary = v[i]
		var k := "w%d" % i
		var b := UI.snap(Rect2(side.position.x, side.position.y + 24.0 + i * 58.0, side.size.x, 53))
		var on: bool = int(h["id"]) == pick
		draw_rect(b, Color("4a0a1c") if on else (Color("33222a") if warm(k) > 0.3 else Color("20151b")))
		UI.stack(self, Rect2(b.position + Vector2(5, 6), Vector2(41, 41)), h, world)
		UI.text(self, b.position + Vector2(54, 21), h["given"], 16, Color("ffc2cc"), "label", 0, b.size.x - 60.0)
		UI.text(self, b.position + Vector2(54, 40), _coins(h["price"]) + ("" if h["on"] else ", dark"), 13, UI.COIN, "label", 0, b.size.x - 60.0)
		hot(k, b, _pick.bind(int(h["id"])))
	# ---- the paper
	var p := UI.snap(Rect2(side.end.x + 14, g.position.y + 10, g.end.x - side.end.x - 24, g.size.y - 20))
	UI.ramp(self, p, Color("e9e2cc"), Color("d8cfb4"))
	UI.frame(self, p, Color("8a7f62"), 1.0)
	var ink := Color("2a2418")
	var faint := Color("7a6f55")
	UI.text(self, p.position + Vector2(20, 34), "FORM 9. RECEIPT OF THAT WHICH THINKS", 17, ink, "head", 0, p.size.x - 40.0)
	UI.hair(self, Rect2(p.position + Vector2(20, 42), Vector2(p.size.x - 40, 1.5)), ink)
	var one := v.filter(func(h): return int(h["id"]) == pick)
	var name: String = one[0]["called"] if not one.is_empty() else ""
	UI.text(self, p.position + Vector2(20, 66), "Answers to", 13, faint, "text")
	UI.hair(self, Rect2(p.position + Vector2(100, 69), Vector2(p.size.x - 120, 1)), faint)
	UI.text(self, p.position + Vector2(106, 65), name, 17, Color("23307a"), "head", 0, p.size.x - 130.0)
	UI.text(self, p.position + Vector2(20, 90), "What there is", 13, faint, "text")
	UI.hair(self, Rect2(p.position + Vector2(100, 93), Vector2(p.size.x - 120, 1)), faint)
	UI.text(self, p.position + Vector2(106, 89), sentence(one[0]["body"]) if not one.is_empty() else "", 14, Color("23307a"), "text", 0, p.size.x - 130.0)
	UI.text(self, p.position + Vector2(20, 118), "What is to become of it. Tick one.", 14, ink, "label")
	var y := p.position.y + 128.0
	for i in WISHES.size():
		var b := UI.snap(Rect2(p.position.x + 16, y, p.size.x - 32, 45))
		var k := "f%d" % i
		if warm(k) > 0.05:
			draw_rect(b, Color(0.35, 0.28, 0.1, 0.12 * warm(k)))
		var c := Rect2(b.position + Vector2(4, 7), Vector2(18, 18))
		UI.frame(self, c, ink, 1.6)
		if i == _wish:
			draw_line(c.position + Vector2(3, 9), c.position + Vector2(8, 15), Color("23307a"), 2.6, true)
			draw_line(c.position + Vector2(8, 15), c.position + Vector2(19, -3), Color("23307a"), 2.6, true)
		UI.text(self, b.position + Vector2(34, 21), WISHES[i][1], 16, ink, "label", 0, b.size.x - 40.0)
		UI.text(self, b.position + Vector2(34, 38), WISHES[i][2], 13, faint, "text", 0, b.size.x - 40.0)
		hot(k, b, func():
			_wish = i
			game.sound("tick", 0.5))
		y += 46.0
	y += 6.0
	UI.text(self, Vector2(p.position.x + 20, y + 14), "It has been told: ", 13, faint, "text")
	UI.text(self, Vector2(p.position.x + 126, y + 14), "yes" if not one.is_empty() and one[0]["on"] else "", 14, Color("23307a"), "head")
	UI.text(self, Vector2(p.position.x + 196, y + 14), "Nobody has ever left that empty. Nobody has ever been asked about it.", 12, faint, "text", 0, p.size.x - 216.0)
	# what has just been signed: a stamp across it, a little crooked, that dries
	if _signed_t > 0.0:
		var t := clampf((3.0 - _signed_t) / 0.16, 0.0, 1.0)
		var at := p.position + p.size * Vector2(0.62, 0.80)
		draw_set_transform(at, -0.16, Vector2.ONE * lerpf(1.9, 1.0, t))
		var red := Color(0.75, 0.08, 0.10, clampf(_signed_t, 0.0, 0.85) * t)
		UI.frame(self, Rect2(-118, -30, 236, 60), red, 4.0)
		UI.text(self, Vector2(0, 12), "RECEIVED", 34, red, "head", 1)
		draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	if not one.is_empty():
		_one(Rect2(a.end.x + 14, r.position.y, r.end.x - a.end.x - 14, r.size.y), one[0], true)


func _hands_in(id: int, name: String) -> void:
	var b: Dictionary = world.yard_hand_in(lot, id, WISHES[_wish][0])
	bad = b["word"] != ""
	said = b["word"] if bad else "%s. %s goes with somebody through the door with the strips." % [_coins(b["coins"]), name]
	game.sound("click" if bad else "stamp", 0.9)
	if not bad:
		_signed = name
		_signed_t = 3.0
	_look()
