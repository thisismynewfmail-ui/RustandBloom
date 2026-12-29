extends "res://scripts/ui/works_page.gd"
## The desk of a station. It stands where one stands, and it stays where it is while the thing beside it works: on the left, past the edge of it, one sees what one
## has asked for.
##
## Whoever is in it is behind the glass, and whoever comes next hangs on the rail under that, on a zinc plate each. There is a lever for each thing that can be done
## here; one of them is down, and under them stands what it means. A dial says how one goes about it. Then there is the handle that sets it going, the key that
## holds it, and the red one. While somebody stands here and has hold of it the house does nothing of its own accord; it goes on as soon as nobody does.

const WIDE := 706.0
const FACE := Vector2(184, 184)
const HOWS := ["As fast as it goes", "Quickly", "As it comes", "Slowly", "Taking one's time"]
const ARMS := 130.0  # how high a lever is, slot and all
const GLASS := 64.0  # and the strip under them on which stands what it means

var st := ""  # which station, as the plan of the house calls it
var chosen := ""
var slow := 0.5
var way := ""  # what is to be done about whatever is between its teeth
var _v := {}  # how far down each of them is
var _held := -1.0  # how far the handle has come
var _red := 0.0
var _turn_ := -1  # the number of the job whose slip is coming out
var _out := 0.0  # and how much of it has
var _swing := 0.0
var _kg := 0.0
var _bar := 0.0  # how long one has been at it with the iron bar
var _rail := 0.0
var _first := 0


func begin(o: Dictionary) -> void:
	keeps = "desk"
	lot = o.get("lot", Vector2i.ZERO)
	st = String(o.get("st", o.get("station", "")))
	_glass_for(FACE)
	_close = true
	_look()
	if o.has("option"):
		chosen = String(o["option"])
	if o.has("slow"):
		slow = float(o["slow"])


func _look() -> void:
	d = world.works_desk(lot, st)
	house = int(d.get("house", 0))
	var v: Array = d.get("levers", [])
	if not v.any(func(l): return l["id"] == chosen):
		chosen = ""
	# (what is going on is what is down; and else the first that can be had)
	if d.get("option", "") != "":
		chosen = d["option"]
	elif chosen == "" or v.any(func(l): return l["id"] == chosen and l["why"] != "" and l["never"]):
		var can := v.filter(func(l): return l["why"] == "")
		if not can.is_empty():
			chosen = can[0]["id"]
	var who := _who()
	_sit(int(who.get("id", 0)) if who.get("in_sight", false) else 0, float(who.get("tall", 1.65)))
	# (as long as somebody stands here it waits for them)
	if d.get("state", "") in ["idle", "waits"]:
		world.works_hold(lot, st)


## Whoever is in it; and if nobody is, whoever is next.
func _who() -> Dictionary:
	var a: Array = d.get("in_it", [])
	var b: Array = d.get("waits", [])
	var v := a if not a.is_empty() else b
	for q: Dictionary in v:
		if int(q["id"]) > 0:
			return q
	return v[0] if not v.is_empty() else {}


func finish() -> void:
	super()
	world.works_let_go(lot, st)


func _process(dt: float) -> void:
	super(dt)
	for l: Dictionary in d.get("levers", []):
		var k: String = l["id"]
		var to := 1.0 if k == chosen else 0.0
		# (it goes down heavily, and comes up by itself)
		_v[k] = move_toward(_v.get(k, to), to, dt * (2.6 if to > 0.5 else 4.4))
	var busy: bool = d.get("state", "") == "work"
	_held = move_toward(maxf(_held, 0.0), 1.0 if busy else 0.0, dt * (3.4 if busy else 1.6))
	_red = move_toward(_red, 1.0 if d.get("struck", false) else 0.0, dt * 9.0)
	_rail += dt
	var s: Dictionary = d.get("slip", {})
	var n := int(s.get("turn", -1))
	if n != _turn_:
		_turn_ = n
		_out = 0.0
	if n >= 0 and not s.get("taken", false):
		if _out == 0.0:
			game.sound("page", 0.3)
		_out = minf(_out + dt * 0.62, 1.0)
	else:
		_out = maxf(_out - dt * 3.0, 0.0)
	var kg: float = _who().get("kg", 0.0)
	_kg = lerpf(_kg, kg, 1.0 - exp(-dt * 6.0))
	_face_it(d.get("eye", Vector3.ZERO), size.x - WIDE - 14.0, dt)
	if way != "":
		_bar += dt
		if _bar > float(d.get("jam", {}).get("secs", 3.0)):
			_bar = 0.0
			var w := way
			way = ""
			var a: Dictionary = world.works_unjam(lot, st, w)
			_came(a.get("word", ""), "clang" if w == "bar" else "servo", a.get("said", ""))


