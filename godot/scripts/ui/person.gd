extends Screen
## Everything a careful observer could write down about somebody (F2). On the left the figure, with
## what it has on in a rack under it; beside it who that is, and under their name nine pages.

const BAG := preload("res://scripts/ui/bag.gd")  # where clothes go, and the signs of the skills

## The pages, and their pictures (`world/emblem.rs`).
const TABS := [["Pockets", "toolbox"], ["Life", "news"], ["Mind", "bulb"], ["Body", "anatomy"], ["Ties", "company"], ["Skills", "medal"], ["Memory", "hourglass"], ["Places", "atlas"], ["Journal", "doc"]]
## Every feeling and its picture. (`mood.rs`)
const FEELS := {
	"calm": "fair", "joy": "fun", "sadness": "rain", "anger": "storm", "fear": "uneasy", "disgust": "poison", "surprise": "spark", "love": "heart", "affection": "heart", "shame": "hidden", "pain": "pain", "pride": "crown", "boredom": "bored",
	"grief": "heartbreak",
}
const FEELING := {  # (and what it is called when that is mostly how they feel)
	"joy": "cheerful", "sadness": "sad", "anger": "angry", "fear": "afraid", "disgust": "disgusted", "surprise": "surprised", "love": "in love", "shame": "ashamed", "pain": "in pain", "pride": "proud", "boredom": "bored", "grief": "grieving",
}
const PLEASANT := ["joy", "love", "calm", "pride"]
const HARD := ["anger", "fear", "pain", "grief"]
## What people are to each other. Whoever is nothing in particular is a grey figure.
const KIN := {"Spouse": "heart", "Sweetheart": "heart", "Ex": "heartbreak", "Parent": "homestead", "Child": "homestead", "Sibling": "homestead", "Friend": "fun", "Rival": "foes", "Boss": "crown", "Colleague": "toolbox"}
## What can be wrong with a body, by a word in how it is put (`Body::describe`); any other word is
## the name of an illness.
const AILS := [
	["missing", "anatomy"], ["frostbite", "cold"], ["shot wound", "pistol"], ["exit wound", "pistol"], ["electrical", "storm"], ["acid", "poison"], ["seared", "hot"], ["burn to", "hot"], ["bite", "paw"], ["fracture", "anatomy"], ["welt", "pain"], ["bruise", "pain"],
	["graft", "medkit"], ["cut to", "bleeding"], ["stab", "bleeding"], ["of their blood", "bleeding"], ["poisoned", "poison"], ["drunk", "drunk"],
]
## What somebody who was made does not want for, whatever is said of people in general. (`Droid::needs`)
const NOT_THEIRS := ["food", "water", "sleep", "relief", "wash"]
const FAMILY := ["Spouse", "Sweetheart", "Parent", "Child", "Sibling"]
const DEPTHS := {"slight": 0.12, "bad": 0.28, "deep": 0.55, "grievous": 0.9}  # how badly, by the first word
const GLASS := Vector2(238, 397)  # what the figure stands behind
const PX := 48.05  # a place for one thing, as in one's own bag

# green glass, and what is written on it: as in the list of recipes
const LINE := Color("002e24")
const LINE_LOW := Color("00231b")
const LINE_DEAD := Color("001711")
const NAME := Color("2fe0ae")
const INK := Color("b4ffe8")
const SUB := Color("8fcdb8")
const PALE := Color("4b8674")
const LACK := Color("e8687e")
const MONEY := UI.COIN

var id := 0
var tab := 0
var leaf := 0  # what they are good at, or that with a weapon in their hands
var who := {}
var face: Mirror
var turn := 0.0
var above := false  # opened by whoever sees everything, and may take what they like
var _t := 0.0
var _spot := Vector3.INF  # where they were when that was last looked at
var _rise := Vector3.ZERO  # and from there to their face
var _low := 0.0  # how far below their face the ground is
var _flat := 0.0  # 1 while they lie
var _there := false  # are they near enough to be seen at all?
var _tall := 1.65  # from the ground to the crown, in metres
var _turned := 0.0  # how old the window was when the page was turned
var _book := {}  # what they have written down, and what they mean to do


func begin(o: Dictionary) -> void:
	keeps = "desk"
	above = o.get("above", false)
	tab = clampi(int(o.get("tab", 0)), 0, TABS.size() - 1)
	leaf = int(o.get("leaf", 0))
	face = Mirror.new(Vector2i(GLASS * 2.0), false)
	add_child(face)
	_sit(o["id"])
	if who.is_empty():
		close.call_deferred()


func finish() -> void:
	held = {}
	world.sitter(0)


## Somebody takes their place behind the glass.
func _sit(i: int) -> void:
	id = i
	who = world.person(id)
	if who.is_empty():
		return
	world.sitter(id)
	# (for oneself, as in the bag, one's double stands there)
	var own := id == 1
	face.cam.cull_mask = 2 if own else 8
	face.world_3d = game.player.studio if own else null
	# (what the world says is how tall they are once grown: a child is as tall as it stands there)
	_tall = maxf(who["height"] * 0.01, 0.45 if not who["droid"] else 0.24)
	face.cam.far = 16.0 if who["droid"] else 7.0
	_flat = 0.0
	_spot = Vector3.INF
	_rise = Vector3(0, _tall * 0.83, 0)
	_measure()
	_low = _rise.y
	_t = 0.12  # (soon enough to tell whether they are walking)
	_book = {}
	_rolls.clear()
	held = {}
	stale()


## How they hold themselves. Whoever is on the move is upright, and a step ahead of the picture one
## has of them; it is of those who stay where they are that one asks how far their face is from the
## ground.
func _measure() -> void:
	var face_: Vector3 = world.face_of(id)
	var spot: Vector3 = world.feet_of(id)
	if face_ == Vector3.ZERO or spot == Vector3.ZERO:
		return
	var first := not _spot.is_finite()
	var still := not first and _spot.distance_to(spot) < 0.03
	_spot = spot
	if not (first or still):
		_rise = Vector3(0, _tall * 0.83, 0)
		return
	_rise = face_ - spot
	if who["droid"]:
		# (it is as tall as what it has been put together out of, and that may have changed)
		_tall = clampf(who["tall"], 0.24, 4.0)
	elif not who["adult"]:
		_tall = clampf(maxf(_rise.y / 0.83, _tall), 0.6, 1.9)


