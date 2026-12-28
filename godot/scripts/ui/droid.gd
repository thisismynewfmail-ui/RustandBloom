extends DroidPage
## One android, from head to foot. In the middle of the left side it stands behind glass, with a place round it for each of its
## six parts, and under it whatever there is to hang on it instead; then what one carries oneself, and what can be read of it;
## and on the right who it is, how it is, and what it can be told to do. A part is taken hold of and let go again: until it has
## somewhere to go it has not come off, for whatever comes off is worth a grade less from then on.

## The pages under the pack, and their pictures.
const TABS := [["Able", "medal"], ["Parts", "part"], ["Bag", "knapsack"], ["Past", "hourglass"], ["Make", "doc"]]
const GLASS := Vector2(252, 452)  # what the figure stands behind
const BIG := 78.0  # a place on the figure
const PX := 47.95  # and one for anything else
## Each place: what the library calls it, at which side of the glass, and how far down. Their right is at the left of the page,
## since they face one.
const PLACES := [["head", 0, 0.0], ["right_arm", 0, 146.0], ["right_leg", 0, 292.0], ["torso", 1, 0.0], ["left_arm", 1, 146.0], ["left_leg", 1, 292.0]]
const JOINT := {"head": 0, "torso": 1, "left_arm": 2, "right_arm": 3, "left_leg": 4, "right_leg": 5}  # (`droid_joints`)
## What it can be told: what the library calls that, the word on the key, its picture, and what is said of it.
const BIDS := [
	["follow", "Follow", "newcomer", "It comes along, and keeps up as well as it can"], ["wait", "Wait here", "hourglass", "It stays where it is until it is told something else"],
	["home", "Go home", "homestead", "Back to where it lives, and to whatever it does there"], ["work", "Work here", "toolbox", "It has work in this house from now on. The wages are yours"],
]
## What one's own can be sent out for by a single press; anything else has somebody at the end of it (`_errand`).
const FETCH := "It goes to whoever has something to eat to sell, and comes home with it"
const ABLE := [["speed", "Pace"], ["lift", "Lifts"], ["deft", "Fine work"], ["hit", "A blow"], ["sight", "Sight"], ["hearing", "Hearing"]]
const WORTH := ["finished", "hardly more than a frame", "failing", "worn", "sound", "as good as new"]

var id := 0
var who := {}
var tab := 0
var words := ""  # what it is to be called, while somebody is writing that
var naming := false
var sending := false  # is there somebody being picked for it to go to?
var whom := []  # those there are, as the library has them
var to := 0
var line := ""  # and what it is to say there
var _writes := false  # is the cursor to go into that line as soon as there is one?
var _t := 0.0


func begin(o: Dictionary) -> void:
	keeps = "desk"  # the consoles and the belt stay, and the world goes on:
	moves = true  # and the belt is a rack like the pack
	id = int(o.get("id", 0))
	tab = clampi(int(o.get("tab", 0)), 0, TABS.size() - 1)
	_glass_for(GLASS)
	_look()
	if who.is_empty():
		close.call_deferred()
		return
	world.droid_attend(id, true)


## (Whatever is on the cursor has never left its place, so there is nothing to put back.)
func finish() -> void:
	super()
	world.droid_attend(id, false)


func _look() -> void:
	who = world.droid(id)
	if not who.is_empty():
		_sit(id if who["in_sight"] else 0, who["tall"])
	stale()


func _process(dt: float) -> void:
	super(dt)
	_t -= dt
	if _t <= 0.0:
		_t = 0.4
		_look()


## The key that opened it shuts it again, and the one for talking talks.
func key(e: InputEventKey) -> bool:
	if typing():
		if e.keycode == KEY_ESCAPE:
			naming = false
			sending = false
			return true
		return false
	if super(e):
		return true
	if e.is_action("other"):
		close()
		return true
	if e.is_action("use") and not who.is_empty() and who["alive"]:
		_talk()
		return true
	return false


# ------------------------------------------------------------- the page

func paint() -> void:
	dim(0.3)
	var r := middle(1452, 742)
	if who.is_empty():
		nothing(sheet(r, "Nobody", "droid", "lamp_red"), "part_head", "There is nobody left in it.")
		return
	var awake: bool = who["on"] and who["boot"] <= 0.0
	var q := sheet(r, UI.cut(who["given"]), "droid", "lamp_green" if awake else "lamp_red")
	r.position = q.position - Vector2(23, 24)  # (it slides in, and everything on it with it)
	_figure(Rect2(q.position, Vector2(440, q.size.y)))
	var x := q.position.x + 452.0
	_pack(Rect2(x, q.position.y, 463, 238))
	tabs("t", Rect2(x, q.position.y + 250, 463, 34), TABS, tab, func(i): tab = i)
	var z := Rect2(x, q.position.y + 292, 463, q.end.y - q.position.y - 292)
	match tab:
		0: _can(z)
		1: _parts(z)
		2: _carries(z)
		3: _past(z)
		4: _make(z)
	_who(Rect2(x + 475.0, q.position.y, q.end.x - x - 475.0, q.size.y))
	_foretell()


## What would come of letting go of it here: said beside the pointer before it is done, for it cannot be undone.
func _foretell() -> void:
	var at := over.get_slice("/", 1)
	if held.is_empty() or not over.get_slice("/", 0) in ["part", "row", "me", "spare"] or _lifted() == at:
		return
	var from := _lifted()
	var words := ""
	if over.begins_with("part/") or over.begins_with("row/"):
		var no := _would(at)
		if no != "":
			words = no if no != "." else "That is not a part of anybody."
		elif from != "":
			words = "Out of one socket and into the other: that costs it a grade%s." % (", and the one that is there as well" if who["parts"].has(at) else "")
		elif who["parts"].has(at):
			words = "The %s that is there comes off for it, a grade the worse, and goes into your bag." % DroidCard.called(at)
	elif from != "":
		words = "Off with it: it loses a grade%s." % (", and everything that hangs on it comes along" if from == "torso" else "")
	if words != "":
		UI.hint(self, mouse + Vector2(12, 14), words)


# ------------------------------------------------------------- what is fitted

