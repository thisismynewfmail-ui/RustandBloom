extends "res://scripts/ui/works_page.gd"
## Pickup, in the hall by the street: the little doors. On the left the halves that one has kept, each with how far it has got; on the right the wall with its four-and-twenty doors,
## a number on each and a lamp over it: amber as long as something is being made that will want a door, green when it lies there, red from the tenth day. Over them hangs the licence,
## and three wheels with how many are about who can speak.
##
## There is one key: hand over the half. After that the page is put away, and one sees what comes of it.

const LEFT := 372.0
const DOOR := Vector2(104, 92)
const LAMPS := [Color("ffb21e"), Color("4ee07a"), Color("ff3b32"), Color("f4ead0")]
const GOES_AFTER := 1.1  # the page is put away by itself, so long after something has been laid on the counter

var pick := ""  # which of the halves, by its key
var _open := {}  # how far each of the doors is open that one points at
var _going := -1.0


func begin(o: Dictionary) -> void:
	keeps = "bag"
	lot = o.get("lot", Vector2i.ZERO)
	_look()


func _look() -> void:
	d = world.works_orders(lot)
	house = int(d.get("house", 0))
	var v := _mine()
	if not v.any(func(q): return q["key"] == pick):
		var ready := v.filter(func(q): return q.get("ready", false))
		pick = String((ready if not ready.is_empty() else v)[0]["key"]) if not v.is_empty() else ""


## All that one has with one, or has a right to: what has been ordered, thing by thing, and then the halves that nothing lies behind any more.
func _mine() -> Array:
	var v := []
	for q: Dictionary in d.get("orders", []):
		if not q.get("over", false):
			v.append(q.merged({"key": "o%d/%s" % [q["order"], q["kind"]]}))
	for q: Dictionary in d.get("old", []):
		v.append(q.merged({"key": "l%d" % q["lot"], "old": true}))
	for q: Dictionary in d.get("within", []):
		v.append(q.merged({"key": "w%d" % q["no"], "within": true}))
	return v


func _process(dt: float) -> void:
	super(dt)
	for n: int in _open.keys():
		_open[n] = move_toward(_open[n], 1.0 if over == "door%d" % n else 0.0, dt * 3.0)
	if _going > 0.0:
		_going -= dt
		if _going <= 0.0:
			close()


func paint() -> void:
	dim(0.35)
	var r := middle(1240, 724)
	var q := sheet(r, UI.fit("%s, Pickup" % UI.cut(d.get("name", "The works")), 15, "title", 420.0), "door", "lamp")
	if d.is_empty():
		nothing(q, "door", "There are no little doors here.")
		return
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	button("window", Rect2(q.end.x - 374, q.position.y + 3, 194, 36), "What is in the window", func(): _on_to("works_store", {"board": "made"}), {"emblem": "knapsack", "size": 14, "tip": "What nobody has asked for, or nobody has come for. Until four"})
	button("intake", Rect2(q.end.x - 520, q.position.y + 3, 136, 36), "The Intake", func(): _on_to("works_intake"), {"emblem": "letter", "size": 14})
	UI.text(self, q.position + Vector2(2, 27), "It is not quiet here. Behind the green ones somebody hums." if _green() > 0 else "It is quiet here just now.", 15, SUB, "text", 0, q.size.x - 540.0)
	var b := Rect2(q.position + Vector2(-6, 46), q.size - Vector2(-12, 50))
	Iron.slab(self, b, house)
	b = b.grow(-14.0)
	_halves(Rect2(b.position, Vector2(LEFT, b.size.y)))
	_wall(Rect2(b.position.x + LEFT + 18.0, b.position.y, b.size.x - LEFT - 18.0, b.size.y))


func _green() -> int:
	return Array(d.get("doors", [])).filter(func(q): return int(q["lamp"]) in [2, 3] and q["who"] != "").size()


func _on_to(page: String, more := {}) -> void:
	var o := {"lot": lot}
	o.merge(more)
	game.shut(self)
	game.open(page, o)


# ------------------------------------------------------------- one's own halves