func _turn_to(i: int) -> void:
	tab = i
	held = {}
	_turned = age


func _process(dt: float) -> void:
	super(dt)
	if who.is_empty():
		return
	_t -= dt
	if _t <= 0.0:
		_t = 0.35
		var w: Dictionary = world.person(id)
		if not w.is_empty():
			who = w
		_book = {}
		_measure()
	_watch(dt)


## Keep them in the middle of the glass and as tall as it is. Whoever lies down is looked at from
## above, so that they fill it all the same.
func _watch(dt: float) -> void:
	if id == 1:
		_there = true
		face.face(Vector3.ZERO, 0.0, 3.6, 0.86, 0.30 + turn, 30.0, dt)
		return
	var h: Vector3 = world.face_of(id)
	_there = h != Vector3.ZERO
	if not _there:
		return
	var d := 1.95 * _tall + 0.2
	var yaw: float = world.yaw_of(id)
	# the middle of them is halfway from the ground to the crown, which is lower down when they sit
	_low = lerpf(_low, clampf(_rise.y, _tall * 0.3, _tall * 0.86), 1.0 - exp(-dt * 5.0))
	face.face(h + Vector3(0, (_tall * 0.17 - _low) * 0.5, 0), yaw, d, 0.0, 0.4 + turn, 32.0, dt)
	# lying down their head is behind them, and the crown of it does not point upwards
	var back := Vector3.BACK.rotated(Vector3.UP, yaw)
	var far := _rise.dot(back)
	var crown: Vector3 = world.head_of(id) - h
	var lying := crown.y < crown.length() * 0.6 and far > _tall * 0.15
	_flat = move_toward(_flat, 1.0 if lying else 0.0, dt * 3.0)
	if _flat > 0.0:
		var mid := h - _rise * Vector3(1, 0, 1) - Vector3(0, _tall * 0.05, 0) + back * (far - _tall * 0.37)
		var from := Transform3D(Basis.IDENTITY, mid + Vector3.UP.rotated(back, 0.2 + turn) * d * 1.05).looking_at(mid, back)
		face.cam.global_transform = face.cam.global_transform.interpolate_with(from, smoothstep(0.0, 1.0, _flat))


func _height() -> String:
	return "%d cm" % roundi(who["height"])


# ------------------------------------------------------------- brushes, for the talk window too

## (Fondness is the only one that is not painted, and it is not green.)
static func tone_of(n: String) -> Color:
	return UI.ROSE if n == "heart" else UI.GLOW


# ------------------------------------------------------------- the page

func paint() -> void:
	dim(0.25)
	if who.is_empty():
		return
	var r := middle(1270, 716)
	var q := sheet(r, UI.cut(who["name"]), "lens", "lamp_green" if who["alive"] else "lamp_red")
	var p := q.position - Vector2(1, 2)
	r.position = q.position - Vector2(23, 24)  # (it slides in, and everything on it with it)
	_figure(Rect2(p, Vector2(GLASS.x + 12.0, r.size.y - 46.0)))
	var x := p.x + GLASS.x + 24.0
	var w := r.end.x - 70.0 - x
	_name(Rect2(x, p.y, w, 78))
	var names := TABS.duplicate()
	if who["droid"]:
		names[3] = ["Parts", "part"]
	tabs("t", Rect2(x, p.y + 90, w, 34), names, tab, _turn_to)
	var z := Rect2(x, p.y + 136, w, r.size.y - 46.0 - 136.0)
	moves = false
	match tab:
		0: _pockets(z, r)
		1: _life(z)
		2: _mind(z)
		3: DroidLeaf.parts(self, z) if who["droid"] else _flesh(z, r)
		4: _ties(z, r)
		5: ArmsPage.skills(self, z)
		6: _memory(z, r)
		7: _places(z, r)
		8: _journal(z, r)


## The figure, on the blue of a screen, and its clothes.
func _figure(r: Rect2) -> void:
	var q := UI.panel(self, r, "Wears")
	var f := UI.snap(Rect2(q.position, GLASS))
	UI.ramp(self, f, Color("3f719c"), Color("234766"))
	if _there:
		draw_texture_rect(face.get_texture(), f, false)
	else:
		UI.icon(self, f.get_center() - Vector2(0, 24), "person", 92.0, Color("16324e"))
		UI.text(self, f.get_center() + Vector2(0, 50), "Too far off to be seen", 14, Color("a9cbe6"), "text", 1)
	var y := f.position.y + 1.0
	while y < f.end.y:
		UI.hair(self, Rect2(f.position.x, y, f.size.x, 1.0), Color(0.0, 0.05, 0.12, 0.17))
		y += 3.0
	UI.frame(self, f, Color(0.02, 0.07, 0.10, 0.9), 1.0)
	hot("spin", f, Callable(), "Drag to turn" if _there else "")
	if _down == "spin":
		turn += (mouse.x - _down_at.x) * 0.01
		_down_at = mouse
	var by := {}
	for w: Dictionary in who["wear"]:
		by[w["slot"]] = w
	var px := (GLASS.x - 2.0 - 3.0 * UI.GAP) / 4.0
	var at := Vector2(f.position.x + 1.0, f.end.y + 4.0)
	for i in 16:
		var b := Rect2(at + Vector2((i % 4) * (px + UI.GAP), (i / 4) * (px + UI.GAP)), Vector2(px, px))
		if i >= BAG.WORN.size():
			UI.stud(self, b)
			continue
		if who["droid"] and not who["wears"]:
			# (nobody sews for such a body)
			UI.stud(self, b)
			continue
		var slot: String = BAG.WORN[i][0]
		var name: String = BAG.NAMES.get(slot, slot)
		var k := "worn/" + slot
		var w: Dictionary = by.get(slot, {})
		UI.slot(self, b, false, warm(k) > 0.3)
		if w.has("item"):
			var it: Dictionary = w["item"].duplicate()
			it["q"] = 1  # (how good it is stands beside it in letters)
			UI.stack(self, b, it, world, w["off"])
			UI.over(self, Vector2(b.position.x + 4.0, b.end.y - 5.0), BAG.GRADES[clampi(w["item"]["q"], 1, 5)], 10, Color("b4e08e"), "label")
			if over == k:
				_card = [w["item"], "%s%s." % [name, ", and not on just now" if w["off"] else ""]]
		else:
			UI.icon(self, b.get_center(), BAG.WORN[i][1], 32.0, Color("0c7a5c"))
		hot(k, b, Callable(), name if not w.has("item") else "")