func _figure(r: Rect2) -> void:
	var g := UI.panel(self, r, "Fitted")
	draw_rect(g, Color("010c0a"))
	var f := UI.snap(Rect2(g.position + Vector2((g.size.x - GLASS.x) * 0.5, 3), GLASS))
	_behind_glass(f, "%s is %s" % [who["given"], who["where"]] if who["where"] != "" else "Too far off to be seen")
	var at: PackedVector3Array = world.droid_joints(id) if _there else PackedVector3Array()
	for p: Array in PLACES:
		_place(p, f, g, at)
	_spare(Rect2(g.position.x + 3.0, f.end.y + 9.0, g.size.x - 6.0, g.end.y - f.end.y - 11.0))


## One of the six: what is there, how good that is, and a line to where it goes on. If there is nothing, that is in red; and if
## what the cursor holds would go there, the edge of it breathes.
func _place(p: Array, f: Rect2, g: Rect2, joints: PackedVector3Array) -> void:
	var at: String = p[0]
	var k := "part/" + at  # (with a stroke in it, it answers when the button goes DOWN, and can be dropped on)
	var left: bool = p[1] == 0
	var b := UI.snap(Rect2(g.position.x + 4.0 if left else g.end.x - BIG - 4.0, f.position.y + 2.0 + p[2], BIG, BIG))
	var s = who["parts"].get(at)
	var can: bool = who["sockets"].has(at)
	var fits := can and _lifted() != at and _would(at) == ""
	var tone: Color = s["hue"] if s is Dictionary else (UI.RED if can else UI.FAINT)
	if joints.size() == 6 and (can or s != null):
		var to := _on_glass(f, joints[JOINT[at]])
		if f.grow(-2.0).has_point(to):
			var from := Vector2(b.end.x if left else b.position.x, b.get_center().y)
			var edge := Vector2(f.position.x + 9.0 if left else f.end.x - 9.0, from.y)
			var ink := Color(tone.lightened(0.2), 0.85 if warm(k) > 0.2 or fits else 0.5)
			draw_polyline(PackedVector2Array([from, edge, to]), Color(0, 0.03, 0.05, 0.45), 3.4, true)
			draw_polyline(PackedVector2Array([from, edge, to]), ink, 1.4, true)
			draw_circle(to, 3.4 if s is Dictionary else 4.6 + 1.2 * sin(age * 5.0), ink, s is Dictionary, -1.0 if s is Dictionary else 1.6, true)
	UI.slot(self, b, false, warm(k) > 0.3)
	var word := ""
	if s is Dictionary:
		UI.stack(self, b, s, world, _lifted() == at)
		word = s["grade_name"]
		if s["askew"]:
			# (a left arm in a right shoulder is still a left arm)
			word = "a %s one" % DroidCard.seat(s).get_slice("_", 0)
			tone = UI.AMBER
	elif can:
		UI.ramp(self, b, Color("3a0616"), Color("1c0309"))
		UI.frame(self, b, Color(UI.RED, 0.6), 1.0)
		UI.icon(self, b.get_center(), DroidCard.SIGN[at], 42.0, Color(UI.RED, 0.55 + 0.15 * sin(age * 3.0)))
		word = "missing" if who.get("pressed", "") == "" else "in the %s" % who["pressed"]
	else:
		UI.stud(self, b)
		word = "no socket"
	if fits:
		UI.halo(self, b, Color(UI.GLOW, 0.16 + 0.12 * sin(age * 6.0)), 8)
		UI.frame(self, b.grow(1.0), Color(UI.GLOW, 0.65 + 0.3 * sin(age * 6.0)), 2.0)
	var c := b.get_center().x
	UI.text(self, Vector2(c, b.end.y + 15.0), DroidCard.called(at).to_upper(), 11, SUB if can or s != null else UI.FAINT, "label", 1)
	UI.text(self, Vector2(c, b.end.y + 30.0), word, 14, tone, "bold", 1, BIG + 8.0)
	var tip := ""
	if not s is Dictionary:
		tip = "%s has no %s." % [who["given"], DroidCard.called(at)] if can else ("That body has no socket for one: it goes %s." % who["goes"] if who["parts"].has("torso") else "There is no body to fit one to.")
		if who.get("pressed", "") != "": tip = "Whatever there was of it is in the %s now. An android factory can cut that open." % who["pressed"]
	hot(k, b, _part.bind(at), tip)
	if over == k and s is Dictionary and held.is_empty():
		_card = [s, _told(at, s)]


## A word about a part in its place: how much it has become its own, and what one would do with it.
func _told(at: String, s: Dictionary) -> String:
	if at == "head":
		return "That is %s. The rest of it can come off." % who["given"]
	var own: float = s["own"]
	var how := "It is its own." if s["mine"] else ("It has got used to it." if own > 0.7 else ("It is getting used to it." if own > 0.3 else "It is a stranger's to it."))
	if who["may"] != "":
		return how
	return how + " Drag it off, or press twice: it loses a grade by that."


## Why the thing on the cursor would not go there, or nothing if it would.
func _would(at: String) -> String:
	if held.is_empty() or not DroidCard.is_part(held["item"]):
		return "."
	if not DroidCard.goes(held["item"], at):
		return "It is not made to go there."
	return "It is broken. No socket will close on it until a works has had it on the bench." if held["item"]["broken"] else ""


## Which place what is on the cursor was lifted off, if it was lifted off them at all. It is still there: a part pays for being
## taken off, so it does not come off before it has somewhere to go.
func _lifted() -> String:
	return str(held["i"]) if not held.is_empty() and str(held["box"]) == "part" else ""


## May one lay a hand on it, and is one near enough? If not, that is said.
func _hands_on() -> bool:
	for k in ["may", "near"]:
		if who[k] != "":
			_heard(who[k], "")
			return false
	return true


## Pressed, or something let go over it.
func _part(at: String) -> void:
	if held.is_empty():
		if not who["parts"].has(at):
			return
		if at == "head":
			_heard("That is %s. One takes everything else off it, and never it off anything." % who["given"] if not who["portable"] else "", "click")
			return
		if not _hands_on():
			return
		if Input.is_key_pressed(KEY_SHIFT):
			_off(at, -1)
			return
		held = {"box": "part", "i": at, "n": 1, "item": who["parts"][at], "new": true}
		game.sound("tick", 0.4)
		return
	var from := _lifted()
	if from != at:
		var no := _would(at)
		if no != "":
			_heard(no if no != "." else "That is not a part of anybody.", "")
		elif from != "":
			_heard(world.droid_shift(id, from, at), "metal")
		else:
			_on(at, held["i"], held["box"] is int)
	held = {}
	_look()


