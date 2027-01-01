extends DroidPage
## The dials of a display stand. It lies on the left and leaves the middle of the picture free, for what one turns here one sees over there while one turns it:
## whoever hangs in the field goes round, sinks, has their arms let down, and says something about it.
##
## The list of dials comes out of the library (`life/stand.rs`, `DIALS`), and so does everything that is said on the page about how it is to hang there. Nothing is
## decided here.

const WIDE := 520.0
const HIGH := 634.0
const FACE := Vector2(152, 172)
const OFTEN := 0.12
const GROUPS := [["Motion", "helix"], ["Hold", "lock"], ["Field", "beam"]]

var prop := 0
var d := {}
var tab := 0
var said := ""
var _said_t := 9.0
var _t := 0.0
var _plate := ""
var _low := 0.0


func begin(o: Dictionary) -> void:
	keeps = "desk"
	bubbles = true
	prop = int(o.get("prop", 0))
	tab = int(o.get("tab", 0))
	_glass_for(FACE)
	_look()
	if d.is_empty():
		close.call_deferred()
		return
	_plate = d.get("plate", "")


func open_space() -> Rect2:
	return Rect2(Vector2(WIDE + 30, 0), Vector2(size.x - WIDE - 30, size.y))


func _look() -> void:
	d = world.stand_page(prop)
	_sit(int(d.get("who", 0)), float(d.get("tall", 1.65)))


func _process(dt: float) -> void:
	super(dt)
	_said_t += dt
	_t -= dt
	if _t <= 0.0:
		_t = OFTEN
		_look()
		if d.is_empty():
			# (one has walked away from it, or somebody has carried it off)
			close()


## Only their face: the rest of them is over there.
func _watch(dt: float) -> void:
	_there = false
	var h: Vector3 = world.face_of(_sitting) if _sitting != 0 else Vector3.ZERO
	if h == Vector3.ZERO:
		return
	_there = true
	# (it is the face one wants to see: whoever hangs their head is looked at from below)
	var way: Vector3 = world.face_way(_sitting)
	var level := Vector2(way.x, way.z).length()
	face.face(h, atan2(-way.x, -way.z) if level > 0.2 else world.yaw_of(_sitting), 1.15, 0.02, 0.26 + turn, FOV, dt)
	_low = lerpf(_low, clampf(atan2(way.y, level), -1.0, 1.0), 1.0 - exp(-dt * 7.0))
	var mid := h + Vector3(0, 0.02, 0)
	var off := face.cam.global_position - mid
	off = off.rotated(off.cross(Vector3.UP).normalized(), _low)
	face.cam.global_transform = Transform3D(Basis.IDENTITY, mid + off).looking_at(mid, Vector3.UP)
	var c := face.cam.global_transform
	_lamp.global_position = c.origin + c.basis.x * -0.5 + c.basis.y * 0.45
	_lamp.light_color = Color(1.0, 0.97, 0.92).lerp(d.get("colour", Color.WHITE), 0.45)
	_lamp.light_energy = lerpf(1.9, 0.6, clampf(float(game.hud.me.get("lit", 1.0)) * 1.4, 0.0, 1.0))


func _did(word: String, noise: String) -> void:
	said = word
	_said_t = 0.0
	game.sound("click" if word != "" else noise, 0.6)
	_look()


func paint() -> void:
	if d.is_empty():
		return
	var r := Rect2(Vector2(14, maxf((size.y - HIGH) * 0.5 - 10, 8)), Vector2(WIDE, HIGH))
	var q := sheet(r, "Display stand", "capsule", "lamp_ice" if int(d["who"]) != 0 else "lamp")
	_whom(Rect2(q.position, Vector2(q.size.x, FACE.y)))
	var y := q.position.y + FACE.y + 10.0
	tabs("tabs", Rect2(q.position.x, y, q.size.x, 32), GROUPS, tab, func(i): tab = i)
	y += 42.0
	for v: Dictionary in d["dials"]:
		if v["group"] == GROUPS[tab][0]:
			_dial(Rect2(q.position.x, y, q.size.x, 50), v)
			y += 53.0
	# ---- what stands on it, and what one can do with all of it at once
	y = q.end.y - 98.0
	UI.text(self, Vector2(q.position.x, y + 20), "Name plate", 14, NAME, "label")
	field("plate", Rect2(q.position.x + 92, y, q.size.x - 92, 30), _plate, func(t): _plate = t; world.stand_plate(prop, t), "nobody has written anything on it", false, func(_t2): pass)
	y += 38.0
	var w := (q.size.x - 16.0) / 3.0
	button("chance", Rect2(q.position.x, y, w, 34), "At a venture", func(): _did(world.stand_reset(prop, true), "servo"), {"tone": "metal", "size": 14, "tip": "Every dial somewhere else"})
	button("reset", Rect2(q.position.x + w + 8, y, w, 34), "As new", func(): _did(world.stand_reset(prop, false), "servo"), {"tone": "metal", "size": 14, "tip": "Every dial back to where it was"})
	if int(d["who"]) != 0:
		button("down", Rect2(q.position.x + 2 * (w + 8), y, w, 34), "Let them down", func(): _did(world.stand_down(prop), "tick"), {"size": 14, "tip": "The field goes off"})
	elif not d.get("theirs", false):
		button("up", Rect2(q.position.x + 2 * (w + 8), y, w, 34), "Put them up", func(): _did(world.stand_up(prop, -1), "tick"), {"size": 14, "off": int(d["next"]) == 0, "tip": String(d["next_name"]) if int(d["next"]) != 0 else "Bring somebody up to it on a chain, or have them follow you"})
	if said != "" and _said_t < 6.0:
		UI.text(self, Vector2(q.position.x, q.end.y - 6), said, 14, UI.AMBER, "text", 0, q.size.x)