## Who it is, what they are doing, and how they do.
func _name(o: Rect2) -> void:
	o = UI.snap(o)
	var alive: bool = who["alive"]
	UI.ramp(self, o, Color("00392b") if alive else Color("40061a"), Color("004b38") if alive else Color("2c0410"))
	UI.hair(self, Rect2(o.position.x, o.end.y - 1.0, o.size.x, 1.0), Color(UI.GLOW if alive else UI.RED, 0.16))
	var x := o.position.x + 14.0
	var room := o.size.x - 232.0
	UI.lit(self, Vector2(x, o.position.y + 27), who["name"], 19, UI.GLOW if alive else UI.RED.lightened(0.15), "head", 0, room)
	var s := "%s, %d, of %s" % [sentence(who["role"]), int(who["age"]), who["town"]] if not who["droid"] else "%s, a %s, %s, of %s" % [sentence(who["role"] if who["role"] != "" else "nobody's"), who["what"], who["model"], who["town"]]
	UI.text(self, Vector2(x, o.position.y + 47), s, 15, INK if alive else Color("ffc2cc"), "text", 0, room)
	var t := x + UI.width(s, 15) + 16.0
	UI.text(self, Vector2(t, o.position.y + 47), ", ".join(who["tags"]), 14, UI.AMBER, "text", 0, x + room - t)
	UI.text(self, Vector2(x, o.position.y + 67), sentence(who["status"]), 14, SUB if alive else Color("ff9db2"), "text", 0, room)
	var b := Rect2(o.end.x - 196.0, o.position.y + 8.0, 182.0, o.size.y - 16.0)
	UI.hair(self, Rect2(b.position.x - 12.0, b.position.y, 1.0, b.size.y), Color(UI.GLOW if alive else UI.RED, 0.18))
	if not alive:
		UI.emblem(self, Vector2(b.position.x + 22, b.get_center().y), "bounty", 40.0)
		UI.lit(self, Vector2(b.position.x + 54, b.get_center().y + 7), "DEAD", 19, UI.RED.lightened(0.15), "head")
		return
	var well := clampf(who["wellbeing"], 0.0, 1.0)
	var tone := UI.mood(well)
	var big := "%d" % roundi(well * 100.0)
	UI.lit(self, b.position + Vector2(0, 21), big, 20, tone, "wide")
	UI.text(self, b.position + Vector2(2.0 + UI.width(big, 20, "wide"), 21), "%", 14, tone, "head")
	UI.text(self, Vector2(b.end.x, b.position.y + 21), Hud._word(well), 14, UI.TEXT if well > 0.44 else tone, "label", 2)
	UI.thread(self, Rect2(b.position + Vector2(0, 29), Vector2(b.size.x, 4)), well, tone)
	var top: String = who["mood"]
	UI.sign_at(self, b.position + Vector2(8, 50), FEELS.get(top, "fair"), 17.0, tone_of(FEELS.get(top, "")))
	UI.text(self, b.position + Vector2(24, 55), "Mostly %s" % FEELING.get(top, top), 14, SUB, "text", 0, b.size.x - 24)


# ------------------------------------------------------------- lines of a list

## One line, with a little air under it. `state`: 0 nothing much, 1 worth reading.
func _line(b: Rect2, state := 1, hover := false) -> Rect2:
	b = UI.snap(Rect2(b.position, b.size - Vector2(0, 4)))
	draw_rect(b, (Color("005c46") if hover else LINE) if state > 0 else (Color("00281f") if hover else LINE_DEAD))
	return b


## The black square at the left of a line, for a picture. Returns it.
func _cell(b: Rect2, bright := true) -> Rect2:
	var s := b.size.y - 9.4
	var q := UI.snap(Rect2(b.position + Vector2(4.7, 4.7), Vector2(s, s)))
	draw_rect(q, UI.BLACK)
	UI.frame(self, q, Color("0a4a3a") if bright else Color("05281f"), 1.0)
	return q


## A gauge with its picture, its name and how much of it there is.
func _gauge(b: Rect2, i: int, icon: String, name: String, v: float, kind: String, dull := false) -> void:
	b = UI.snap(Rect2(b.position, b.size - Vector2(0, 2)))
	var m := b.get_center().y
	draw_rect(b, LINE if i % 2 == 0 else LINE_LOW)
	if icon != "":
		UI.sign_at(self, Vector2(b.position.x + 17, m), icon, 18.0, tone_of(icon), 0.45 if dull else 1.0)
	UI.text(self, Vector2(b.position.x + 35, m + 5), name, 14, PALE if dull else NAME, "label", 0, 112.0)
	var x := clampf(v, 0.0, 1.0) * clampf((age - _turned - 0.05 - i * 0.02) / 0.35, 0.0, 1.0)
	UI.bar(self, Rect2(b.position.x + 150, m - 7, b.size.x - 208, 14), x, kind)
	UI.text(self, Vector2(b.end.x - 8, m + 5), str(roundi(v * 100.0)), 14, PALE if dull else UI.TEXT, "label", 2)


# ------------------------------------------------------------- what they have

## Within reach, or a step or two from it?
func _beside() -> bool:
	var h: Vector3 = world.face_of(id)
	return h != Vector3.ZERO and h.distance_to(world.player_spot() + Vector3(0, 1.2, 0)) < 3.6