# ------------------------------------------------------------- the desk

func paint() -> void:
	var r := Rect2(size.x - WIDE - 12.0, 8.0, WIDE, minf(size.y - 118.0 - 18.0, 800.0))
	var state: String = d.get("state", "")
	var q := sheet(r, UI.fit(UI.cut(d.get("name", "Nothing")), 15, "title", 330.0), "press", {"work": "lamp", "stuck": "lamp_red", "struck": "lamp_red", "held": "lamp_ice"}.get(state, "lamp_green"))
	if d.is_empty() or d.get("levers", []).is_empty() and state == "":
		nothing(q, "press", "Nothing stands here that has a desk.")
		return
	var b := q.grow(8.0)
	Iron.slab(self, b, house)
	b = b.grow(-13.0)
	_head(Rect2(b.position, Vector2(b.size.x, 22)))
	var y := b.position.y + 27.0
	_whoever(Rect2(b.position.x, y, b.size.x, FACE.y))
	y += FACE.y + 9.0
	_next(Rect2(b.position.x, y, b.size.x, 76))
	y += 82.0
	var all := ARMS + 42.0 + GLASS
	if state == "stuck":
		_stuck(Rect2(b.position.x, y, b.size.x, all))
	else:
		_levers(Rect2(b.position.x, y, b.size.x, all))
	y += all + 12.0
	_hands_on(Rect2(b.position.x, y, b.size.x, b.end.y - y))
	_slip_out(Rect2(r.position.x - 212.0, r.position.y + 62.0, 206.0, 330.0))


## What it is called, where it stands, and who has the lever.
func _head(r: Rect2) -> void:
	var m := _iron()
	var where := "%s, bay %d" % [d["floor_name"], int(d["bay"])] if int(d.get("bay", 0)) > 0 else String(d["floor_name"])
	UI.emboss(self, r.position + Vector2(2, 17), sentence(where), 15, 0, 250.0, m["enamel"] if house == 0 else m["ink"], "label")
	var h: Dictionary = d.get("hands", {})
	var words: String = h.get("words", "Nobody has the lever")
	UI.emboss(self, Vector2(r.end.x - 2.0, r.position.y + 17), words, 14, 2, r.size.x - 270.0, m["edge"].lightened(0.25), "label")


