class_name ArmsBench
extends RefCounted
## The overseer's tool for weapons (F6): any there could be, by sort, maker, grade, load and number, to be laid on the ground,
## taken into one's own bag, or put into somebody's hands. It keeps its own things and paints on the page it is given
## (`admin.gd`); what can be asked for comes from `arm_lists` in `bloom_godot/src/cards.rs`.

const ASKS := [["class", "Sort"], ["maker", "Maker"], ["grade", "How good"], ["load", "Loaded"]]
const COLS := 6
const MOST := 18  # so many lie in the rack to choose from

var page: Screen
var lists := {}  # what a weapon can be asked to be: lists of words, "any" first
var want := {"class": 0, "maker": 0, "grade": 0, "load": 0}
var number := ""  # which of those that are alike in all that: the same number is the same weapon
var piece := {}  # the one on the bench, as the bag would show it
var rack := []  # and as many again to choose from
var opinion := ""  # what whoever is chosen makes of it

var _said := ""  # the words somebody has typed, and what that called up
var _called := []


func begin(p: Screen) -> void:
	page = p
	lists = p.world.arm_lists()
	roll()


## Something else is wanted: another one on the bench, and another rack beside it.
func ask(i: int, k: String) -> void:
	want[k] = i
	roll()


func roll() -> void:
	rack = page.world.arm_row(want, randi())
	another()


## Another of the same, with everything left as it is; the ones to choose from stay.
func another() -> void:
	call_up(str(randi() % 100000))


## The one with that number; or with those words, for whoever would rather have a word than a number.
func call_up(s: String) -> void:
	number = s
	piece = page.world.arm_roll(want, int(s) if s.is_valid_int() else s.hash())
	think()


func choose(i: int) -> void:
	if i < rack.size():
		piece = rack[i]
		number = ""
		page.game.sound("tick", 0.5)
		think()


## What whoever is chosen would make of it.
func think() -> void:
	opinion = ""
	if page.chosen > 0 and page.tool == "arms" and not piece.is_empty():
		opinion = " ".join(page.world.arm_mind(page.chosen, piece["look"]).get("mind", []).map(func(m): return m[0]))


# ------------------------------------------------------------- what becomes of it

## Pressed on the ground: there it lies.
func lay(at: Vector3) -> void:
	if not piece.is_empty():
		page.world.arm_lay(piece["look"], at)
		page.game.sound("metal", 0.5)


## All of the rack on the ground, in rows, so that one can walk along them.
func lay_out() -> void:
	var b := Basis(Vector3.UP, page.turn)
	for i in rack.size():
		var at: Vector3 = page.focus + b * Vector3((i % COLS - 2.5) * 1.3, 0, (i / COLS - 1) * 1.2)
		page.world.arm_lay(rack[i]["look"], page.world.settle(at + Vector3(0, 0.4, 0)))
	page.game.sound("metal", 0.7)


## Into one's own bag, with something to feed it with.
func pocket(s: Dictionary) -> void:
	page.world.arm_gain(s["look"])
	page.game.hud.toast("%s: it is in your bag." % UI.titled(s["name"]), "gift")
	page.game.sound("pop", 0.6)


func give() -> void:
	var e: String = page.world.arm_hand(page.chosen, piece["look"])
	if e != "":
		page.game.hud.toast(e, "warn", "pistol")
	else:
		page.game.sound("metal", 0.5)
	page.who = page.world.person(page.chosen)


# ------------------------------------------------------------- by name

