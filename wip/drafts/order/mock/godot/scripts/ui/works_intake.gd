extends "res://scripts/ui/works_page.gd"
## The counter with the scales. On the left whoever one has with one, and what they come to; in the middle the form, which has five points and is in triplicate; on the right what
## is asked for what, and on a nail the halves of tickets that one has kept.
##
## The form is not a list of keys. One puts one's mark in the squares, with the pen that is on a chain, and signs at the foot of it. Then it is stamped. Mercy is on the price list,
## between a day more and not being shown to anybody, and costs two coins.

const FACE := Vector2(132, 132)
const HOW := [["sell", "For money"], ["trade", "Against a new one"], ["keep", "To be kept for me"], ["leave", "Left here. No name, no money"]]
const MAKE := ["make", "Made into something for me"]  # and in a great works, where nobody is kept, that stands in the place of it: for this the green sheet is laid over the form
const LEFT := 286.0
const RIGHT := 326.0
const READS := 5.0  # so long the form lies there with the stamp on it, seconds

var who := 0  # who is to be given up; and if it is a thing, its place in the bag
var slot := -1
var how := "sell"
var new_ := 0
var why := "none"
var days := 7
var ticks := {"off": false, "days": false, "unseen": false, "whole": false}
var _kg := 0.0
var _done := {}  # what has just been signed: the number on it, and how long ago
var _age := 0.0
var _swing := 0.0


func begin(o: Dictionary) -> void:
	keeps = "bag"
	lot = o.get("lot", Vector2i.ZERO)
	who = int(o.get("id", 0))
	how = String(o.get("how", "sell"))
	_glass_for(FACE)
	_close = true
	_look()
	if how == "keep" and d.get("makes", false):
		how = "sell"


func _look() -> void:
	d = world.works_intake(lot)
	house = int(d.get("house", 0))
	var v: Array = d.get("with", [])
	# (as long as what has just been signed lies there nobody takes up the next one)
	if _it().is_empty() and not v.is_empty() and (_done.is_empty() or _age > READS):
		_choose(v[0])
	var q := _it()
	_sit(who if q.get("in_sight", false) else 0, float(q.get("tall", 1.65)))
	var n: Array = d.get("newer", [])
	if not n.any(func(x): return int(x["id"]) == new_):
		new_ = int(n[0]["id"]) if not n.is_empty() else 0


## Whoever or whatever is on the form.
func _it() -> Dictionary:
	for q: Dictionary in d.get("with", []):
		if who > 0 and int(q["id"]) == who or who <= 0 and slot >= 0 and int(q["slot"]) == slot:
			return q
	return {}


## And as long as the stamp on it is wet, whoever that was.
func _on_it() -> Dictionary:
	return _done.get("it", _it())


func _choose(q: Dictionary) -> void:
	who = int(q["id"])
	slot = int(q["slot"]) if who <= 0 else -1
	_done = {}
	if who <= 0 and how in ["trade", "keep"]:
		how = "sell"


func _newer() -> Dictionary:
	for q: Dictionary in d.get("newer", []):
		if int(q["id"]) == new_:
			return q
	return {}


## What is ticked comes to.
func _ticked() -> float:
	if who <= 0:
		return 0.0
	var n := 0.0
	for b: Dictionary in d.get("board", []):
		var id: String = b["id"]
		if id == "keep":
			n += float(b["coins"]) * days if how == "keep" else 0.0
		elif ticks.get(id, false) and not (id == "whole" and how == "keep"):
			n += float(b["coins"])
	return n


## What one goes home with, or has to leave there: below nought.
func _comes_to() -> float:
	var q := _it()
	if q.is_empty():
		return 0.0
	var n: float = q["pays"] if how in ["sell", "trade"] else 0.0
	return n - _ticked() - (float(_newer().get("price", 0.0)) if how == "trade" else 0.0)