## It goes on. Whatever is in the way comes off first, and is in the bag.
func _on(at: String, slot: int, own: bool) -> void:
	if not _hands_on():
		return
	if who["parts"].has(at):
		if not _heard(world.droid_strip(id, at, -1, false), "servo"):
			return
	_heard(world.droid_fit(id, at, slot, own), "metal")
	_look()


## And off, into that place of the bag, or whichever is free.
func _off(at: String, slot: int) -> void:
	if _hands_on():
		_heard(world.droid_strip(id, at, slot, false), "servo")
	_look()


## A place in the pack or on the belt. (`box_of` would take "part" for the player's own bag.)
func _grab(b: Variant, i: int, send: Variant, half: bool) -> void:
	var from := _lifted()
	if b is int and not _its_pack():
		held = {}
		_heard("What it has on it is for whoever has it to say.", "")
		return
	if from == "":
		if b is int and not held.is_empty() and not held["box"] is int and not who["parts"].has("torso"):
			held = {}
			_heard("There is nothing left of it that could carry that.", "")
			return
		super(b, i, send, half)
		return
	held = {}
	if b is int:
		# (into its own pack, by its own hand, if it has one to do it with)
		if _hands_on():
			_heard(world.droid_strip(id, from, i, true), "servo")
		_look()
		return
	_off(from, i)


## Pressed twice: a part goes on at the first place that would have it, and whatever is fitted comes off.
func twice(k: String) -> bool:
	var what := k.get_slice("/", 0)
	if what == "part":
		# (the first press has taken hold of it)
		held = {}
		if k == "part/head" or not who["parts"].has(k.get_slice("/", 1)):
			return true
		_off(k.get_slice("/", 1), -1)
		return true
	var from := []
	if what == "spare":
		var v := _loose()
		var n := int(k.get_slice("/", 1))
		if n < v.size():
			from = v[n]
	elif what == "me":
		var i := int(k.get_slice("/", 1))
		from = ["me", i, things("me")[i]]
	if from.is_empty() or not DroidCard.is_part(from[2]) or from[2]["somebody"]:
		return false
	held = {}
	var own := DroidCard.seat(from[2])
	var ways: Array = [own] + PLACES.map(func(p): return p[0]).filter(func(p): return p != own)
	for at: String in ways:
		if who["sockets"].has(at) and not who["parts"].has(at) and DroidCard.goes(from[2], at):
			_on(at, from[1], from[0] is int)
			return true
	_heard("There is no place free that it would go in. Drag it onto the one it is to have instead." if not from[2]["broken"] else "It is broken. No socket will close on it until a works has had it on the bench.", "")
	return true


## Every loose part there is to hang on it: those in its own bag, and those in one's own. Whose, which place, and what.
func _loose() -> Array:
	var v := []
	for s: Dictionary in who["spare"]:
		v.append([id, int(s["at"]), s])
	var mine := things("me")
	for i in mine.size():
		if DroidCard.is_part(mine[i]) and not mine[i]["somebody"]:
			v.append(["me", i, mine[i]])
	return v


## Under the figure, what there is to hang on it.
func _spare(r: Rect2) -> void:
	hot("spare/all", r, _into_bag)
	var v := _loose()
	var y := r.position.y + UI.heading(self, r.position, "What there is to fit", r.size.x, UI.GLOW if v.size() > 0 else UI.DIM)
	var no: String = who["may"] if who["may"] != "" else who["near"]
	if no != "":
		UI.emblem(self, Vector2(r.position.x + 9, y + 6), "warn", 15.0)
		UI.text(self, Vector2(r.position.x + 22, y + 11), no, 14, UI.AMBER, "text", 0, r.size.x - 24.0)
		y += 20.0
	if v.is_empty():
		var c := UI.snap(Rect2(r.position.x + 1.0, y, r.size.x - 2.0, minf(r.end.y - y, 96.0)))
		draw_rect(c, LINE_DEAD)
		UI.frame(self, c, Color("05281f"), 1.0)
		UI.icon(self, c.position + Vector2(38, c.size.y * 0.5), "part_arm", 40.0, UI.FAINT)
		para(Vector2(c.position.x + 76, c.get_center().y - 30.0), "Nothing. The scrap works sells loose parts, and they lie about wherever somebody has lost one.", c.size.x - 88.0, 14, UI.DIM, 3)
		return
	var cols := 8
	var px := (r.size.x - UI.GAP * cols) / cols
	var most := cols * maxi(int((r.end.y - y) / (px + UI.GAP)), 1)
	for n in most:
		var b := Rect2(Vector2(r.position.x + 1.0 + (n % cols) * (px + UI.GAP), y + (n / cols) * (px + UI.GAP)), Vector2(px, px))
		if n >= v.size():
			UI.slot(self, b)
			continue
		var k := "spare/%d" % n
		var e: Array = v[n]
		var mine: bool = not held.is_empty() and str(held["box"]) == str(e[0]) and held["i"] is int and held["i"] == e[1]
		UI.slot(self, b, false, warm(k) > 0.3)
		UI.stack(self, b, e[2], world, mine)
		if e[0] is int:
			UI.icon(self, Vector2(b.end.x - 9, b.position.y + 9), "person", 11.0, UI.CYAN)
		hot(k, b, _take_up.bind(e))
		if over == k and held.is_empty():
			_card = [e[2], ("%s carries it. " % who["given"] if e[0] is int else "") + "Drag it onto the figure, or press twice."]


func _take_up(e: Array) -> void:
	if held.is_empty():
		held = {"box": e[0], "i": e[1], "n": 1, "item": e[2], "new": true}
		game.sound("tick", 0.4)
	else:
		_into_bag()


## Let go over the spares: what was fitted goes into the bag.
func _into_bag() -> void:
	var from := _lifted()
	held = {}
	if from != "":
		_off(from, -1)