func _halves(r: Rect2) -> void:
	var v := _mine()
	var foot := 118.0
	var g := UI.panel(self, Rect2(r.position, r.size - Vector2(0, foot)), "With you")
	if v.is_empty():
		nothing(g, "letter", "You have ordered nothing here, and there is nobody with you who is in something.")
	else:
		rows("mine", g.grow(-3.0), v.size(), 86.0, func(i: int, b: Rect2): _half_of(b, v[i], "mine%d" % i))
	_hands_over(Rect2(r.position.x, r.end.y - foot + 8.0, r.size.x, foot - 8.0))


func _half_of(b: Rect2, q: Dictionary, k: String) -> void:
	var mine: bool = q["key"] == pick
	var old: bool = q.get("old", false)
	var l := _line(b, not old, warm(k) > 0.3 or mine)
	if mine:
		draw_rect(Rect2(l.position, Vector2(3, l.size.y)), UI.AMBER)
	var p := UI.snap(Rect2(l.position + Vector2(10, 9), Vector2(116, l.size.y - 18.0)))
	var x := p.end.x + 14.0
	var w := l.end.x - x - 8.0
	if q.get("within", false):
		# ---- somebody who is in a thing that one has with one
		var f := UI.snap(Rect2(p.position, Vector2(p.size.y, p.size.y)))
		if q.has("thing"):
			UI.stack(self, f, q["thing"], world)
		UI.text(self, Vector2(f.end.x + 12.0, l.position.y + 27), q["name"], 17, NAME, "label", 0, l.end.x - f.end.x - 20.0)
		UI.text(self, Vector2(f.end.x + 12.0, l.position.y + 48), "Somebody is in it, and could be taken out of it", 13, SUB, "text", 0, l.end.x - f.end.x - 20.0)
	else:
		Iron.half(self, p, int(q["lot"]), String(q["name"]) if q["name"] != "" else "a part", house, warm(k), old)
		if old:
			UI.text(self, Vector2(x, l.position.y + 27), q["words"], 15, LACK, "label", 0, w)
			UI.text(self, Vector2(x, l.position.y + 48), "Nothing lies behind it any more", 13, SUB, "text", 0, w)
		else:
			UI.text(self, Vector2(x, l.position.y + 23), sentence(q["what"]), 16, NAME, "label", 0, w)
			var ready: bool = q["ready"]
			UI.text(self, Vector2(x, l.position.y + 42), sentence(q["where"]) if ready else sentence(q["words"]), 14, LAMPS[1] if ready else SUB, "text", 0, w)
			var at := ""
			if ready:
				at = ("Since today" if q["days"] < 1.0 else ("Since yesterday" if q["days"] < 2.0 else "Since %d days" % int(q["days"])))
			elif q["minutes"] > 0.01:
				at = "Still %d minutes" % ceili(q["minutes"]) if q["minutes"] >= 1.5 else "In a minute"
			UI.text(self, Vector2(x, l.position.y + 60), at, 13, LACK if ready and q["days"] >= 10.0 else UI.DIM, "text", 0, w)
	hot(k, l, func(): pick = q["key"]; said = ""; game.sound("tick", 0.4))


func _it() -> Dictionary:
	for q: Dictionary in _mine():
		if q["key"] == pick:
			return q
	return {}