func _process(dt: float) -> void:
	super(dt)
	_age += dt
	# (the needle is a little too quick, and then a little too slow)
	var on: Dictionary = d.get("scales", {})
	var to := float(on.get("kg", _it().get("kg", 0.0)))
	_swing += (to - _kg) * dt * 34.0 - _swing * dt * 4.6
	_kg = maxf(_kg + _swing * dt, 0.0)


func paint() -> void:
	dim(0.35)
	var r := middle(1240, 724)
	var q := sheet(r, UI.fit(UI.cut(d.get("name", "The Intake")), 15, "title", 420.0), "letter", "lamp")
	if d.is_empty():
		nothing(q, "door", "There is no works here.")
		return
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	button("tally", Rect2(q.end.x - 374, q.position.y + 3, 194, 36), "The counting-house", func(): _on_to("works_tally"), {"emblem": "atlas", "size": 14, "tip": "Somebody is looked for there, and found; or it is found what has become of them"})
	button("store", Rect2(q.end.x - 520, q.position.y + 3, 136, 36), "The Store", func(): _on_to("works_store"), {"emblem": "knapsack", "size": 14})
	var makes: bool = d.get("makes", false)
	if makes:
		button("pickup", Rect2(q.end.x - 650, q.position.y + 3, 120, 36), "Pickup", func(): _on_to("works_pickup"), {"emblem": "doorway", "size": 14, "tip": "Whatever has been ordered is handed out there, by the street"})
	var hall: Array = d.get("hall", [])
	UI.text(self, Vector2(q.position.x + 2, q.position.y + 27), "In the hall, waiting to be called: %s" % ", ".join(hall.slice(0, 4).map(func(h): return h["name"])) if not hall.is_empty() else "The next, please", 15, SUB, "text", 0, q.size.x - (670.0 if makes else 540.0))
	var b := Rect2(q.position + Vector2(-6, 46), q.size - Vector2(-12, 50))
	Iron.slab(self, b, house)
	b = b.grow(-14.0)
	_with(Rect2(b.position, Vector2(LEFT, b.size.y)))
	_form(Rect2(b.position.x + LEFT + 18.0, b.position.y, b.size.x - LEFT - RIGHT - 36.0, b.size.y))
	_dues(Rect2(b.end.x - RIGHT, b.position.y, RIGHT, b.size.y))


func _on_to(page: String, more := {}) -> void:
	var o := {"lot": lot}
	o.merge(more)
	game.shut(self)
	game.open(page, o)


# ------------------------------------------------------------- the scales