func _pack(r: Rect2) -> void:
	UI.rack(self, r, "Pack", "You carry " + UI.load_of(things("me")), "¤%.2f" % game.hud.me.get("coins", 0.0))
	var g := r.position + Vector2(7, 27)
	# (with its own pack open below, Shift and a press sends a thing across)
	var to = id if tab == 2 and _its_pack() else null
	grid("me", g, 9, 27, 9, PX, to)
	var b := g + Vector2(0, 3.0 * (PX + UI.GAP) + 7.0)
	grid("me", b, 0, 9, 9, PX, to)
	for i in 9:
		UI.text(self, b + Vector2(i * (PX + UI.GAP) + 3.0, 10.5), str(i + 1), 10, Color("2aa583"), "label")


# ------------------------------------------------------------- what can be read of it

func _can(r: Rect2) -> void:
	var y := r.position.y
	for i in ABLE.size():
		var a: Array = ABLE[i]
		var v: float = who["able"][a[0]]
		DroidCard.ability(self, Rect2(r.position.x, y, r.size.x, 27), i, a[1], who["bars"][a[0]], "nothing" if v <= 0.0 else ("%.1f x" % v if v >= 1.95 else "%d%%" % roundi(v * 100.0)), who["person"])
		y += 27.0
	UI.text(self, Vector2(r.position.x + 92.0 + (r.size.x - 186.0) * float(who["person"]), y + 12.0), "a person", 11, UI.DIM, "text", 1)
	y += 22.0
	var able: Dictionary = who["able"]
	var facts := [
		["figure", "Goes", who["goes"]], ["palm", "Hands", ["none", "one", "two"][clampi(able["hands"], 0, 2)]],
		["up2", "Stairs", "and ladders" if able["ladders"] else ("yes, no ladders" if able["stairs"] else "no")], ["purpose", "Stands", "%.2f m, %.0f kg" % [who["tall"], who["mass"]]], ["coin", "Worth", _coins(who["worth"]) + ", as it stands"],
	]
	for i in facts.size():
		var b := UI.snap(Rect2(r.position.x, y, r.size.x, 27))
		draw_rect(b, LINE if i % 2 == 0 else LINE_LOW)
		UI.sign_at(self, Vector2(b.position.x + 17, b.get_center().y), facts[i][0], 17.0)
		UI.text(self, Vector2(b.position.x + 36, b.get_center().y + 5), facts[i][1], 14, SUB)
		UI.text(self, Vector2(b.end.x - 10, b.get_center().y + 5), facts[i][2], 14, NAME, "label", 2, b.size.x - 120.0)
		y += 29.0
	if who["lacks"].size() > 0 and y + 24.0 < r.end.y:
		var v: Array = Array(who["lacks"]).map(func(s): return DroidCard.called(s))
		var b := UI.snap(Rect2(r.position.x, y + 2.0, r.size.x, 27))
		draw_rect(b, Color("3a0616"))
		UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.RED)
		UI.text(self, b.position + Vector2(14, 18), "Without: %s" % ", ".join(v), 14, Color("ffc2cc"), "bold", 0, b.size.x - 24.0)
		y = b.end.y + 1.0
	# (and whatever is the matter inside, for as far as there is room for it: the worst is said first)
	for l: String in who.get("ails", []):
		var w := UI.flow(l, 14, r.size.x - 28.0).slice(0, 3)
		var b := UI.snap(Rect2(r.position.x, y + 2.0, r.size.x, w.size() * 18.0 + 9.0))
		if b.end.y > r.end.y:
			break
		draw_rect(b, Color("2a1c08"))
		UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.AMBER)
		for i in w.size():
			UI.text(self, b.position + Vector2(14, 18 + i * 18.0), w[i], 14, Color("ffd9a0"))
		y = b.end.y + 1.0


## All of it once more, part by part: which that is, whose it was, and how much it has become its own.
func _parts(r: Rect2) -> void:
	var h := minf(r.size.y / 6.0, 66.0)
	for i in PLACES.size():
		var at: String = ["head", "torso", "left_arm", "right_arm", "left_leg", "right_leg"][i]
		var s = who["parts"].get(at)
		var k := "row/" + at
		var c := _line(Rect2(r.position.x, r.position.y + i * h, r.size.x, h), s is Dictionary, warm(k) > 0.3)
		var q := _cell(c, s is Dictionary)
		var x := q.end.x + 10.0
		if s is Dictionary:
			UI.stack(self, q, s, world, _lifted() == at)
			var a := DroidCard.about(s, world)
			UI.text(self, Vector2(x, c.position.y + 21), UI.titled(a.get("plain", s["name"])), 15, NAME, "label", 0, 236)
			DroidCard.pips(self, Vector2(c.end.x - 10.0, c.position.y + 16.0), s["grade"], s["hue"])
			UI.text(self, Vector2(c.end.x - 66.0, c.position.y + 21), s["grade_name"], 13, s["hue"], "bold", 2)
			var whose: String = "It is who it is." if at == "head" else ("It came with this one." if s["mine"] else (a["lines"][0][1] if a.has("lines") else ""))
			UI.text(self, Vector2(x, c.position.y + 41), whose, 13, SUB, "text", 0, c.end.x - x - 12.0 if at == "head" else c.end.x - x - 128.0)
			if at != "head":
				var g := Rect2(c.end.x - 116.0, c.position.y + 34.0, 106.0, 8.0)
				UI.thread(self, g, s["own"], UI.CYAN)
				if g.grow(7.0).has_point(mouse):
					_tip = "How much it has become its own: %d%%. That takes years." % roundi(s["own"] * 100.0)
			hot(k, c, _part.bind(at))
			if over == k and held.is_empty() and _tip == "":
				_card = [s, _told(at, s)]
		else:
			var can: bool = who["sockets"].has(at)
			UI.icon(self, q.get_center(), DroidCard.SIGN[at], q.size.y * 0.7, Color(UI.RED, 0.6) if can else UI.FAINT)
			UI.text(self, Vector2(x, c.position.y + 21), sentence(DroidCard.called(at)), 15, LACK if can else PALE, "label")
			UI.text(self, Vector2(x, c.position.y + 41), "There is none." if can else ("That body has no socket for one." if who["parts"].has("torso") else "There is no body to fit one to."), 13, LACK if can else PALE)