func _pockets(r: Rect2, whole: Rect2) -> void:
	# those who trust you, or cannot stop you, let you help yourself
	var own := id == 1
	# (whoever has the papers for somebody has the run of their pockets, whether they walk along or not; but not from across the town)
	var far: bool = who.get("yours", false) and not _beside()
	var open: bool = own or who["follows"] or not who["alive"] or game.args.has("god") or above or who.get("yours", false) and not far
	moves = open  # (then the belt below takes things as well)
	var v: Array = things(id) if open and not own else who["bag"]
	var step := PX + UI.GAP
	if not own:
		var a := Rect2(r.position, Vector2(8.0 * step + 13.0, 3.0 * step + 34.0))
		UI.rack(self, a, "Pockets", "Carries " + UI.load_of(v), "¤%.2f" % who["coins"])
		var g := a.position + Vector2(7, 27)
		if open:
			grid(id, g, 0, mini(v.size(), 24), 8, PX, "me")
		else:
			for i in mini(v.size(), 24):
				var b := Rect2(g + Vector2((i % 8) * step, (i / 8) * step), Vector2(PX, PX))
				var k := "their/%d" % i
				UI.slot(self, b, false, warm(k) > 0.3)
				UI.stack(self, b, v[i], world)
				hot(k, b, Callable())
				if over == k and v[i] is Dictionary:
					_card = [v[i], ("It belongs to %s. %s" % [who["given"], ArmsPage.mind_of(self, v[i])]).strip_edges()]
		for i in range(v.size(), 24):
			UI.stud(self, Rect2(g + Vector2((i % 8) * step, (i / 8) * step), Vector2(PX, PX)))
	# what one carries oneself, to pass things across; or why not
	var m := Rect2((r.position.x if own else r.end.x - 463.0), r.position.y, 463, 238)
	if open:
		UI.rack(self, m, "Pack", "You carry " + UI.load_of(things("me")), "¤%.2f" % game.hud.me.get("coins", 0.0))
		var g := m.position + Vector2(7, 27)
		grid("me", g, 9, 27, 9, PX, id if not own else null)
		var b := g + Vector2(0, 3.0 * step + 7.0)
		grid("me", b, 0, 9, 9, PX, id if not own else null)
		for i in 9:
			UI.text(self, b + Vector2(i * step + 3.0, 10.5), str(i + 1), 10, Color("2aa583"), "label")
		if not own:
			var tips := [["Shift-click", "passes a stack across"], ["Right-click", "takes half of it"]]
			for i in tips.size():
				_advice(r.position + Vector2(2, 3.0 * step + 34.0 + 24.0 + i * 18.4), tips[i])
	else:
		var c := UI.snap(Rect2(m.position, Vector2(m.size.x, 3.0 * step + 34.0)))
		draw_rect(c, LINE_DEAD)
		UI.frame(self, c, Color("05281f"), 1.0)
		UI.emblem(self, c.position + Vector2(38, 40), "palm", 34.0)
		UI.lit(self, c.position + Vector2(70, 34), "Too far off for that" if far else "Not yours to take", 16, NAME, "label")
		para(c.position + Vector2(70, 40), "It has that about it, wherever it is. Go to it, or have it come along." if far else "Whoever walks with you shares what they carry, and from the dead one simply takes it. With anybody else it is trade, a gift, or trouble.", c.size.x - 92.0, 15, SUB, 4)
	if _card is Array and _card[1] == "" and not own:
		# (one of theirs, or one of yours: what they make of it)
		_card[1] = ArmsPage.mind_of(self, _card[0])
	var used := 252.0 if open else 3.0 * step + 48.0
	_goods(Rect2(r.position + Vector2(0, used), r.size - Vector2(0, used)), whole)


func _advice(p: Vector2, t: Array) -> void:
	UI.text(self, p, t[0], 13, Color("3fd0a4"), "bold")
	UI.text(self, p + Vector2(UI.width(t[0], 13, "bold") + 5.0, 0), t[1], 13, Color("5f9f8d"))


## All of it once more, line by line: what it is, what state it is in, and what it is worth.
func _goods(r: Rect2, whole: Rect2) -> void:
	var v := []
	var sum := 0.0
	for s in who["bag"]:
		if s is Dictionary:
			v.append([s, s["kind"]])
	for w: Dictionary in who["wear"]:
		if w.has("item"):
			v.append([w["item"], "worn"])
	for q: Array in v:
		sum += q[0]["value"] * q[0]["n"]
	var h := UI.heading(self, r.position, "All they have, worth ¤%.2f" % sum if id != 1 else "All you have, worth ¤%.2f" % sum, r.size.x)
	if v.is_empty():
		UI.text(self, r.position + Vector2(2, h + 14), "Nothing at all, not even a shirt.", 15, UI.DIM)
		return
	var half := (r.size.x - 12.0) * 0.5
	rows("goods", Rect2(r.position + Vector2(0, h), r.size - Vector2(0, h)), ceili(v.size() * 0.5), 43.4, func(row: int, b: Rect2):
		for j in 2:
			if row * 2 + j >= v.size():
				break
			var s: Dictionary = v[row * 2 + j][0]
			var c := _line(Rect2(b.position + Vector2(j * (half + 12.0), 0), Vector2(half, b.size.y)))
			var q := _cell(c)
			var t := UI.pic(s, world, q.size.x - 4.0)
			if t:
				draw_texture_rect(t, q.grow(-2.0), false)
			UI.text(self, c.position + Vector2(43, 16.4), "%s%s" % [UI.titled(s["name"]), " ×%d" % s["n"] if s["n"] > 1 else ""], 15, NAME, "label", 0, half - 130)
			var word: String = v[row * 2 + j][1]
			if s["max"] == 1:
				word += ", " + ["as good as new", "well kept", "the worse for wear", "in a bad way", "ruined"][clampi(s["q"], 1, 5) - 1]
			if s["info"] != "":
				word += ", " + String(s["info"])
			UI.text(self, c.position + Vector2(43, 32.6), word, 13, SUB, "text", 0, half - 130)
			UI.text(self, Vector2(c.end.x - 9, c.get_center().y + 5), "¤%.2f" % (s["value"] * s["n"]), 14, MONEY, "label", 2), false)
	pager("goods", whole, 3)