## Whoever is in it, as they are just now: their face, what hangs on them, and what they have to say to whoever stands here.
func _whoever(r: Rect2) -> void:
	var who := _who()
	var f := UI.snap(Rect2(r.position + Vector2(3, 3), FACE - Vector2(6, 6)))
	Iron.well(self, f, house)
	var inside: bool = not d.get("in_it", []).is_empty()
	var x := f.end.x + 16.0
	var w := r.end.x - x
	if who.is_empty():
		UI.ramp(self, f, Color("0b0f12"), Color("050607"))
		UI.icon(self, f.get_center(), "hook", 58.0, Color(UI.DIM, 0.35))
		UI.scan(self, f, 1.0)
		UI.text(self, Vector2(x, r.position.y + 22), "Nobody in it, and nobody at the gate", 17, UI.TEXT, "label", 0, w)
		para(Vector2(x, r.position.y + 32), d.get("words", ""), w, 14, UI.DIM, 5)
		return
	if int(who["id"]) > 0:
		_behind_glass(f, "" if who.has("lump") else "Not to be seen from here")
	else:
		UI.ramp(self, f, Color("11161a"), Color("07090a"))
	if (not _there or int(who["id"]) == 0) and who.has("lump"):
		DroidCard.picture(self, f.grow(-18.0), who, world, 1.0 if who["on"] or int(who["id"]) == 0 else 0.5)
	elif int(who["id"]) == 0:
		_only_a_thing(Rect2(f.position + Vector2(0, 14), f.size - Vector2(0, 14)), who["what"])
	# ---- a strip across the glass: what one is looking at
	var tag := UI.snap(Rect2(f.position, Vector2(f.size.x, 20)))
	draw_rect(tag, Color(0.02, 0.02, 0.03, 0.82))
	UI.text(self, tag.position + Vector2(8, 14.5), "In it" if inside else ("At the gate" if who["far"] < 0.5 else "On the way: %s" % _secs(who["far"])), 13, UI.AMBER if inside else UI.ICE, "label")
	if not who["on"] and int(who["id"]) > 0:
		UI.text(self, Vector2(tag.end.x - 8.0, tag.position.y + 14.5), "off", 13, UI.DIM, "label", 2)
	# ---- what is written about them
	var on: bool = who["on"]
	UI.over(self, Vector2(x, r.position.y + 21), who["name"], 21, UI.GLOW if on else Color("d8c0b0"), "head", 0, w)
	var y := r.position.y + 34.0
	x += Iron.wheels(self, Vector2(x, y), float(who["lot"]), 6, 27.0, house) + 12.0
	Iron.wheels(self, Vector2(x, y), _kg, 3, 27.0, house)
	UI.emboss(self, Vector2(x + 66.0, y + 21), "kg", 14, 0, -1.0, _iron()["edge"].lightened(0.2), "label")
	# (the letter, on its yellow square; and what that means, for whoever has not worked here long)
	var k := UI.snap(Rect2(x + 96.0, y, 31.0, 31.0))
	draw_rect(k.grow(1.5), Color(0, 0, 0, 0.6))
	draw_rect(k, Iron.ROUTE)
	draw_texture_rect(Leaf.grain(), k, false, Color(0.25, 0.16, 0.0, 0.4))
	UI.text(self, Vector2(k.get_center().x, k.end.y - 6.5), who["letter"], 24, Color("120e04"), "head", 1)
	UI.over(self, Vector2(k.end.x + 9.0, y + 21), who["means"], 14, UI.AMBER, "text", 0, r.end.x - k.end.x - 10.0)
	x = f.end.x + 16.0
	y += 42.0
	UI.over(self, Vector2(x, y + 13), sentence(who["state"]), 14, UI.TEXT, "text", 0, w)
	y += 22.0
	# ---- and what they say
	var say: String = d.get("say", "")
	var b := UI.snap(Rect2(x, y, w, r.end.y - y - 3.0))
	draw_rect(b, Color(0.0, 0.06, 0.09, 0.92) if on else Color(0.02, 0.03, 0.03, 0.85))
	UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.CYAN if on else UI.FAINT)
	var words := "\"%s\"" % say if say != "" else ("Says nothing. Looks at you." if on else ("There is nobody in to ask." if int(who["id"]) > 0 else "It is only a thing."))
	var v := UI.flow(words, 16, b.size.x - 28.0).slice(0, 3)
	for i in v.size():
		UI.text(self, Vector2(b.position.x + 15.0, b.get_center().y + 5.5 + (i - (v.size() - 1) * 0.5) * 21.0), v[i], 16, UI.CYAN if say != "" and on else UI.DIM)


## What is nobody, and no part of anybody: with the sign that it has on the shelves of the Store.
func _only_a_thing(r: Rect2, what: String) -> void:
	var px := minf(r.size.x, r.size.y)
	if what == "frame":
		UI.icon(self, r.get_center(), "hook", px * 0.5, Color(UI.DIM, 0.6))
	else:
		UI.emblem(self, r.get_center(), {"load": "cog", "cube": "cube"}.get(what, "box"), px * 0.62)


## The rail with whoever comes next: a zinc plate each, and the first of them at the gate. A press turns the glass to them.
func _next(r: Rect2) -> void:
	var y := r.position.y + 5.0
	draw_rect(UI.snap(Rect2(r.position.x, y - 2.5, r.size.x, 5.0)), Color("0a0a0c"))
	UI.ramp(self, Rect2(r.position.x, y - 1.8, r.size.x, 3.2), _iron()["edge"].lightened(0.2), _iron()["edge"].darkened(0.5))
	var v: Array = d.get("waits", [])
	if v.is_empty():
		UI.emboss(self, Vector2(r.get_center().x, r.position.y + 46), "Nobody waits", 14, 1, -1.0, Color(_iron()["edge"], 0.8), "label")
		return
	var w := 116.0
	var most := int((r.size.x + 5.0) / (w + 5.0))
	for i in mini(v.size(), most):
		var q: Dictionary = v[i]
		var sway := sin(_rail * 1.3 + i * 1.7) * 1.6
		var b := Rect2(r.position.x + 1.0 + i * (w + 5.0) + sway * 0.5, y + 7.0, w, 64)
		draw_line(Vector2(b.get_center().x - sway, y), b.position + Vector2(w * 0.5, 5.0), Color("0a0a0c"), 2.4, true)
		var id := "next%d" % i
		var f := Iron.docket(self, b, int(q["lot"]), q["kg"], q["letter"], int(q["clips"]), warm(id), int(q["id"]) == 0 or not q["on"])
		if q.has("lump"):
			DroidCard.picture(self, f.grow(-1.0), q, world, 1.0 if q["on"] else 0.55)
		elif int(q["id"]) == 0:
			_only_a_thing(f, q["what"])
		hot(id, b, Callable(), "%s: %s. %s%s" % [q["name"], q["state"], sentence(q["means"]), "" if q["far"] <= 0.0 else ". Here in %s" % _secs(q["far"])])
	if v.size() > most:
		UI.emboss(self, Vector2(r.end.x - 4.0, r.position.y + 44), "+%d" % (v.size() - most), 14, 2, -1.0, _iron()["edge"], "label")