## Its own pack, to be filled and emptied like one's own; and what it has on. A shell is not a garment: whatever is moulded to it does not
## come off.
func _carries(r: Rect2) -> void:
	var may := _its_pack()
	var body: bool = who["parts"].has("torso")
	var y := r.position.y + UI.heading(self, r.position, "What it carries", r.size.x)
	var v := things(id)
	var some := v.any(func(s): return s != null)
	if not may:
		y += para(Vector2(r.position.x + 2, y - 4), who["near"] if who["owner"] == 1 else "What it has on it is for whoever has it to say, and nobody has turned out its pockets for you.", r.size.x - 8.0, 15, SUB, 2) + 10.0
	elif not body and not some:
		y += para(Vector2(r.position.x + 2, y - 4), "There is nothing left of it that could carry anything.", r.size.x - 8.0, 15, SUB, 2) + 10.0
	else:
		var n := mini(v.size(), 27)
		grid(id, Vector2(r.position.x + 1.0, y), 0, n, 9, PX, "me")
		if _card is Array and over.begins_with("%d/" % id):
			_card[1] = "Shift and a press, and you have it."
		y += ceili(n / 9.0) * (PX + UI.GAP) + 8.0
	# ---- and what it has on
	y += UI.heading(self, Vector2(r.position.x, y), "What it has on", r.size.x)
	if not who["wears"]:
		para(Vector2(r.position.x + 2, y - 4), "What covers it is bolted on, and nobody sews for such a body." if body else "There is nothing left that could be dressed.", r.size.x - 8.0, 15, SUB, 2)
		return
	var on: Array = who["wear"]
	if on.is_empty():
		y += para(Vector2(r.position.x + 2, y - 4), "Nothing over the shell. Half of them go about like that, and nobody thinks anything of it.", r.size.x - 8.0, 15, SUB, 2) + 6.0
	for i in on.size():
		var s: Dictionary = on[i]
		var k := "wear/%d" % i
		var b := Rect2(Vector2(r.position.x + 1.0 + (i % 9) * (PX + UI.GAP), y + (i / 9) * (PX + UI.GAP)), Vector2(PX, PX))
		UI.slot(self, b, false, warm(k) > 0.3)
		UI.stack(self, b, s, world, s["off"])
		hot(k, b, _undress.bind(s["slot"]) if may else Callable())
		if over == k and held.is_empty():
			_card = [s, "Press to take it off." if may else ""]
	y += ceili(on.size() / 9.0) * (PX + UI.GAP) + 6.0
	var z := Rect2(r.position.x, y, r.size.x, minf(r.end.y - y, 46.0))
	if z.size.y < 30.0:
		return
	var garb: bool = not held.is_empty() and held["item"]["kind"] == "clothing"
	draw_rect(z, LINE_LOW if garb else LINE_DEAD)
	UI.frame(self, z, Color(UI.GLOW, 0.5 + 0.3 * sin(age * 6.0)) if garb else Color("05281f"), 1.0)
	UI.icon(self, z.position + Vector2(24, z.size.y * 0.5), "shirt", 24.0, UI.GLOW if garb else UI.DIM)
	UI.text(self, Vector2(z.position.x + 46, z.get_center().y + 5), "Let go of something to wear here, and it puts it on." if may else ("What it puts on is for whoever has it to say." if who["owner"] != 1 else "It would have to be here for that."), 14, SUB, "text", 0, z.size.x - 54.0)
	hot("wear/on", z, _dress if may else Callable())


## Is what it has on it one's own to turn out? Whoever has it with them has the run of its pockets, and whoever has the papers for it, if they
## stand beside it: one can look at one's own from anywhere, but nobody's arm is that long.
func _its_pack() -> bool:
	return who["follows"] or who["owner"] == 1 and who["near"] == ""


## Out of one's bag into theirs, and on with it.
func _dress() -> void:
	if held.is_empty() or held["item"]["kind"] != "clothing" or str(held["box"]) != "me":
		held = {}
		return
	var look: int = held["item"]["look"]
	var i: int = held["i"]
	held = {}
	if world.send_item("me", i, id):
		var v: Array = world.slots(id)
		var j := v.find_custom(func(s): return s is Dictionary and s["kind"] == "clothing" and s["look"] == look)
		if j >= 0 and world.wear(id, "", j):
			game.sound("leaves", 0.5)
		elif j >= 0:
			world.send_item(id, j, "me")
	else:
		_heard("%s has no pocket free for it." % who["given"], "")
	_look()


func _undress(slot: String) -> void:
	if world.wear(id, slot, -1):
		game.sound("leaves", 0.5)
		var v: Array = world.slots(id)
		for j in range(v.size() - 1, -1, -1):
			if v[j] is Dictionary and v[j]["kind"] == "clothing":
				world.send_item(id, j, "me")
				break
	_look()


## What it has done since midnight, and what has been done to it, the latest first.
func _past(r: Rect2) -> void:
	var day: String = who.get("today", "")
	if day != "":
		var y := r.position.y + UI.heading(self, r.position, "So far today", r.size.x)
		y += para(Vector2(r.position.x + 2, y - 4), day, r.size.x - 8.0, 15, INK, 3) + 10.0
		y += UI.heading(self, Vector2(r.position.x, y), "And what has been done to it", r.size.x)
		r = Rect2(r.position.x, y, r.size.x, r.end.y - y)
	var v: Array = who["past"]
	rows("past", r, v.size(), 50.6, func(i: int, b: Rect2):
		var c := _line(b)
		var bad: bool = String(v[i]["text"]).contains(" off") or String(v[i]["text"]).contains("gave out") or String(v[i]["text"]).begins_with("Sold")
		draw_rect(Rect2(c.position, Vector2(3, c.size.y)), UI.AMBER if bad else UI.DIM)
		UI.saying(self, c.position.x + 14, c.get_center().y, v[i]["text"], 14, 18.0, c.size.x - 116.0, INK)
		var d: float = v[i]["when"]
		UI.text(self, Vector2(c.end.x - 10, c.get_center().y + 5), "today" if d < 1.0 else ("yesterday" if d < 2.0 else ("%d days ago" % int(d) if d < 72.0 else "%d years ago" % maxi(roundi(d / 48.0), 1))), 12, SUB, "label", 2))