func _with(r: Rect2) -> void:
	var q := _it()
	var f := UI.snap(Rect2(r.position + Vector2(3, 3), FACE))
	Iron.well(self, f, house)
	if q.is_empty():
		UI.ramp(self, f, Color("0b0f12"), Color("050607"))
		UI.icon(self, f.get_center(), "hook", 46.0, Color(UI.DIM, 0.35))
	elif who > 0 and q["in_sight"]:
		_behind_glass(f, "")
	else:
		UI.ramp(self, f, Color("11161a"), Color("07090a"))
		if q.has("part"):
			DroidCard.picture(self, f.grow(-10.0), q, world, 1.0 if q["on"] or who <= 0 else 0.5)
		elif q.has("thing"):
			UI.stack(self, f.grow(-26.0), q["thing"], world)
	var c := Vector2(r.end.x - 70.0, r.position.y + 74.0)
	Iron.clock(self, c, 60.0, _kg, 250.0 if _kg < 236.0 else 1000.0, house)
	var y := f.end.y + 10.0
	var on: Dictionary = d.get("scales", {})
	Iron.wheels(self, Vector2(r.position.x + 3, y), _kg, 4, 22.0, house)
	UI.emboss(self, Vector2(r.position.x + 74, y + 19), "kg", 14, 0, -1.0, _iron()["edge"].lightened(0.2), "label")
	UI.over(self, Vector2(r.position.x + 98, y + 18), ("On the scales: %s" % on["name"]) if not on.is_empty() else ("%s stands on them" % q["name"] if who > 0 and not q.is_empty() else ("On the counter" if not q.is_empty() else "Nobody stands on them")), 14, UI.TEXT, "text", 0, r.size.x - 100.0)
	y += 34.0
	# ---- what one has with one
	var v: Array = d.get("with", [])
	var g := UI.panel(self, Rect2(r.position.x, y, r.size.x, r.end.y - y), "With you")
	if v.is_empty():
		nothing(g, "part_head", "There is nobody with you who was made, and nothing in your bag that they would take.")
		return
	rows("with", g.grow(-2.0), v.size(), 56.0, func(i: int, b: Rect2):
		var h: Dictionary = v[i]
		var k := "with%d" % i
		var mine: bool = int(h["id"]) == who and who > 0 or who <= 0 and int(h["id"]) <= 0 and int(h["slot"]) == slot
		var l := _line(b, h["why"] == "", warm(k) > 0.3 or mine)
		if mine:
			draw_rect(Rect2(l.position, Vector2(3, l.size.y)), UI.AMBER)
		var e := _cell(l)
		if h.has("part"):
			DroidCard.picture(self, e.grow(-2.0), h, world, 1.0 if h["on"] or int(h["id"]) <= 0 else 0.5)
		elif h.has("thing"):
			UI.stack(self, e.grow(-3.0), h["thing"], world)
		var x := e.end.x + 9.0
		UI.text(self, Vector2(x, l.position.y + 21), h["name"], 15, NAME, "label", 0, l.end.x - x - 62.0)
		UI.text(self, Vector2(x, l.position.y + 40), h["why"] if h["why"] != "" else sentence(h["state"]), 13, LACK if h["why"] != "" else SUB, "text", 0, l.end.x - x - 8.0)
		UI.text(self, Vector2(l.end.x - 8.0, l.position.y + 21), _coins(h["pays"]), 14, UI.AMBER, "label", 2)
		hot(k, l, func(): _choose(h); _look(); game.sound("tick", 0.4), h["note"]))


# ------------------------------------------------------------- the form