# ------------------------------------------------------------- what they are

func _life(r: Rect2) -> void:
	var w := 556.0
	var y := r.position.y
	y += UI.heading(self, r.position, "What there is to tell", w)
	y += _told(Rect2(r.position.x, y, w, 0), "news", who["story"], INK) + 16.0
	if who["dream"] != "":
		y += UI.heading(self, Vector2(r.position.x, y), "Hopes", w, UI.ROSE)
		y += _told(Rect2(r.position.x, y, w, 0), "purpose", sentence(who["dream"]) + ".", Color("ffc4d8")) + 16.0
	# family first, and then whoever else there is
	var known := _known()
	var near: Array = known.filter(func(t): return t["kin"] in FAMILY) + known.filter(func(t): return not t["kin"] in FAMILY)
	if not near.is_empty():
		y += UI.heading(self, Vector2(r.position.x, y), "Nearest to them", w)
	for i in mini(near.size(), int((r.end.y - y) / 43.4)):
		_tie(Rect2(r.position.x, y + i * 43.4, w, 43.4), near[i], "near%d" % i)
	# and what can be put in a word
	var v := [["hourglass", "Age", str(int(who["age"])), NAME] if not who["droid"] else ["droid", "Make", who["model"], NAME], ["town", "Town", who["town"], NAME], ["figure", "Height", _height(), NAME], ["coin", "Purse", "¤%.2f" % who["coins"], MONEY]]
	if who["role"] != "child":
		v.insert(1, ["toolbox", "Work", sentence(who["role"]), NAME])
	for l: Array in [
		["heart", "Married to", who["partner"], UI.ROSE, who["partner"] != ""], ["newcomer", "Expecting", "a child", UI.ROSE, who["expecting"]], ["wanted", "Wanted", "¤%.2f" % who["wanted"], UI.AMBER, who["wanted"] > 0.5],
		["company", "Walks with", "you", NAME, who["follows"]], ["chained", "On a chain", "yours", UI.AMBER, who["collared"]], ["spark", "Favourite", "yours", UI.AMBER, who["favourite"]],
	]:
		if l[4]:
			v.append(l)
	var x := r.position.x + w + 24.0
	y = r.position.y + UI.heading(self, Vector2(x, r.position.y), "In a word", r.end.x - x)
	for i in v.size():
		var b := UI.snap(Rect2(x, y + i * 36.0, r.end.x - x, 34))
		draw_rect(b, LINE if i % 2 == 0 else LINE_LOW)
		UI.sign_at(self, Vector2(b.position.x + 19, b.get_center().y), v[i][0], 20.0, tone_of(v[i][0]))
		UI.text(self, Vector2(b.position.x + 40, b.get_center().y + 5), v[i][1], 14, SUB)
		UI.text(self, Vector2(b.end.x - 10, b.get_center().y + 5), v[i][2], 15, v[i][3], "label", 2, b.size.x - 126.0)


## A few sentences on green glass, with a picture beside them. Returns the height it took.
func _told(r: Rect2, icon: String, s: String, tone: Color) -> float:
	var v := UI.flow(s, 17, r.size.x - 82.0)
	r = UI.snap(Rect2(r.position, Vector2(r.size.x, maxf(v.size() * 24.0 + 20.0, 60.0))))
	draw_rect(r, LINE)
	var q := UI.snap(Rect2(r.position + Vector2(9, 9), Vector2(42, 42)))
	draw_rect(q, UI.BLACK)
	UI.frame(self, q, Color("0a4a3a"), 1.0)
	UI.emblem(self, q.get_center(), icon, 28.0)
	var top := r.position.y + (r.size.y - v.size() * 24.0) * 0.5
	for i in v.size():
		UI.text(self, Vector2(r.position.x + 66, top + 17.5 + i * 24.0), v[i], 17, tone)
	return r.size.y


func _mind(r: Rect2) -> void:
	var alive: bool = who["alive"]
	var fate: Dictionary = who["fate"]
	var kept := PackedStringArray()
	for q: Array in [["god", "God mode"], ["paused", "paused"], ["sated", "no hunger"]]:
		if fate[q[0]]:
			kept.append(q[1])
	var w := (r.size.x - 20.0) * 0.5
	var x := r.position.x + w + 20.0
	var h := 28.0
	var y := r.position.y + UI.heading(self, r.position, "%s%s" % ["Needs" if alive else "What they needed", ": " + ", ".join(kept) if kept.size() > 0 else ""], w)
	var needs: Array = who["needs"]
	var line := 0
	if who["droid"]:
		_gauge(Rect2(r.position.x, y, w, h), 0, "cell", "Cell", who["charge"], UI.tone(who["charge"]))
		line = 1
	for i in needs.size():
		var v: float = needs[i]["v"]
		if who["droid"] and needs[i]["name"] in NOT_THEIRS:
			continue
		_gauge(Rect2(r.position.x, y + line * h, w, h), line, Hud.NEEDS[i][1], UI.titled(needs[i]["name"]), v, UI.tone(v))
		line += 1
	y += line * h + 12.0
	y += UI.heading(self, Vector2(r.position.x, y), "Company", w)
	_gauge(Rect2(r.position.x, y, w, h), 0, "company", "Sociable", who["warm"], "ice")
	_gauge(Rect2(r.position.x, y + h, w, h), 1, "lonely", "Had enough", who["crowded"], "red" if who["crowded"] > 0.6 else "amber")
	y += 2.0 * h
	var moods: Array = who["moods"]
	var top := r.position.y + UI.heading(self, Vector2(x, r.position.y), "Feelings, now mostly %s" % who["mood"] if alive else "What they felt last", w)
	for i in moods.size():
		var n: String = moods[i]["name"]
		var v: float = moods[i]["v"]
		_gauge(Rect2(x, top + i * h, w, h), i, FEELS.get(n, "fair"), n.capitalize(), v, "green" if n in PLEASANT else ("red" if n in HARD else "amber"), v < 0.03)
	var p: Dictionary = who["plight"]
	if p.is_empty() or p["sure"] < 0.05:
		y = maxf(y, top + moods.size() * h) + 12.0
		ArmsPage.sore(self, Rect2(r.position.x, y, r.size.x, r.end.y - y))
		return
	# held against their will, and beginning to see it
	y = maxf(y, top + moods.size() * h) + 12.0
	y += UI.heading(self, Vector2(r.position.x, y), "Thinks they are being held", r.size.x, UI.RED)
	_gauge(Rect2(r.position.x, y, w, h), 0, "cuffs", "Sure of it", p["sure"], "red")
	_gauge(Rect2(x, y, w, h), 0, "clear", "Hope", p["hope"], "green")
	var why := []
	for q: Dictionary in p["signs"]:
		if absf(q["v"]) > 0.12:
			why.append("%s%s (%+.1f)" % ["" if q["v"] > 0.0 else "but ", q["text"], q["v"]])
	para(Vector2(r.position.x + 2, y + h - 1.0), sentence("; ".join(why)) + (". They blame %s." % p["by"] if p["by"] != "" else "."), r.size.x - 4, 14, Color("ffc2cc"), 3)