## The one key, and what it says; and beside it a small one for whoever only wants to look.
func _hands_over(r: Rect2) -> void:
	var q := _it()
	var words := "Hand over the half"
	var why := ""
	var fn := Callable()
	if q.is_empty():
		why = "You have nothing to hand over."
	elif q.get("within", false):
		var fee: float = d.get("out_of_it", 20.0)
		words = "Have them taken out of it, %s" % _flat(fee)
		fn = func(): _laid(world.works_out_of_it(lot, int(q["no"])))
		if float(d.get("coins", 0.0)) < fee:
			why = "You have not got that."
	elif q.get("old", false):
		fn = func(): _laid(world.works_half(lot, int(q["lot"])))
	else:
		fn = func(): _laid(world.works_fetch(lot, int(q["order"]), false))
		if not q["ready"]:
			why = "It is not here yet."
		elif not q["half"]:
			words = "No half at all, %s" % _flat(d.get("no_half", 5.0))
	if why == "" and d.get("busy", false):
		why = "One thing after the other. The arm has only the one hand."
	var looks: bool = q.get("ready", false)
	# (as long as nothing has been cut one can think better of it: for two coins less they stand there again)
	var early: bool = int(q.get("lot", 0)) > 0 and q.has("making") and not q["making"] and not looks
	button("over", Rect2(r.position.x, r.position.y, r.size.x - (118.0 if looks else (170.0 if early else 0.0)), 44.0), words, fn if why == "" else (func(): _came(why, "")), {"emblem": "palm", "tone": "amber", "off": why != "", "tip": why})
	if looks:
		button("look", Rect2(r.end.x - 110.0, r.position.y, 110.0, 44.0), "Only look", func(): _laid(world.works_fetch(lot, int(q["order"]), true)), {"size": 14, "off": d.get("busy", false)})
	elif early:
		_twice_over("back", Rect2(r.end.x - 162.0, r.position.y, 162.0, 44.0), "Have them back", "Two coins less", func():
			var a: Dictionary = world.works_have_back(lot, int(q["lot"]), false)
			_came(String(a.get("word", "")), "coin", String(a.get("said", "")) if a.get("said", "") != "" else "They are let down again, and the rest of the money is yours."), {"size": 14})
	_foot(Rect2(r.position + Vector2(2, 52), Vector2(r.size.x - 4.0, 40.0)), why if why != "" else ("They lay it to the other half. If the two fit, the door is opened." if not q.get("within", false) else "It is laid on a tray, and a door in the wall opens that has no number."))


## It lies on the counter. What comes of it is to be seen there, and not on a page.
func _laid(a: Dictionary) -> void:
	if _came(String(a.get("word", "")), "page", String(a.get("said", ""))):
		_going = GOES_AFTER
		game.hud.toast(String(a.get("said", "")))


# ------------------------------------------------------------- the wall

func _wall(r: Rect2) -> void:
	# ---- what is hung up for all to read, and how many there are
	var m := _iron()
	var sign_ := Rect2(r.position.x, r.position.y, r.size.x - 214.0, 58.0)
	Iron.label(self, sign_, "", house, true)
	UI.text(self, sign_.get_center() + Vector2(0, 3), "LICENSED FOR %d SPEAKING ARTICLES" % int(d.get("most", 120)), 20, m["ink"], "title", 1, sign_.size.x - 20.0)
	UI.text(self, sign_.get_center() + Vector2(0, 21), "Not one more is about at any time. Whoever is silent is not counted", 13, Color(m["ink"], 0.8), "text", 1, sign_.size.x - 20.0)
	UI.emboss(self, Vector2(r.end.x - 198.0, r.position.y + 24), "About just now", 14, 0, 120.0, m["edge"].lightened(0.25), "label")
	Iron.wheels(self, Vector2(r.end.x - 78.0, r.position.y + 12.0), float(d.get("about", 0)), 3, 26.0, house)
	# ---- four rows of six
	var y := r.position.y + 72.0
	var gap := Vector2((r.size.x - 6.0 * DOOR.x) / 6.0, 12.0)
	var by := {}
	for q: Dictionary in d.get("doors", []):
		by[int(q["n"])] = q
	for n in 24:
		var b := Rect2(r.position.x + gap.x * 0.5 + (n % 6) * (DOOR.x + gap.x), y + 14.0 + (n / 6) * (DOOR.y + 24.0), DOOR.x, DOOR.y)
		_door(b, n, by.get(n, {}))
	# ---- and what is not behind any of them
	var low := y + 14.0 + 4.0 * (DOOR.y + 24.0) - 2.0
	var others: Array = Array(d.get("doors", [])).filter(func(q): return int(q["n"]) >= 24)
	var window := others.filter(func(q): return int(q["lamp"]) == 4)
	var words := "In the window: %s" % (", ".join(window.slice(0, 5).map(func(q): return q["what"])) + (", and %d more" % (window.size() - 5) if window.size() > 5 else "")) if not window.is_empty() else "There is nothing in the window today."
	UI.text(self, Vector2(r.position.x + 4.0, low + 12.0), words, 14, SUB, "text", 0, r.size.x - 8.0)
	var large := others.filter(func(q): return q["yours"])
	if not large.is_empty():
		UI.text(self, Vector2(r.position.x + 4.0, low + 31.0), "Yours stands there: %s" % ", ".join(large.map(func(q): return "%s, %s" % [q["what"], q["where"]])), 14, LAMPS[1], "text", 0, r.size.x - 8.0)