func _form(r: Rect2) -> void:
	var m := _iron()
	Iron.sheet(self, r, house, 2)
	var x := r.position.x + 26.0
	var w := r.size.x - 52.0
	var ink: Color = m["print"]
	var y := r.position.y + 30.0
	UI.text(self, Vector2(x, y), "FORM 1", 21, ink, "title")
	UI.text(self, Vector2(r.end.x - 26.0, y), "in triplicate", 13, Color(ink, 0.75), "text", 2)
	y += 17.0
	UI.text(self, Vector2(x, y), "To be filled in by whoever has brought them. Whoever it is about signs nothing.", 13, Color(ink, 0.8), "text", 0, w)
	y += 10.0
	UI.hair(self, Rect2(x, y, w, 1.6), Color(ink, 0.7))
	var q := _on_it()
	# ---- 1: who
	y = _point(x, y, w, 1, "What is given up")
	UI.text(self, Vector2(x + 26, y + 19), q.get("name", ""), 23, PEN, "hand", 0, w - 30.0)
	if not q.is_empty():
		UI.text(self, Vector2(r.end.x - 26.0, y + 19), sentence(q["state"]), 16, Color(PEN, 0.85), "hand", 2, w * 0.55)
	UI.hair(self, Rect2(x + 26, y + 25, w - 26, 1.0), Color(ink, 0.45))
	y += 36.0
	# ---- 2: how
	y = _point(x, y, w, 2, "How")
	var hows := HOW.map(func(h): return MAKE if h[0] == "keep" else h) if d.get("makes", false) else HOW
	for i in 4:
		var id: String = hows[i][0]
		var not_ := _not_so(id)
		var b := Rect2(x + 26 + (i % 2) * (w - 26) * 0.5, y + 6 + (i / 2) * 27, (w - 26) * 0.5 - 6.0, 23)
		_mark("how" + id, b, hows[i][1], how == id, (func(): how = id; _done = {}; game.sound("page", 0.25)) if id != "make" else _green_sheet, not_)
	y += 66.0
	# (so many days)
	if how == "keep":
		UI.text(self, Vector2(x + 26 + w * 0.02, y + 13), "For so many days, and a fortnight at the longest:", 14, ink, "text")
		var c := Vector2(r.end.x - 116.0, y - 3.0)
		knob("fewer", c + Vector2(-20, 13), 11.0, "minus", func(): days = maxi(days - 1, 1); game.sound("tick", 0.4))
		Iron.wheels(self, c, days, 2, 19.0, house)
		knob("more", c + Vector2(50, 13), 11.0, "plus", func(): days = mini(days + 1, 14); game.sound("tick", 0.4))
	y += 25.0
	# ---- 3: what is ticked
	y = _point(x, y, w, 3, "On request, and against payment")
	var k := 0
	for t: Dictionary in d.get("board", []):
		var id: String = t["id"]
		if id == "keep":
			continue
		var not_ := "That is only asked about somebody." if who <= 0 else ("Whoever is kept is not sold." if id == "whole" and how == "keep" else "")
		var b := Rect2(x + 26, y + 5 + k * 23, w - 26, 22)
		# (dots from the one to the other, so that nobody says that they had not seen it)
		_mark("tick" + id, b, t["name"], ticks.get(id, false) and (not_ == "" or not _done.is_empty()), func(): ticks[id] = not ticks.get(id, false); _done = {}; game.sound("page", 0.25), not_, _flat(t["coins"]), true)
		k += 1
	y += 6.0 + k * 23.0 + 8.0
	# ---- 4: why
	y = _point(x, y, w, 4, "Reasons")
	var all: Array = d.get("reasons", [])
	var bx := x + 26.0
	var by := y + 5.0
	for t: Dictionary in all:
		var wide := UI.width(sentence(t["text"]), 14) + 34.0
		if bx + wide > x + w + 4.0:
			bx = x + 26.0
			by += 25.0
		var id: String = t["id"]
		_mark("why" + id, Rect2(bx, by, wide, 21), sentence(t["text"]), why == id, func(): why = id; _done = {}; game.sound("page", 0.25), "" if who > 0 and how != "leave" else "Nobody asks.")
		bx += wide + 6.0
	y = by + 32.0
	# ---- 5: and signed
	_sign(Rect2(x, y, w, r.end.y - y - 14.0), q)


## For whoever wants something made of them there is a sheet of its own.
func _green_sheet() -> void:
	game.sound("page", 0.5)
	_on_to("works_order", {"id": who, "slot": slot})


## Why it cannot be done in that way.
func _not_so(id: String) -> String:
	var q := _it()
	if q.is_empty():
		return "There is nothing to be given up."
	if id == "trade":
		if who <= 0:
			return "One thing is not given for another here. Sell it, and buy the other."
		if d.get("newer", []).is_empty():
			return "There is no new one to be had in this town."
	if id == "keep" and who <= 0:
		return "Parts are not kept. They are sold, or they are left."
	return ""


func _point(x: float, y: float, w: float, n: int, words: String) -> float:
	var ink: Color = _iron()["print"]
	UI.text(self, Vector2(x, y + 19), "%d" % n, 17, ink, "title")
	UI.text(self, Vector2(x + 26, y + 18), words, 14, Color(ink, 0.85), "label", 0, w - 30.0)
	return y + 21.0


## So many coins, without what comes after the point where there is nothing after it.
static func _flat(v: float) -> String:
	return "\u00a4%d" % roundi(v) if absf(v - roundf(v)) < 0.005 else _coins(v)