## What the brochure said.
func _make(r: Rect2) -> void:
	var y := r.position.y + UI.heading(self, r.position, "%s, by %s" % [who["model"], who["maker"]], r.size.x)
	y += para(Vector2(r.position.x + 2, y - 4), "\"%s\"" % who["blurb"], r.size.x - 6.0, 16, INK) + 14.0
	for l: Array in [["toolbox", "Drawn for", ", ".join(who["jobs"])], ["coin", "New", _coins(who["new"])], ["coin", "As it stands", _coins(who["worth"])], ["part", "And now", who["body"]]]:
		var v := UI.flow(sentence(l[2]), 14, r.size.x - 150.0).slice(0, 4)
		var b := UI.snap(Rect2(r.position.x, y, r.size.x, v.size() * 18.0 + 12.0))
		draw_rect(b, LINE_LOW)
		UI.sign_at(self, Vector2(b.position.x + 17, b.position.y + 15), l[0], 17.0)
		UI.text(self, Vector2(b.position.x + 36, b.position.y + 20), l[1], 14, SUB)
		for i in v.size():
			UI.text(self, Vector2(b.position.x + 138, b.position.y + 20 + i * 18.0), v[i], 14, NAME)
		y = b.end.y + 3.0


# ------------------------------------------------------------- who it is, and what it can be told

func _who(r: Rect2) -> void:
	var awake: bool = who["on"] and who["boot"] <= 0.0
	var mine: bool = who["owner"] == 1
	var o := UI.snap(Rect2(r.position, Vector2(r.size.x, 80)))
	UI.ramp(self, o, Color("00392b") if awake else Color("33222a"), Color("004b38") if awake else Color("20151b"))
	UI.hair(self, Rect2(o.position.x, o.end.y - 1.0, o.size.x, 1.0), Color(UI.GLOW if awake else UI.RED, 0.16))
	# ---- whose it is, on a tag
	var tag := String(who["whose"]).to_upper()
	var tw := minf(UI.width(tag, 12, "label") + 16.0, r.size.x * 0.45)
	var t := UI.snap(Rect2(o.end.x - tw - 8.0, o.position.y + 8.0, tw, 20))
	draw_rect(t, Color("4a2a08") if mine else Color("00251c"))
	UI.frame(self, t, UI.AMBER if mine else UI.EDGE, 1.0)
	UI.text(self, Vector2(t.get_center().x, t.end.y - 5.5), tag, 12, Color("ffd08a") if mine else UI.TEXT, "label", 1, tw - 10.0)
	var x := o.position.x + 13.0
	if naming and mine:
		field("name", Rect2(x - 4.0, o.position.y + 6.0, t.position.x - x - 4.0, 28), words, func(s): words = s, "what it is called", false, _name, {"size": 18})
		if _writes:
			# (the line is there from now on, and not before)
			_writes = false
			write_in.call_deferred("name")
	else:
		UI.lit(self, Vector2(x, o.position.y + 27), who["name"], 19, UI.GLOW if awake else Color("d8a8b0"), "head", 0, t.position.x - x - (34.0 if mine else 8.0))
		if mine:
			knob("rename", Vector2(minf(x + UI.width(who["name"], 19, "head") + 18.0, t.position.x - 16.0), o.position.y + 20.0), 10.0, "pen", _rename, false, "Call it something else")
	UI.text(self, Vector2(x, o.position.y + 49), "%s, %s" % [sentence(who["class"]), who["model"]], 15, INK if awake else Color("ffc2cc"), "text", 0, o.size.x - 26.0)
	var where: String = who["where"] if who["where"] != "" else who["status"]
	UI.text(self, Vector2(x, o.position.y + 69), sentence(where) if who["serves"] == "" or who["where"] != "" else "%s. %s" % [sentence(who["serves"]), sentence(where)], 14, SUB, "text", 0, o.size.x - 26.0)
	var y := o.end.y + 6.0
	# ---- what it makes of itself, in its own words
	var said: String = who["say"]
	var b := UI.snap(Rect2(r.position.x, y, r.size.x, 68))
	draw_rect(b, Color("001a22") if said != "" else LINE_DEAD)
	UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.CYAN if said != "" else UI.FAINT)
	UI.sign_at(self, b.position + Vector2(22, 34), "talk" if said != "" else "night", 24.0)
	var v := UI.flow("\"%s\"" % said if said != "" else ("It is only just coming round." if who["boot"] > 0.0 else "There is nobody in to ask."), 15, b.size.x - 58.0).slice(0, 3)
	for i in v.size():
		UI.text(self, Vector2(b.position.x + 44, b.get_center().y + 5.0 + (i - (v.size() - 1) * 0.5) * 20.0), v[i], 15, UI.CYAN if said != "" else UI.DIM)
	y = b.end.y + 8.0
	# ---- how it is
	var c: float = who["charge"]
	var left: float = who["lasts"]
	var cell := "empty: it has stopped" if c <= 0.0 else ("about %s left" % long(left) if who["on"] else "%d%%, and switched off" % roundi(c * 100.0))
	var whole: float = who["health"]
	_meter(Rect2(r.position.x, y, r.size.x, 29), 0, "energy%d" % clampi(ceili(c * 3.0), 0, 3), "Cell", c, UI.tone(c), cell)
	_meter(Rect2(r.position.x, y + 29, r.size.x, 29), 1, "part", "Whole", whole, UI.tone(whole), WORTH[clampi(ceili(whole * 5.0 - 0.05), 0, 5)])
	_meter(Rect2(r.position.x, y + 58, r.size.x, 29), 2, "uneasy" if who["dread"] > 0.3 else "comfort", "Bears it", 1.0 - who["dread"], UI.tone(1.0 - who["dread"]), who["bears"])
	_meter(Rect2(r.position.x, y + 87, r.size.x, 29), 3, "knot", "Governor", who["govern"], "ice", who["governed"])
	var house: Dictionary = who["house"]
	hot("governor", Rect2(r.position.x, y + 87, r.size.x, 27), (func(): game.open("works", {"lot": house["lot"], "id": id, "tab": 2})) if house.get("makes", false) else Callable(), "There is a plate at the back of its neck, and at a works somebody has a key to it")
	y += 126.0
	# ---- and what it makes of whoever is reading this: whether it does as it is told hangs on that as well
	var foot := 0.0
	if r.end.y - y > 396.0 and who["alive"] and not (sending and not who["portable"] and who["bids"].get("wait", "") == ""):
		foot = 106.0
		var z := Rect2(r.position.x, r.end.y - foot, r.size.x, foot)
		var h := UI.heading(self, z.position, "What it makes of you", z.size.x)
		for i in 3:
			var e: Array = [["like", "Likes you", "fun", "cannot stand you", "is fond of you"], ["trust", "Trusts you", "safety", "would not turn its back on you", "would go anywhere with you"], ["fear", "Fears you", "uneasy", "", "flinches when you move"]][i]
			_leaning(Rect2(z.position.x, z.position.y + h + i * 27.0, z.size.x, 27), i, e, who[e[0]])
	_keys(Rect2(r.position.x, y, r.size.x, r.end.y - y - foot))