func _flesh(r: Rect2, whole: Rect2) -> void:
	# on a scanner, facing one
	var f := UI.snap(Rect2(r.position, Vector2(222, r.size.y - 82.0)))
	draw_rect(f, Color("02120e"))
	for i in range(1, int(f.size.y / 22.0) + 1):
		UI.hair(self, Rect2(f.position.x, f.position.y + i * 22.0 - 5.0, f.size.x, 1), Color(UI.GLOW, 0.06))
	for i in range(1, int(f.size.x / 22.0) + 1):
		UI.hair(self, Rect2(f.position.x + i * 22.0 - 10.0, f.position.y, 1, f.size.y), Color(UI.GLOW, 0.05))
	_scan(f.get_center() + Vector2(0, 2), f.size.y / 108.0)
	var sweep := fposmod(age * 0.36, 1.35)
	if sweep < 1.0 and who["alive"]:
		UI.hair(self, Rect2(f.position.x, f.position.y + f.size.y * sweep, f.size.x, 1.2), Color(UI.GLOW, 0.45))
	UI.frame(self, f, UI.EDGE, 1.0)
	for i in 2:
		var b := UI.snap(Rect2(f.position.x, f.end.y + 10.0 + i * 36.0, f.size.x, 34))
		draw_rect(b, LINE if i == 0 else LINE_LOW)
		UI.emblem(self, Vector2(b.position.x + 19, b.get_center().y), ["figure", "warmth"][i], 20.0)
		UI.text(self, Vector2(b.position.x + 40, b.get_center().y + 5), ["Height", "Heat"][i], 14, SUB)
		UI.text(self, Vector2(b.end.x - 10, b.get_center().y + 5), [_height(), "%.1f°" % who["heat"]][i], 15, NAME, "label", 2)
	var x := f.end.x + 18.0
	var w := r.end.x - x
	var y := r.position.y + UI.heading(self, Vector2(x, r.position.y), "Signs of life", w)
	var half := (w - 14.0) * 0.5
	var life := 1.0 if who["alive"] else 0.0
	var v := [
		["bleeding", "Blood", who["blood"], UI.tone(clampf((who["blood"] - 0.35) / 0.65, 0.0, 1.0))], ["windy", "Breath", who["wind"] * life, ""], ["bulb", "Wits", who["wits"] * life, ""], ["warmth", "Warmth", clampf(1.0 - absf(who["heat"] - 37.0) / 4.0, 0.0, 1.0), ""],
		["pain", "Pain", who["pain"], "amber"], ["poison", "Poison", who["toxin"], "amber"], ["drunk", "Drink", who["drunk"], "amber"], ["sick", "Illness", who["ill"], "red"],
	]
	for i in v.size():
		# (the second four are none of them good, and dark while there is nothing of them)
		_gauge(Rect2(x + (i / 4) * (half + 14.0), y + (i % 4) * 34.0, half, 34), i % 4, v[i][0], v[i][1], v[i][2], v[i][3] if v[i][3] != "" else UI.tone(v[i][2]), i >= 4 and v[i][2] < 0.03)
	y += 4.0 * 34.0 + 12.0
	var hurts: PackedStringArray = who["hurts"]
	y += UI.heading(self, Vector2(x, y), "What is wrong with them", w, UI.GLOW if hurts.is_empty() else UI.AMBER)
	if hurts.is_empty():
		var b := _line(Rect2(x, y, w, 43.4))
		UI.emblem(self, _cell(b).get_center(), "tick", 20.0)
		UI.text(self, b.position + Vector2(46, 25), "Not a mark on them.", 15, NAME, "label")
		return
	rows("hurts", Rect2(x, y, w, r.end.y - y), hurts.size(), 31.0, func(i: int, c: Rect2):
		var b := UI.snap(Rect2(c.position, Vector2(w, 28)))
		draw_rect(b, Color("3a0616"))
		UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.RED)
		UI.emblem(self, b.position + Vector2(20, 14), _ail(hurts[i]), 18.0)
		UI.text(self, b.position + Vector2(38, 19), sentence(hurts[i]), 15, Color("ffc2cc"), "text", 0, w - 48.0), false)
	if hurts.size() * 31.0 > r.end.y - y:
		pager("hurts", whole)


static func _ail(s: String) -> String:
	for q: Array in AILS:
		if s.contains(q[0]):
			return q[1]
	return "sick"