## Weapons by the words somebody types, "cinderlock rifle" or only one of the two: one from each maker who makes such a thing.
func called(words: String) -> Array:
	if words == _said:
		return _called
	_said = words
	_called = []
	var o := {"class": 0, "maker": 0, "grade": 0, "load": 0}
	var rest := PackedStringArray()
	for w in words.to_lower().split(" ", false):
		var m := -1
		if w.length() > 2:
			m = Array(lists["maker"]).find_custom(func(n): return String(n).to_lower().split(" ", false).has(w) or String(n).to_lower().begins_with(w))
		if m > 0 and o["maker"] == 0:
			o["maker"] = m
		else:
			rest.append(w)
	var kind := " ".join(rest)
	if kind != "":
		# (the shortest name with that in it: "rifle" is a rifle, and not a long rifle)
		for i in range(1, lists["class"].size()):
			var n: String = lists["class"][i]
			if n.contains(kind) and (o["class"] == 0 or n.length() < String(lists["class"][o["class"]]).length()):
				o["class"] = i
	if (o["class"] > 0 or kind == "") and (o["class"] > 0 or o["maker"] > 0):
		_called = page.world.arm_row(o, words.hash()) if o["maker"] == 0 or o["class"] == 0 else [page.world.arm_roll(o, words.hash())].filter(func(s): return not s.is_empty())
	return _called


# ------------------------------------------------------------- its page

## `q`: the glass of its window.
func paint(q: Rect2) -> void:
	var p := page
	var x := q.position.x
	var y := q.position.y
	var w := q.size.x
	for a: Array in ASKS:
		UI.text(p, Vector2(x + 2, y + 21), a[1], 15, UI.TEXT, "bold")
		p.drop("arm " + a[0], Rect2(x + 84, y, w - 84, 30), Array(lists[a[0]]).map(func(s): return UI.titled(s)), want[a[0]], ask.bind(a[0]))
		y += 36.0
	UI.text(p, Vector2(x + 2, y + 21), "Number", 15, UI.TEXT, "bold")
	if p._dropped == "":
		# (what one writes in lies on top of everything painted, and would show through a list that has dropped down over it)
		p.field("arm number", Rect2(x + 84, y, 84, 30), number, call_up, "any")
	p.button("another", Rect2(x + 174, y, w - 174, 30), "Another", another, {"icon": "swap", "size": 14, "off": rack.is_empty()})
	y += 46.0
	# one from each, side by side: a press takes it onto the bench
	y += UI.heading(p, Vector2(x, y), "Every maker's" if want["maker"] == 0 else ("All they make" if want["class"] == 0 else "Poor to storied"), w)
	var px := (w - 2.0) / COLS - UI.GAP
	for i in mini(rack.size(), MOST):
		var c := Rect2(x + 1 + (i % COLS) * (px + UI.GAP), y + (i / COLS) * (px + UI.GAP), px, px)
		var k := "rack/%d" % i
		UI.slot(p, c, piece.get("look", 0) == rack[i]["look"], p.warm(k) > 0.3)
		UI.stack(p, c, rack[i], p.world)
		p.hot(k, c, choose.bind(i))
		if p.over == k:
			p._card = [rack[i], ""]
	if rack.is_empty():
		UI.text(p, Vector2(x + 2, y + 14), "Nobody makes such a thing.", 15, UI.DIM)
	var half := (w - 6.0) * 0.5
	p.button("gain", Rect2(x, q.end.y - 80, half, 38), "Into my bag", func(): pocket(piece), {"emblem": "gift", "size": 14, "off": piece.is_empty()})
	p.button("spread", Rect2(x + half + 6.0, q.end.y - 80, half, 38), "Lay all out", lay_out, {"icon": "grid", "size": 14, "off": rack.is_empty(), "tip": "In rows on the ground, in the middle of what you see"})
	p.button("hand", Rect2(x, q.end.y - 38, w, 38), "Into %s hands" % ("their" if p.chosen == 0 else String(p.who["given"]) + "'s"), give, {"emblem": "palm", "size": 15, "tone": "amber", "off": piece.is_empty() or p.chosen == 0, "tip": "" if p.chosen > 0 else "Whoever is chosen: press somebody first"})
	if piece.is_empty():
		return
	# and all there is to know of the one on the bench, where other tools have the page about whoever is chosen
	var at := Vector2(p.size.x - ArmsCard.WIDE - 10.0, p.BAR + 10.0)
	var mine = p._in_hand()
	p.hot("leaf", Rect2(at, Vector2(ArmsCard.WIDE, ArmsCard.card(null, at, piece, p.world, mine, opinion))), Callable())
	ArmsCard.card(p, at, piece, p.world, mine, opinion)