## A square, and what one puts one's mark to.
func _mark(id: String, b: Rect2, words: String, on: bool, fn: Callable, not_ := "", price := "", dots := false) -> void:
	var ink: Color = _iron()["print"]
	var dead := not_ != ""
	# (what has been signed stays as it was signed)
	Iron.box(self, Rect2(b.position + Vector2(1, 3), Vector2(16, 16)), on and (not dead or not _done.is_empty()), house, 0.0 if dead else warm(id))
	var room := b.size.x - 26.0 - (UI.width(price, 14, "label") + 6.0 if price != "" else 0.0)
	UI.text(self, Vector2(b.position.x + 25, b.position.y + 16), words, 14, Color(ink, 0.38 if dead else (1.0 if on else 0.86)), "text", 0, room)
	if price != "":
		UI.text(self, Vector2(b.end.x - 4.0, b.position.y + 16), price, 14, Color(ink, 0.38 if dead else 0.95), "label", 2)
	if dots:
		var to := b.end.x - 12.0 - UI.width(price, 14, "label")
		var at := b.position.x + 33.0 + UI.width(words, 14)
		while at < to:
			UI.hair(self, Rect2(at, b.position.y + 15.0, 1.4, 1.4), Color(ink, 0.4))
			at += 6.0
	hot(id, b, (func(): _came(not_, "")) if dead else fn, not_)


func _sign(r: Rect2, q: Dictionary) -> void:
	var ink: Color = _iron()["print"]
	UI.hair(self, Rect2(r.position.x, r.position.y, r.size.x, 1.6), Color(ink, 0.7))
	var line := r.position.y + 58.0
	UI.text(self, Vector2(r.position.x, r.position.y + 19), "5", 17, ink, "title")
	UI.text(self, Vector2(r.position.x + 26, r.position.y + 18), "Signed, three times. The third one is for whoever asks", 14, Color(ink, 0.85), "label", 0, r.size.x - 30.0)
	UI.hair(self, Rect2(r.position.x + 26, line, 236, 1.0), Color(ink, 0.55))
	if not _done.is_empty():
		var k := clampf(_age / 0.5, 0.0, 1.0)
		UI.text(self, Vector2(r.position.x + 34, line - 5.0), UI.fit(String(game.hud.me.get("name", "you")), 24, "hand", 226.0), 24, Color(PEN, k), "hand")
		Iron.stamp(self, r.position + Vector2(158, 46), "RECEIVED" if int(_done.get("lot", 0)) > 0 else "NO NAME", 27, Iron.SEALING, -0.10, clampf((_age - 0.35) / 0.3, 0.0, 1.0))
	var not_ := _not_so(how)
	if not_ == "" and not q.is_empty() and q["why"] != "":
		not_ = q["why"]
	if not_ == "" and _done.is_empty() and -_comes_to() > float(d.get("coins", 0.0)) + 0.004:
		not_ = "It comes to %s, and you have %s." % [_coins(-_comes_to()), _coins(d.get("coins", 0.0))]
	var b := Rect2(r.end.x - 150.0, r.position.y + 28.0, 150.0, 38.0)
	button("sign", b, "Sign", _signed, {"emblem": "tick", "tone": "amber", "off": not_ != "" or not _done.is_empty(), "tip": not_})
	_foot_on(Rect2(r.position.x + 2, line + 12.0, r.size.x, 40.0), not_)


## What came of it, or what it says at the foot, on paper and in ink.
func _foot_on(r: Rect2, not_: String) -> void:
	var ink: Color = _iron()["print"]
	var words := said if said != "" else not_
	if words == "" and who > 0:
		words = "Whoever has signed goes out by the door on the left. It is not necessary to say goodbye."
	var v := UI.flow(words, 14, r.size.x)
	for i in mini(v.size(), 2):
		UI.text(self, r.position + Vector2(0, 14.0 + i * 17.0), v[i], 14, Color(Iron.SEALING if bad and said != "" else ink, 0.95 if said != "" else 0.7), "text")