## The body as a scanner sees it: green where it is whole, then amber, then red. How badly each part
## is hurt is read out of the list beside it.
func _scan(c: Vector2, k: float) -> void:
	var harm := [0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
	for s: String in who["hurts"]:
		var at := _part(s)
		if at >= 0:
			harm[at] = minf(harm[at] + (1.0 if s.begins_with("missing") else DEPTHS.get(s.get_slice(" ", 0), 0.0)), 1.0)
	var alive: bool = who["alive"]
	for i in harm.size():
		var v: float = harm[i]
		var col := UI.GLOW.lerp(UI.AMBER, clampf(v * 3.0, 0.0, 1.0)).lerp(UI.RED, clampf(v * 1.8 - 0.3, 0.0, 1.0))
		if not alive and v < 0.05:
			col = UI.STEEL
		var blink := 1.0 if v < 0.55 or not alive else 0.65 + 0.35 * sin(age * 8.0)
		for q: Array in BAG.FIGURE[i]:
			var p := PackedVector2Array()
			for a: Vector2 in q:
				p.append(c + a * k)
			draw_colored_polygon(p, Color(col, (0.28 + 0.25 * clampf(v * 2.0, 0.0, 1.0)) * blink))
			p.append(p[0])
			draw_polyline(p, Color(col, 0.95 * blink), 1.5, true)
	if alive:
		draw_circle(c + Vector2(3.0, -16.6) * k, 3.2 + 2.2 * pow(absf(sin(age * 3.4)), 6.0), Color(UI.RED, 0.9), true, -1, true)


## Which piece of the drawing a wound is on: head, trunk, and then what is on the left of the page,
## which is their right, since they face one.
static func _part(s: String) -> int:
	var w := s.get_slice(" to the ", 1) if s.contains(" to the ") else (s.trim_prefix("missing ") if s.begins_with("missing ") else "")
	if w == "":
		return -1
	if w.contains("eye") or w.begins_with("head") or w.begins_with("neck"):
		return 0
	if w.contains("arm") or w.contains("hand"):
		return 2 if w.begins_with("right") else 3
	if w.contains("thigh") or w.contains("shin") or w.contains("foot"):
		return 4 if w.begins_with("right") else 5
	return 1


## Everybody they know, each of them once. (Somebody can be family, and noted down as a friend
## besides: then it is the family that counts.)
func _known() -> Array:
	var by := {}
	for t: Dictionary in who["ties"]:
		if not by.has(t["id"]) or (t["kin"] in FAMILY and not by[t["id"]]["kin"] in FAMILY):
			by[t["id"]] = t
	return by.values()


func _ties(r: Rect2, whole: Rect2) -> void:
	var v := _known()
	if v.is_empty():
		nothing(r, "people", "Nobody at all.")
		return
	var x := 336.0
	var step := (r.size.x - x) / 4.0
	UI.text(self, r.position + Vector2(46, 12), "WHO, AND WHAT THEY ARE TO THEM", 12, UI.DIM, "label")
	for j in 4:
		UI.text(self, r.position + Vector2(x + j * step, 12), ["LIKES", "TRUSTS", "LOVES", "FEARS"][j], 12, UI.DIM, "label")
	rows("ties", Rect2(r.position + Vector2(0, 20), r.size - Vector2(0, 20)), v.size(), 43.4, func(i: int, b: Rect2):
		var t: Dictionary = v[i]
		var c := _tie(b, t, "tie%d" % i, x)
		for j in 4:
			var n: float = t[["like", "trust", "love", "fear"][j]]
			var q := Rect2(c.position.x + x + j * step, c.get_center().y - 7.0, step - 50.0, 14)
			if j < 2:
				UI.either(self, q, n)
			else:
				UI.bar(self, q, n, "red" if j == 2 else "amber")
			UI.text(self, Vector2(q.end.x + 34.0, c.get_center().y + 5.0), str(roundi(n * 100.0)), 13, (UI.TEXT if n >= 0.0 else UI.RED) if absf(n) > 0.004 else PALE, "label", 2), false)
	pager("ties", whole)


## Somebody they know, and what that person is to them. Pressed, it is that person one looks into.
func _tie(b: Rect2, t: Dictionary, k: String, room := 0.0) -> Rect2:
	var alive: bool = t["alive"]
	var kin: String = t["kin"]
	var c := _line(b, 1 if alive else 0, warm(k) > 0.3)
	var sign_name: String = KIN.get(kin, "lonely") if alive else "bounty"
	UI.sign_at(self, _cell(c, alive).get_center(), sign_name, 21.0, tone_of(sign_name), 1.0 if alive else 0.7)
	var wide := (room if room > 0.0 else c.size.x) - 56.0
	UI.text(self, c.position + Vector2(43, 16.4), sentence(t["name"]), 15, NAME if alive else PALE, "label", 0, wide)
	var word := "somebody they know" if kin == "None" else kin.to_lower()
	UI.text(self, c.position + Vector2(43, 32.6), word if alive else word + ", dead", 13, SUB if alive else PALE, "text", 0, wide)
	hot(k, b, _sit.bind(t["id"]), "Look into them")
	return c


func _skills(r: Rect2) -> void:
	var h := UI.heading(self, r.position, "What they are good at" if who["alive"] else "What they were good at", r.size.x)
	var v: Array = who["skills"]
	var half := (r.size.x - 12.0) * 0.5
	var per := ceili(v.size() * 0.5)
	var pitch := minf((r.size.y - h - 24.0) / maxi(per, 1), 56.0)
	for i in v.size():
		var name: String = v[i]["name"]
		var n: float = v[i]["v"]
		var able := n >= 0.2
		var b := _line(Rect2(r.position + Vector2((i / per) * (half + 12.0), h + (i % per) * pitch), Vector2(half, pitch)), 1 if able else 0)
		var q := _cell(b, able)
		UI.emblem(self, q.get_center(), BAG.SKILL_SIGNS.get(name.to_lower(), "medal"), q.size.y * 0.68, 1.0 if able else 0.6)
		var x := q.end.x + 12.0
		UI.text(self, Vector2(x, b.position.y + 20), name.capitalize(), 15, NAME if able else PALE, "label", 0, half - 120)
		UI.text(self, Vector2(b.end.x - 12, b.position.y + 20), str(roundi(n * 100.0)), 15, UI.TEXT if able else PALE, "label", 2)
		UI.bar(self, Rect2(x, b.end.y - 21.0, b.end.x - 12 - x, 13), n * clampf((age - _turned - 0.05 - i * 0.02) / 0.35, 0.0, 1.0), "green")
	if who["alive"]:
		UI.text(self, Vector2(r.position.x + 2, r.position.y + h + per * pitch + 14.0), "Doing a thing is how one gets better at it.", 14, UI.DIM)


# ------------------------------------------------------------- what they keep in their heads

func _memory(r: Rect2, whole: Rect2) -> void:
	var v: Array = who["memory"]
	if v.is_empty():
		nothing(r, "disk", "Nothing worth keeping, or nothing they will admit to.")
		return
	var h := UI.heading(self, r.position, "What they remember" if who["alive"] else "What they remembered", r.size.x)
	rows("mem", Rect2(r.position + Vector2(0, h), r.size - Vector2(0, h)), v.size(), 56.0, func(i: int, b: Rect2):
		var m: Dictionary = v[i]
		var c := _line(b, 1 if m["sure"] > 0.35 else 0)
		var good: bool = m["feel"] > 0.2
		var bad: bool = m["feel"] < -0.2
		UI.emblem(self, _cell(c).get_center(), "fun" if good else ("heartbreak" if bad else "bulb"), 28.0, 1.0 if good or bad else 0.6)
		UI.saying(self, c.position.x + 60, c.get_center().y, sentence(m["text"]), 15, 20.0, c.size.x - 230.0, INK.darkened(0.45 * (1.0 - m["sure"])))
		_when(c, m["days"], m["from"]), false)
	pager("mem", whole)


## How long ago, and from whom, at the right end of a line.
func _when(c: Rect2, days: float, from: String) -> void:
	var s := "today" if days < 1.0 else ("yesterday" if days < 2.0 else ("%d days ago" % int(days) if days < 60.0 else ("%d years ago" % int(days / 48.0) if days >= 96.0 else "a year ago")))
	var y := c.get_center().y + 5.0
	if from != "":
		UI.text(self, Vector2(c.end.x - 12, y + 9.0), "from %s" % from, 13, PALE, "text", 2, 156.0)
		y -= 9.0
	UI.text(self, Vector2(c.end.x - 12, y), s, 13, SUB, "label", 2)


## What they could find again: where, what for, how well they know it, and who told them.
func _places(r: Rect2, whole: Rect2) -> void:
	var v: Array = who["places"] + who["seen"]
	for q: Dictionary in who["dreads"]:
		q["dread"] = true
		v.push_front(q)
	if v.is_empty():
		nothing(r, "map", "They could not find their way to anything.")
		return
	UI.text(self, r.position + Vector2(2, 13), "What they know of where things are. Going over it again makes it firmer; leaving it wears it away.", 14, UI.DIM, "text", 0, r.size.x)
	rows("places", Rect2(r.position + Vector2(0, 22), r.size - Vector2(0, 22)), v.size(), 43.4, func(i: int, b: Rect2):
		var q: Dictionary = v[i]
		var bad: bool = q.has("dread")
		var what: String = q["what"]
		var c := _line(b)
		if bad:
			draw_rect(c, Color("3a0616"))
		var sign_name := "warn" if bad else ("lonely" if what.begins_with("last seen") else ("homestead" if q["name"] == "home" else ("box" if what == "to pick up" else ("wild" if what == "to gather from" else "pin"))))
		UI.emblem(self, _cell(c).get_center(), sign_name, 21.0)
		UI.text(self, c.position + Vector2(43, 16.4), sentence(q["name"]), 15, NAME if not bad else Color("ffb0bc"), "label", 0, 430)
		UI.text(self, c.position + Vector2(43, 32.6), "%s, %s" % [what, q["way"]] if what != "" else q["way"], 13, SUB if not bad else LACK, "text", 0, 430)
		var g := Rect2(c.position.x + 494, c.get_center().y - 7, 130, 14)
		UI.bar(self, g, q["firm"], "ice")
		UI.text(self, Vector2(g.end.x + 36, c.get_center().y + 5), str(roundi(q["firm"] * 100.0)), 13, UI.TEXT, "label", 2)
		UI.text(self, Vector2(g.end.x + 60, c.get_center().y + 5), "%s%s" % ["%d times" % q["times"] if q["times"] > 1 else "once", ", from %s" % q["from"] if q["from"] != "" else ""], 14, SUB, "text", 0, c.end.x - g.end.x - 70)
		if g.grow(6).has_point(mouse):
			_tip = "how sure they are of it: %d%%" % int(q["firm"] * 100), false)
	pager("places", whole)


## Only what they have told themselves: a mind of their own writes here.
func _journal(r: Rect2, whole: Rect2) -> void:
	if _book.is_empty():
		_book = world.journal(id)
	var y := r.position.y
	var plan: Array = _book.get("plan", [])
	if plan.size() > 0:
		y += UI.heading(self, Vector2(r.position.x, y), "Means to", r.size.x, UI.AMBER)
		for i in mini(plan.size(), 5):
			var b := UI.snap(Rect2(r.position.x, y, r.size.x, 34.0 if UI.width(plan[i], 15) < r.size.x - 64.0 else 52.0))
			draw_rect(b, Color("2a1b06"))
			UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.AMBER)
			UI.emblem(self, Vector2(b.position.x + 21, b.get_center().y), "purpose", 18.0)
			UI.saying(self, b.position.x + 42, b.get_center().y, sentence(plan[i]), 15, 20.0, r.size.x - 60.0, Color("ffd9a0"))
			y = b.end.y + 3.0
		y += 12.0
	var v: Array = _book.get("notes", [])
	if v.is_empty():
		nothing(Rect2(r.position.x, y, r.size.x, r.end.y - y), "pen", "An empty book. People write in it when a language model does their thinking, or when somebody says something worth keeping.")
		return
	y += UI.heading(self, Vector2(r.position.x, y), "Has written", r.size.x)
	rows("jot", Rect2(r.position.x, y, r.size.x, r.end.y - y), v.size(), 56.0, func(i: int, b: Rect2):
		var m: Dictionary = v[i]
		var c := _line(b)
		draw_rect(Rect2(c.position, Vector2(4, c.size.y)), UI.AMBER.lerp(UI.FAINT, 1.0 - m["weight"]))
		UI.saying(self, c.position.x + 18, c.get_center().y, sentence(m["text"]), 15, 20.0, c.size.x - 140.0, INK)
		_when(c, m["days"], ""), false)
	pager("jot", whole)