## Something it feels for one, which may be less than nothing: from the middle to the right, or to the left. In words as well, for
## whoever does not care for gauges.
func _leaning(b: Rect2, i: int, t: Array, v: float) -> void:
	b = UI.snap(Rect2(b.position, b.size - Vector2(0, 2)))
	var m := b.get_center().y
	draw_rect(b, LINE if i % 2 == 0 else LINE_LOW)
	UI.sign_at(self, Vector2(b.position.x + 17, m), t[2], 18.0)
	UI.text(self, Vector2(b.position.x + 34, m + 5), t[1], 14, NAME, "label", 0, 92.0)
	var g := Rect2(b.position.x + 128, m - 5, b.size.x * 0.27, 10)
	if t[3] == "":
		UI.thread(self, g, v, UI.RED if v > 0.3 else UI.DIM)
	else:
		UI.either(self, g, v)
	var how: String = t[4] if v > 0.6 else (t[3] if v < -0.45 else ["does", "somewhat", "hardly", "not much"][0 if v > 0.35 else (1 if v > 0.12 else (2 if v > -0.12 else 3))])
	UI.text(self, Vector2(g.end.x + 10, m + 5), how, 14, SUB, "text", 0, b.size.x - 146.0 - g.size.x)


## Everything there is to press about it: what it can be told, and what can be done with it. Nobody tells a head to come along; what one does
## with one of those is take it up, and so that key comes first there, and is the largest.
func _keys(r: Rect2) -> void:
	var head: bool = who["portable"]
	var y := r.position.y
	var w := (r.size.x - 6.0) * 0.5
	var h := 0.0
	var names: Array
	if head:
		y += UI.heading(self, r.position, "What can be done with it", r.size.x)
		_lift_key(Rect2(r.position.x, y, r.size.x, 46), 18)
		y += 53.0
		# (whoever sits beside a front door can be told what to say there. The bag is for later)
		names = ["notin" if who["bids"].get("notin", "-") == "" else "stow", "talk", "switch", "cell", "into", "mend", "sell", "free"]
		h = minf((r.end.y - y) / 4.0, 44.0)
	else:
		y += UI.heading(self, r.position, "What it can be told", r.size.x)
		h = minf((r.end.y - y - 24.0) / 7.0, 42.0)
		for i in BIDS.size():
			var q: Array = BIDS[i]
			var no: String = who["bids"][q[0]]
			button("bid_" + q[0], Rect2(r.position.x + (i % 2) * (w + 6.0), y + (i / 2) * h, w, h - 5.0), q[1], _tell.bind(q[0]), {"emblem": q[2], "left": true, "size": 15, "off": no != "", "tip": no if no != "" else q[3], "on": q[0] == "follow" and who["follows"] and no == "" and who["status"].begins_with("with you")})
		# (and out of the house, with something to do there)
		var hungry: String = who["bids"].get("food", "It does not know how")
		button("food", Rect2(r.position.x, y + 2.0 * h, w, h - 5.0), "Get some food", _send.bind("food", 0), {"icon": "bag", "left": true, "size": 15, "off": hungry != "", "tip": hungry if hungry != "" else FETCH})
		var stays: String = who["bids"].get("wait", "")
		button("send", Rect2(r.position.x + w + 6.0, y + 2.0 * h, w, h - 5.0), "Send it to ...", _sends, {"emblem": "letter", "left": true, "size": 15, "off": stays != "", "on": sending, "tip": stays if stays != "" else "With a word for somebody, or to see them home"})
		y += h
		if sending and stays == "":
			_errand(Rect2(r.position.x, y + 2.0 * h + 2.0, r.size.x, r.end.y - y - 2.0 * h - 2.0))
			return
		y += 2.0 * h + 2.0
		y += UI.heading(self, Vector2(r.position.x, y), "What can be done with it", r.size.x) - 2.0
		names = ["switch", "cell", "lift", "into", "talk", "mend", "sell", "free"]
	for i in names.size():
		_key(names[i], Rect2(r.position.x + (i % 2) * (w + 6.0), y + (i / 2) * h, w, h - 5.0))


## Up into both hands, off the ground or out of whatever it is in; or down again.
func _lift_key(b: Rect2, px: int) -> void:
	var with: bool = who["with"] == 1
	var no: String = "One can carry a head, or a head on a trunk" if not who["portable"] else who["near"]
	var word: String = "Put it down" if with and who["berth"] == "held" else ("Take it out" if with or who["berth"] == "set" else "Pick it up")
	button("lift", b, word, _set_down if word == "Put it down" else _lift, {"emblem": "palm", "left": px < 17, "size": px, "tone": "amber" if who["portable"] else "green", "off": no != "", "tip": no if no != "" else ("" if word != "Pick it up" else "In both hands. It sees where you go")})