func _signed() -> void:
	var q := _it()
	if q.is_empty():
		return
	var o := {"how": how, "why": why, "new": new_, "keep": days if how == "keep" else 0}
	o.merge(ticks)
	if who > 0:
		o["who"] = who
	else:
		o["slot"] = slot
	var had := {"it": q, "asks": _ticked(), "instead": _newer()}
	var a: Dictionary = world.works_give(lot, o)
	if a.get("word", "") == "":
		_done = {"lot": a.get("lot", 0), "coins": a.get("coins", 0.0), "new": a.get("new", 0)}.merged(had)
		_age = 0.0
		who = 0
		slot = -1
	_came(a.get("word", ""), "thud", a.get("said", ""))


# ------------------------------------------------------------- what is asked for what

func _dues(r: Rect2) -> void:
	var y := r.position.y
	if how == "trade" and who > 0:
		y = _window(Rect2(r.position.x, y, r.size.x, 262.0))
	else:
		y = _board(Rect2(r.position.x, y, r.size.x, 262.0))
	y = _sum(Rect2(r.position.x, y + 12.0, r.size.x, 138.0))
	_nail(Rect2(r.position.x, y + 12.0, r.size.x, r.end.y - y - 12.0))


## The plate on the wall.
func _board(r: Rect2) -> float:
	var m := _iron()
	Iron.label(self, r, "", house, true)
	var ink: Color = m["ink"]
	var x := r.position.x + 18.0
	var w := r.size.x - 36.0
	UI.text(self, Vector2(r.get_center().x, r.position.y + 28), "WE PAY BY THE PIECE", 18, ink, "title", 1)
	UI.hair(self, Rect2(x, r.position.y + 37, w, 1.6), Color(ink, 0.8))
	var y := r.position.y + 42.0
	var makes: bool = d.get("makes", false)
	for t: Dictionary in d.get("board", []):
		if makes and t["id"] == "keep":
			continue
		var on: bool = ticks.get(t["id"], false) or t["id"] == "keep" and how == "keep"
		if on and who > 0:
			draw_rect(Rect2(x - 6.0, y + 1.0, w + 12.0, 25.0), Color(UI.AMBER, 0.24))
		UI.text(self, Vector2(x, y + 19), t["name"], 16, ink, "label", 0, w - 60.0)
		UI.text(self, Vector2(x + w, y + 19), _coins(t["coins"]), 16, ink, "label", 2)
		y += 27.0
	UI.hair(self, Rect2(x, y + 5.0, w, 1.0), Color(ink, 0.6))
	var v := UI.flow("Made into something, from \u00a45: for that there is the green one. Whatever has been ordered lies by the street for a fortnight." if makes else "Had back: what was paid, and a third, and a coin a day. After a fortnight nobody is kept.", 14, w)
	for i in mini(v.size(), 3):
		UI.text(self, Vector2(x, y + 24.0 + i * 18.0), v[i], 14, Color(ink, 0.85))
	return r.end.y


## Those who stand in the window of the works that makes them: any of them can be had for whoever is given up.
func _window(r: Rect2) -> float:
	var v: Array = d.get("newer", [])
	var g := UI.panel(self, r, "Out of the window")
	rows("newer", g.grow(-2.0), v.size(), 52.0, func(i: int, b: Rect2):
		var h: Dictionary = v[i]
		var k := "newer%d" % i
		var mine: bool = int(h["id"]) == new_
		var l := _line(b, true, warm(k) > 0.3 or mine)
		if mine:
			draw_rect(Rect2(l.position, Vector2(3, l.size.y)), UI.AMBER)
		var e := _cell(l)
		DroidCard.picture(self, e.grow(-2.0), h, world, 1.0)
		UI.text(self, Vector2(e.end.x + 9, l.position.y + 19), h["name"], 15, NAME, "label", 0, l.end.x - e.end.x - 84.0)
		UI.text(self, Vector2(e.end.x + 9, l.position.y + 37), h["words"], 13, SUB, "text", 0, l.end.x - e.end.x - 20.0)
		UI.text(self, Vector2(l.end.x - 8.0, l.position.y + 19), _coins(h["price"]), 14, UI.AMBER, "label", 2)
		hot(k, l, func(): new_ = int(h["id"]); _done = {}; game.sound("tick", 0.4)))
	return r.end.y