# ------------------------------------------------------------- what can be asked of it

## A lever for each thing it can do. One that would do nothing just now has a pin through it, and says why.
func _levers(r: Rect2) -> void:
	var v: Array = d.get("levers", [])
	var n := v.size()
	if n == 0:
		return
	var w := minf(r.size.x / n, 118.0)
	var x := r.position.x + (r.size.x - w * n) * 0.5
	var px := 14
	var shown: Dictionary = {}
	for i in n:
		var l: Dictionary = v[i]
		var id := "lever:" + String(l["id"])
		var on: bool = l["id"] == chosen
		var dead: bool = l["why"] != "" and not (on and d.get("option", "") == l["id"])
		var c := Rect2(x + i * w, r.position.y, w, ARMS)
		Iron.lever(self, c, _v.get(l["id"], 0.0), house, on, dead, warm(id))
		Iron.label(self, Rect2(c.position.x + 4.0, c.end.y + 1.0, w - 8.0, 34.0), l["name"], house, on, dead, px)
		hot(id, Rect2(c.position, Vector2(w, ARMS + 36.0)), _choose.bind(l))
		if over == id or on and shown.is_empty():
			shown = l
	# ---- what that means; and under it what came of the last thing one did, or how things stand
	var g := UI.snap(Rect2(r.position.x, r.position.y + ARMS + 42.0, r.size.x, GLASS))
	Iron.well(self, g, house)
	UI.scan(self, g, 1.0)
	if shown.is_empty():
		return
	var why: String = shown["why"] if d.get("option", "") != shown["id"] else ""
	var one := UI.flow("%s. %s" % [String(shown["name"]).trim_suffix("."), why if why != "" else shown["about"]], 15, g.size.x - 24.0).slice(0, 2)
	var two := UI.flow(said if said != "" else d.get("words", ""), 14, g.size.x - 24.0).slice(0, 3 - one.size())
	var y := g.get_center().y + 5.0 - (one.size() + two.size() - 1) * 9.5
	for l in one:
		UI.text(self, Vector2(g.position.x + 12.0, y), l, 15, UI.AMBER if why != "" else UI.TEXT, "text", 0, g.size.x - 22.0)
		y += 19.0
	for l in two:
		UI.text(self, Vector2(g.position.x + 12.0, y), l, 14, (UI.AMBER if bad else UI.GLOW) if said != "" else UI.DIM, "text", 0, g.size.x - 22.0)
		y += 19.0


func _choose(l: Dictionary) -> void:
	if d.get("option", "") != "":
		bad = true
		said = "It is at work. What is down is what is being done."
		_said_t = 0.0
		game.sound("click", 0.4)
		return
	if l["why"] != "":
		bad = true
		said = l["why"]
		_said_t = 0.0
		game.sound("click", 0.5)
		return
	chosen = l["id"]
	said = ""
	game.sound("clunk", 0.6)


# ------------------------------------------------------------- something is between its teeth