## One of the little doors: enamel, a number, a knob, and a lamp over it.
func _door(b: Rect2, n: int, q: Dictionary) -> void:
	b = UI.snap(b)
	var m := _iron()
	var lamp := int(q.get("lamp", 0))
	var yours: bool = q.get("yours", false)
	Iron.well(self, b, house, Color("0a0806"))
	var ajar: float = _open.get(n, 0.0) if lamp >= 2 else 0.0
	if ajar > 0.0:
		# (a finger's breadth, and it is lit in there: newspaper, and something on it)
		UI.ramp(self, b, Color("5a4a2c"), Color("1a130a"))
		for i in 6:
			UI.hair(self, Rect2(b.position.x + 6.0, b.position.y + 12.0 + i * 13.0, b.size.x - 12.0, 1.0), Color(1, 1, 1, 0.08))
		UI.text(self, b.get_center() + Vector2(0, 6), "?" if q.get("who", "") == "" else "...", 26, Color(1.0, 0.86, 0.6, 0.7), "title", 1)
	var wide := b.size.x * (1.0 - 0.42 * ajar)
	var face_ := Rect2(b.position, Vector2(wide, b.size.y)).grow(-2.0)
	UI.ramp(self, face_, m["enamel"].lightened(0.05).darkened(0.18 * ajar), m["enamel"].darkened(0.12 + 0.18 * ajar))
	UI.frame(self, face_, Color(m["under"], 0.7), 1.2)
	UI.frame(self, face_.grow(-6.0), Color(m["ink"], 0.22), 1.0)
	UI.text(self, face_.get_center() + Vector2(0, 11), "%d" % (n + 1), 32, m["ink"], "title", 1, face_.size.x)
	draw_circle(Vector2(face_.end.x - 12.0, face_.get_center().y + 4.0), 4.0, m["knob"], true, -1.0, true)
	draw_circle(Vector2(face_.end.x - 13.0, face_.get_center().y + 3.0), 1.4, Color(1, 1, 1, 0.6), true, -1.0, true)
	if n == 17:
		# (one of them is a letter-box)
		draw_rect(Rect2(face_.position.x + 20.0, face_.end.y - 22.0, face_.size.x - 40.0, 6.0), Color("0a0806"))
		UI.frame(self, Rect2(face_.position.x + 18.0, face_.end.y - 24.0, face_.size.x - 36.0, 10.0), m["edge"], 1.0)
	Iron.lamp(self, Vector2(b.get_center().x, b.position.y - 9.0), 5.0, LAMPS[clampi(lamp - 1, 0, 3)], (0.75 + 0.25 * sin(age * (5.0 if lamp == 3 else 2.0) + n)) if lamp > 0 else 0.0)
	if yours:
		UI.brackets(self, b.grow(3.0), UI.AMBER, 11.0, 2.0)
	var tip := "Nothing is behind it"
	match lamp:
		1: tip = "Something is being made that will want a door"
		2, 3: tip = ("%s%s" % [sentence(q["what"]), ", with %s in it" % q["who"] if q["who"] != "" else ""]) if yours else "Somebody has ordered that. It is waiting"
	if lamp == 3:
		tip += ". Nobody has come for it for ten days"
	if not _open.has(n):
		_open[n] = 0.0
	hot("door%d" % n, b, (func(): _of_mine(int(q["no"]))) if yours else Callable(), tip)


## One presses on one's own door: that is the half that is meant.
func _of_mine(no: int) -> void:
	for q: Dictionary in _mine():
		if int(q.get("no", 0)) == no and not q.get("within", false) and not q.get("old", false):
			pick = q["key"]
			game.sound("tick", 0.4)


static func _flat(v: float) -> String:
	return "\u00a4%d" % roundi(v) if absf(v - roundf(v)) < 0.005 else _coins(v)


func _leaf_by(i: int) -> void:
	var v := _mine()
	if v.is_empty():
		return
	pick = v[posmod(v.find_custom(func(q): return q["key"] == pick) + i, v.size())]["key"]
	game.sound("tick", 0.4)