## Whoever is in it, behind glass, and how it is for them; or who could be.
func _whom(b: Rect2) -> void:
	var f := Rect2(b.position, FACE)
	var who: int = d["who"]
	_behind_glass(f, "Nobody is in it." if who == 0 else "")
	var x := f.end.x + 14.0
	var w := b.end.x - x
	var y := b.position.y
	if who == 0:
		UI.text(self, Vector2(x, y + 20), "The field is off", 18, NAME, "head")
		var v := UI.flow("The plate is let into the floor. It takes nobody whom the house has not brought to it." if d.get("theirs", false) else "Look at the plate with somebody in a capsule and press the key for capsules, or bring somebody up to it on a chain.", 14, w)
		for i in v.size():
			UI.text(self, Vector2(x, y + 44 + i * 18), v[i], 14, SUB)
		var kept: Array = d["capsules"]
		for i in mini(kept.size(), 6):
			var c: Dictionary = kept[i]
			var k := Rect2(x + (i % 2) * (w * 0.5 + 2), y + 102 + (i / 2) * 24.0, w * 0.5 - 2, 22)
			button("cap%d" % i, k, c["name"], func(): _did(world.stand_up(prop, i), "tick"), {"size": 13, "tip": "Out of the capsule, and up there"})
		return
	UI.text(self, Vector2(x, y + 19), d["name"], 18, NAME, "head", 0, w)
	UI.text(self, Vector2(x, y + 39), d["doing"], 14, SUB, "text", 0, w)
	var s: float = d["strain"]
	y += 50.0
	_gauge(Rect2(x, y, w, 22), "Comfort", 1.0 - s, "green" if s < 0.28 else ("amber" if s < 0.6 else "red"), d["comfort"])
	_gauge(Rect2(x, y + 24, w, 22), "Hope", d["hope"], "green" if d["hope"] > 0.5 else ("amber" if d["hope"] > 0.2 else "red"), "")
	_gauge(Rect2(x, y + 48, w, 22), "Fear", d["fear"], "red", "")
	var h: float = d["hours"]
	var t := "Up there since just now." if h < 0.5 else ("Up there for an hour." if h < 1.5 else "Up there for %d hours." % roundi(h))
	UI.text(self, Vector2(x, y + 90), t, 14, SUB, "text", 0, w)
	UI.text(self, Vector2(x, y + 108), ("Worst of it: %s." % d["worst"]) if d["worst"] != "" else "Neither hungry, thirsty nor tired.", 14, LACK if d["worst"] != "" else PALE, "text", 0, w)


func _gauge(b: Rect2, name: String, v: float, kind: String, words: String) -> void:
	UI.text(self, b.position + Vector2(0, 16), name, 14, NAME, "label")
	var w := b.size.x - 74.0 - (112.0 if words != "" else 0.0)
	UI.bar(self, Rect2(b.position.x + 70, b.position.y + 4, w, 13), clampf(v, 0.0, 1.0), kind)
	if words != "":
		UI.text(self, Vector2(b.end.x, b.position.y + 16), words, 14, SUB, "text", 2)


## One dial: its name, a sentence about it, and as far as it goes.
func _dial(b: Rect2, v: Dictionary) -> void:
	var id: String = v["id"]
	var x: float = v["v"]
	if float(v["step"]) >= float(v["hi"]) - float(v["lo"]):
		toggle(id, Rect2(b.position + Vector2(0, 6), Vector2(b.size.x, 30)), "%s  -  %s" % [v["name"], v["about"]], x > 0.5, func(on): _turned(id, 1.0 if on else 0.0))
		return
	UI.text(self, b.position + Vector2(0, 14), v["name"], 15, NAME, "label")
	var n := UI.width(String(v["name"]), 15, "label") + 12.0
	UI.text(self, b.position + Vector2(n, 14), v["about"], 13, PALE, "text", 0, b.size.x - n)
	var r := Rect2(b.position + Vector2(0, 17), Vector2(b.size.x - 96, 28))
	var unit: String = v["unit"]
	var says := ""
	if unit == "hue":
		# (a colour is no number: it is shown)
		for i in 48:
			UI.hair(self, Rect2(r.position.x + 9 + (r.size.x - 18) * i / 48.0, r.position.y + 1, (r.size.x - 18) / 48.0 + 0.5, 4), Color.from_hsv(i / 48.0, 0.85, 0.95))
		var c: Color = d["colour"]
		draw_rect(UI.snap(Rect2(r.end.x + 16, r.position.y + 3, 64, 22)), c)
		UI.frame(self, UI.snap(Rect2(r.end.x + 16, r.position.y + 3, 64, 22)), Color(0, 0, 0, 0.8), 1.0)
	elif unit == "m":
		says = "%d cm" % roundi(x * 100.0)
	elif unit == "":
		says = "%d %%" % roundi(x * 100.0)
	else:
		says = "%d%s" % [roundi(x), unit]
	slider(id, r, x, v["lo"], v["hi"], func(y): _turned(id, y), says, v["step"])


func _turned(id: String, v: float) -> void:
	var w: String = world.stand_dial(prop, id, v)
	if w != "":
		said = w
		_said_t = 0.0
	# (at once on the page, whatever the world is doing)
	for q: Dictionary in d.get("dials", []):
		if q["id"] == id:
			q["v"] = v
	_t = minf(_t, 0.05)