func _stuck(r: Rect2) -> void:
	var g := UI.snap(r.grow_individual(0, 0, 0, -2))
	Iron.well(self, g, house, Color("120306"))
	var beat := 0.5 + 0.5 * sin(age * 5.0)
	UI.frame(self, g, Color(UI.RED, 0.35 + 0.4 * beat), 1.5)
	UI.icon(self, g.position + Vector2(30, 32), "warn", 30.0, Color(UI.RED, 0.6 + 0.4 * beat))
	var j: Dictionary = d.get("jam", {})
	UI.lit(self, g.position + Vector2(56, 27), "It has stuck", 19, Color("ff9db2"), "head")
	para(g.position + Vector2(56, 30), j.get("words", "Something is between its teeth, and it stands."), g.size.x - 72.0, 15, Color("ffc2cc"), 2)
	var ways: Array = j.get("ways", [])
	var y := g.position.y + 82.0
	for i in ways.size():
		var q: Dictionary = ways[i]
		var b := Rect2(g.position.x + 12.0, y + i * 50.0, g.size.x - 24.0, 44.0)
		button("jam%d" % i, Rect2(b.position, Vector2(186, 42)), q["name"], func(): way = q["id"]; _bar = 0.0; said = ""; game.sound("clang", 0.6), {"size": 15, "tone": "red" if q["id"] == "bar" else "metal", "off": way != "" or q["why"] != "", "on": way == q["id"], "tip": q["why"]})
		var v := UI.flow(q["about"], 14, b.size.x - 204.0)
		for k in mini(v.size(), 2):
			UI.text(self, Vector2(b.position.x + 200.0, b.get_center().y + 4.0 + (k - (mini(v.size(), 2) - 1) * 0.5) * 18.0), v[k], 14, Color("d8a8b0"))
		if way == q["id"]:
			UI.bar(self, Rect2(b.position.x + 200.0, b.end.y - 5.0, b.size.x - 200.0, 6.0), _bar / float(j.get("secs", 3.0)), "red")


# ------------------------------------------------------------- the hand on it

## The desk of the copyist has a form besides: five lines, and there is none for what she thinks of it (`another.gd`). Whoever is with one can be handed in there; the levers are for whoever is
## in the cradle already.
func _form_for_it(r: Rect2) -> void:
	button("form", r, "The form", func():
		var who := _who()
		var o := {"lot": lot}
		if int(who.get("id", 0)) > 0:
			o["id"] = int(who["id"])
		game.shut(self)
		game.open("another", o), {"emblem": "letter", "size": 14, "tip": "Somebody is to be made a second time: whose it is, what is wanted, and what it costs"})


func _hands_on(r: Rect2) -> void:
	var state: String = d.get("state", "")
	var m := _iron()
	var pale: Color = m["edge"].lightened(0.25)
	var ink: Color = m["enamel"] if house == 0 else m["ink"]
	# ---- how one goes about it
	var k := Vector2(r.position.x + 64.0, r.position.y + 50.0)
	Iron.dial(self, k, 46.0, slow, house, warm("dial"))
	# (whoever has no mouse turns it a notch further every time)
	hot("dial", Rect2(k - Vector2(52, 52), Vector2(104, 104)), _leaf_by.bind(1) if _by_keys else Callable(), "How one goes about it. Drag it, or roll it")
	if _down == "dial":
		var to := Iron.turned(k, mouse)
		if roundi(to * 4.0) != roundi(slow * 4.0):
			game.sound("tick", 0.4)
		slow = to
	UI.emboss(self, Vector2(k.x - 44.0, r.position.y + 108.0), "quick", 12, 1, -1.0, pale, "label")
	UI.emboss(self, Vector2(k.x + 46.0, r.position.y + 108.0), "slow", 12, 1, -1.0, pale, "label")
	UI.emboss(self, Vector2(k.x, r.position.y + 127.0), HOWS[clampi(roundi(slow * 4.0), 0, 4)], 13, 1, 138.0, ink, "label")
	# ---- the red one
	var p := Vector2(r.end.x - 58.0, r.position.y + 50.0)
	Iron.mushroom(self, p, 38.0, _red, warm("red"))
	hot("red", Rect2(p - Vector2(46, 46), Vector2(92, 92)), _strike, "Let the floor go on" if d.get("struck", false) else "Everything on this floor stands still")
	UI.emboss(self, Vector2(p.x, r.position.y + 113.0), "the whole", 12, 1, 118.0, pale, "label")
	UI.emboss(self, Vector2(p.x, r.position.y + 127.0), "floor", 12, 1, 118.0, pale, "label")
	# ---- the handle, and the key that holds it
	var x := k.x + 82.0
	var w := p.x - 62.0 - x
	var go := Rect2(x, r.position.y, w, 58.0)
	var work := state == "work"
	var held := state == "held"
	var can: bool = state in ["idle", "waits"] and d["levers"].any(func(l): return l["id"] == chosen and l["why"] == "")
	# (why one cannot: because nothing goes here at all just now, or because of whoever stands there)
	var why: String = "" if can else d.get("words", "")
	if not can and state in ["idle", "waits"]:
		for l: Dictionary in d["levers"]:
			if l["id"] == chosen and l["why"] != "":
				why = l["why"]
	if held:
		button("go", go, "Let it go on", _hold.bind(false), {"emblem": "press", "tone": "amber", "size": 20})
	elif work:
		button("go", go, "It is at it", Callable(), {"emblem": "press", "off": true, "size": 20})
	else:
		button("go", go, "Pull", _pull, {"emblem": "press", "tone": "amber", "size": 22, "off": not can, "tip": why})
	var h := Rect2(x, go.end.y + 7.0, w, 34.0)
	button("hold", h, "Hold it" if not held else "It is held", _hold.bind(true), {"icon": "pause", "tone": "metal", "size": 15, "off": not work, "tip": "It stands still, with whoever is in it. They are awake" if work else ""})
	# ---- how far it has got
	var z := UI.snap(Rect2(x, h.end.y + 9.0, w, 13.0))
	var long: float = maxf(d.get("long", 0.0), 0.01)
	if d.get("option", "") != "":
		UI.bar(self, z, float(d["t"]) / long, "ice" if held else ("red" if state != "work" else "amber"))
		UI.emboss(self, Vector2(z.end.x, z.end.y + 14.0), "%s of %s" % [_secs(d["t"]), _secs(long)], 12, 2, -1.0, pale, "label")
	else:
		UI.bar(self, z, 0.0, "amber")
	if st == "copyist":
		_form_for_it(Rect2(x, z.end.y + 20.0, w, 30.0))