func _key(n: String, b: Rect2) -> void:
	var mine: bool = who["owner"] == 1
	var on: bool = who["on"]
	var may: String = who["may"] if who["may"] != "" else who["near"]
	var house: Dictionary = who["house"]
	var makes: bool = house.get("makes", false)
	var offer: float = who.get("offer", -1.0)
	match n:
		"lift": _lift_key(b, 15)
		"switch": button(n, b, "Switch it off" if on else "Switch it on", _switch.bind(not on), {"icon": "power", "left": true, "size": 15, "tone": "red" if on else "amber", "off": may != "", "tip": may if may != "" else ("It will know nothing of anything until somebody switches it on again" if on else "The switch is at the back of the neck")})
		"cell": button(n, b, "Put a cell in", func(): _heard(world.droid_cell(id), "click"); _look(), {"emblem": "cell", "left": true, "size": 15, "off": who["charge"] > 0.97 or who["near"] != "", "tip": "It is as full as it goes" if who["charge"] > 0.97 else (who["near"] if who["near"] != "" else "A power cell out of your bag is a third of what it holds")})
		"stow":
			var in_it: bool = who["berth"] == "bagged" and who["with"] == 1
			button(n, b, "Into the bag", _stow, {"icon": "bag", "left": true, "size": 15, "off": in_it or who["near"] != "", "tip": "That is where it is" if in_it else (who["near"] if who["near"] != "" else "It is dark in there")})
		"notin": button(n, b, "I am not in", _send.bind("notin", 0), {"emblem": "talk", "left": true, "size": 15, "tip": "Whoever rings is told that there is nobody there, for two days. It will do as you say. Whether it does it well is another matter"})
		"into": button(n, b, "Look into it", func(): game.open("person", {"id": id}), {"emblem": "lens", "left": true, "size": 15, "tip": "What it needs, feels, knows and remembers (%s)" % Prefs.hint("inspect")})
		"talk": button(n, b, "Talk", _talk, {"emblem": "talk", "left": true, "size": 15, "off": not on or who["near"] != "", "tip": "There is nobody in to talk to" if not on else who["near"]})
		"mend": button(n, b, "Have it mended", func(): game.open("works", {"lot": house["lot"], "id": id}), {"emblem": "toolbox", "left": true, "size": 15, "off": not makes, "tip": "" if makes else "At an android factory. A machine there finds every part one has brought"})
		"sell": _twice_over(n, b, "Sell it, %s" % _coins(offer) if offer >= 0.0 else "Sell it", "Sell %s?" % who["given"], _sell, {"emblem": "coin", "left": true, "size": 15, "off": offer < 0.0 or not mine, "tip": ("It will stand there with a ticket on it, and know what it was to you" if makes else "When it is its turn they take it to pieces. The head goes onto a shelf, and stays awake") if offer >= 0.0 else String(who.get("offer_not", "Nobody here deals in androids. An android factory does, or a yard."))})
		"free": _twice_over(n, b, "Set it free", "Tear them up?", _free, {"emblem": "wings", "left": true, "size": 15, "off": not mine, "tip": "The papers are torn up, and it does as it likes from then on" if mine else "One tears up papers that one has"})


## Whom it goes to, and what it is to say there; and whoever is still out in the middle of the night can be seen home by it.
func _errand(r: Rect2) -> void:
	var y := r.position.y + UI.heading(self, r.position, "Who it is to go to", r.size.x)
	var w := (r.size.x - 6.0) * 0.5
	if whom.is_empty():
		UI.text(self, Vector2(r.position.x + 8.0, y + 18.0), "You know nobody in this town.", 15, SUB, "text", 0, r.size.x - 16.0)
		return
	field("line", Rect2(r.position.x, y, r.size.x, 28), line, func(s): line = s, "what to say; it finds something if you do not", false, _send.bind("say", 1), {"size": 15})
	y += 35.0
	var at := {}
	for p: Dictionary in whom:
		if p["id"] == to:
			at = p
	var b := UI.snap(Rect2(r.position.x, r.end.y - 36.0, w, 36.0))
	# (one knows more people in a town than there is room for here)
	var box := Rect2(r.position.x, y, r.size.x, b.position.y - 4.0 - y)
	rows("whom", box, whom.size(), box.size.y / maxf(roundf(box.size.y / 27.0), 1.0) - 0.01, func(i: int, q: Rect2):
		var p: Dictionary = whom[i]
		var k := "to%d" % p["id"]
		var no: String = p["say"] if p["fetch"] != "" else ""
		var on: bool = to == p["id"]
		var c := _line(Rect2(q.position, q.size + Vector2(0, 1)), no == "", on or (no == "" and warm(k) > 0.3))
		if on:
			draw_rect(Rect2(c.position, Vector2(3, c.size.y)), UI.CYAN)
		UI.text(self, Vector2(c.position.x + 12, c.get_center().y + 5), p["name"], 14, NAME if no == "" else UI.DIM, "label", 0, c.size.x - 140.0)
		UI.text(self, Vector2(c.end.x - 10, c.get_center().y + 5), "still out" if p["fetch"] == "" else "", 13, UI.AMBER, "text", 2, 120.0)
		hot(k, c, _pick.bind(int(p["id"])) if no == "" else Callable(), no))
	for k: Array in [["say", "Say it to them", "talk", "It goes round, and says it"], ["fetch", "See them home", "homestead", "It goes and looks for them, and asks them home"]]:
		var no: String = "Pick somebody" if at.is_empty() else at[k[0]]
		button("go_" + k[0], b, k[1], _send.bind(k[0], 1), {"emblem": k[2], "left": true, "size": 15, "off": no != "", "tip": no if no != "" else k[3]})
		b.position.x += w + 6.0


func _sends() -> void:
	sending = not sending
	whom = world.droid_errands(id) if sending else []
	to = int(whom[0]["id"]) if not whom.is_empty() else 0
	stale()


func _pick(n: int) -> void:
	to = n
	stale()


## (`one`: is there somebody at the end of it?)
func _send(what: String, one: int) -> void:
	if _heard(world.droid_send(id, what, to if one == 1 else 0, line if what == "say" else ""), "tick"):
		sending = false
		line = ""
	_look()


func _tell(what: String) -> void:
	_heard(world.droid_bid(id, what), "tick")
	_look()


func _switch(on: bool) -> void:
	_heard(world.droid_switch(id, on), "servo" if on else "click")
	_look()


func _talk() -> void:
	game.open("meet", {"id": id, "talk": true})


## In both hands, and one sees whom one has there.
func _lift() -> void:
	if _heard(world.droid_lift(id), "pop"):
		close()


func _set_down() -> void:
	if _heard(world.droid_down(id), "soil_step"):
		close()


## (What lies there has to be taken up before it can be put away. That is one thing to whoever presses the key.)
func _stow() -> void:
	if who["berth"] != "held" and not _heard(world.droid_lift(id), "pop"):
		return
	_heard(world.droid_stow(id), "cloth")
	_look()


## (What they count out, and how it looks at one, is said by the library.)
func _sell() -> void:
	_heard(world.droid_sell(id)["word"], "coin")
	_look()


func _free() -> void:
	if _heard(world.droid_free(id), "page"):
		game.hud.toast("%s is nobody's now." % who["given"], "gift", "wings")
	_look()


func _rename() -> void:
	naming = true
	_writes = true
	words = who["given"]


func _name() -> void:
	naming = false
	_heard(world.droid_name(id, words), "tick")
	_look()