## What it comes to, line by line, and at the foot of it on wheels.
func _sum(r: Rect2) -> float:
	var g := UI.panel(self, r, "Comes to")
	var q := _on_it()
	var x := g.position.x + 12.0
	var e := g.end.x - 12.0
	var y := g.position.y + 4.0
	var lines := []
	if not q.is_empty():
		lines.append(["Given for %s" % q["name"], float(q["pays"]) if how in ["sell", "trade"] else 0.0])
		var asks: float = _done.get("asks", _ticked())
		var instead: Dictionary = _done.get("instead", _newer())
		if asks > 0.0:
			lines.append(["On request", -asks])
		if how == "trade" and not instead.is_empty():
			lines.append([instead["name"], -float(instead["price"])])
	for l: Array in lines:
		UI.text(self, Vector2(x, y + 17), l[0], 14, UI.TEXT, "text", 0, e - x - 84.0)
		UI.text(self, Vector2(e, y + 17), ("" if l[1] >= 0.0 else "- ") + _coins(absf(l[1])), 14, UI.AMBER if l[1] >= 0.0 else LACK, "label", 2)
		y += 20.0
	var n: float = _done.get("coins", _comes_to())
	UI.hair(self, Rect2(x, g.end.y - 38.0, e - x, 1.0), Color(UI.DIM, 0.5))
	UI.text(self, Vector2(x, g.end.y - 14.0), "To you" if n >= 0.0 else "To pay", 16, UI.GLOW if n >= 0.0 else LACK, "label")
	UI.text(self, Vector2(e, g.end.y - 12.0), _coins(absf(n)), 22, UI.AMBER if n >= 0.0 else LACK, "head", 2)
	return r.end.y


## The halves that one has kept, on a nail; and the pile of sheets.
func _nail(r: Rect2) -> void:
	var v: Array = d.get("tickets", [])
	UI.emboss(self, r.position + Vector2(2, 15), "Your halves" if not v.is_empty() else "You have no ticket on you", 14, 0, r.size.x - 130.0, _iron()["edge"].lightened(0.25), "label")
	button("dues", Rect2(r.end.x - 118.0, r.position.y - 3.0, 118.0, 26.0), "Take a list", func(): _came(world.works_dues(lot), "page", "One of the sheets off the pile. It says the same as the plate."), {"size": 13})
	var w := (r.size.x - 10.0) * 0.5
	for i in mini(v.size(), 4):
		var t: Dictionary = v[i]
		var k := "nail%d" % i
		var b := Rect2(r.position.x + (i % 2) * (w + 10.0), r.position.y + 32.0 + (i / 2) * 50.0, w, 43.0)
		if b.end.y > r.end.y + 4.0:
			break
		Iron.half(self, b, int(t["lot"]), t.get("name", "not one of ours"), house, warm(k), not t["ours"])
		hot(k, b, func(): _shown(int(t["slot"])), "Shown over the counter: where they are now, and what they cost")


func _shown(n: int) -> void:
	var a: Dictionary = world.works_show(lot, n)
	if a.get("word", "") != "":
		_came(a["word"], "")
		return
	_on_to("works_tally", {"no": int(a["lot"])})


func _leaf_by(i: int) -> void:
	var v: Array = d.get("with", [])
	if v.is_empty():
		return
	var at := v.find(_it())
	_choose(v[posmod(at + i, v.size())])
	_look()
	game.sound("tick", 0.4)