func _pull() -> void:
	if _came(world.works_pull(lot, st, chosen, slow), "clunk"):
		game.sound("clang", 0.5)


func _hold(on: bool) -> void:
	_came(world.works_halt(lot, st, on), "servo", "It stands. So does whoever is in it." if on else "")


func _strike() -> void:
	var down: bool = not d.get("struck", false)
	_came(world.works_strike(lot, st, down), "clang", "Everything stands. One hears them, all of a sudden." if down else "It takes up its slack, with a jerk.")


## A notch of the dial for each click of the wheel over it.
func wheel(i: int) -> void:
	if over == "dial":
		slow = clampf((roundf(slow * 4.0) - i) / 4.0, 0.0, 1.0)
		game.sound("tick", 0.4)


# ------------------------------------------------------------- the slip

## It hangs out of the side of the desk, over whatever is behind it, until somebody tears it off.
func _slip_out(r: Rect2) -> void:
	var s: Dictionary = d.get("slip", {})
	if s.is_empty() or _out <= 0.0:
		return
	Iron.slot(self, Rect2(r.position.x - 8.0, r.position.y - 9.0, r.size.x + 24.0, 11.0), house, 0.5 + 0.5 * sin(age * 18.0) if _out < 1.0 else 0.0)
	var lines: Array = []
	for l: String in s.get("lines", []):
		# (what is too long for so narrow a sheet goes on in the next line)
		if l.begins_with("#") or l.begins_with("--"):
			lines.append(l)
		else:
			lines.append_array(Array(UI.flow(l, 13, r.size.x - 16.0, "mono")))
	var h := minf(26.0 + lines.size() * 17.2, r.size.y)
	# (it comes a line at a time)
	var k := floorf(_out * (lines.size() + 2.0)) / (lines.size() + 2.0)
	var q := Iron.strip(self, Rect2(r.position, Vector2(r.size.x, h)), lines, k, house, 13, sin(age * 1.1) * 2.0)
	if _out < 1.0:
		return
	if warm("slip") > 0.3:
		UI.frame(self, q.grow(2.0), UI.ICE, 1.0)
	hot("slip", q, func(): _came(world.works_slip(lot, st), "page", "Torn off. It is in your bag."), "Tear it off")


## A notch further, and from the last one back to the first: with the shoulders of a pad, or by pressing it.
func _leaf_by(i: int) -> void:
	slow = posmod(roundi(slow * 4.0) + i, 5) / 4.0
	game.sound("tick", 0.4)


static func _secs(t: float) -> String:
	return "%d s" % roundi(t) if t < 90.0 else "%d min %02d" % [int(t) / 60, int(t) % 60]


func key(e: InputEventKey) -> bool:
	if e.pressed and not e.echo:
		var n := e.keycode - KEY_1
		var v: Array = d.get("levers", [])
		if n >= 0 and n < v.size():
			_choose(v[n])
			return true
	return super(e)
