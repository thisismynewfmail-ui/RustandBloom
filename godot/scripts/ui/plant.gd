extends DroidPage
## The desk over the well. Everything that stands down there has a lamp on it, floor under floor, and behind the lamp is
## somebody, or nobody. What one asks of a machine here it does with whoever comes next. The long red one stops all of it, for as
## long as nobody who works there minds.

const FLOORS := ["The hall", "Receiving", "The stores", "Breaking", "The fire"]
const HOT := Color("ff7a2a")

var lot := Vector2i.ZERO
var d := {}
var pick := 0  # which of them, by its number in the house
var said := ""
var bad := false
var _t := 0.0
var _from := 0  # the first of those on the way who is to be seen


func begin(o: Dictionary) -> void:
	keeps = "desk"
	lot = o.get("lot", Vector2i.ZERO)
	pick = int(o.get("st", -1))
	_look()
	if _one().is_empty() and not d.get("rows", []).is_empty():
		pick = int(d["rows"][0]["st"])


func _look() -> void:
	d = world.plant(lot)


func _process(dt: float) -> void:
	super(dt)
	_t -= dt
	if _t <= 0.0:
		_t = 0.25
		_look()


func _one() -> Dictionary:
	for q: Dictionary in d.get("rows", []):
		if int(q["st"]) == pick:
			return q
	return {}


func paint() -> void:
	dim(0.35)
	var r := middle(1330, 736)
	var stands: bool = d.get("halted", false)
	var q := sheet(r, UI.fit(UI.cut(d.get("name", "The yard")), 15, "title", 520.0), "cog", "lamp_red" if stands else "lamp")
	if said != "":
		UI.text(self, Vector2(q.position.x + 8, q.position.y + 21), said, 15, UI.AMBER if bad else UI.GLOW, "text", 0, q.size.x - 20.0)
	else:
		UI.text(self, Vector2(q.position.x + 8, q.position.y + 21), "It stands. One can hear them from here." if stands else "Glass from one side to the other. Nobody down there can see who sits here, and all of them look up.", 15, UI.AMBER if stands else SUB, "text", 0, q.size.x - 20.0)
	var z := Rect2(q.position + Vector2(0, 34), q.size - Vector2(0, 34))
	if d.is_empty():
		nothing(z, "cog", "There are no wires on it. It was never connected to anything.")
		return
	var a := Rect2(z.position, Vector2(872, z.size.y - 108))
	_well(a, stands)
	_levers(Rect2(a.end.x + 14, z.position.y, z.end.x - a.end.x - 14, a.size.y))
	_foot(Rect2(z.position.x, a.end.y + 10, z.size.x, 98), stands)


## All five floors, one under another, as they are.
func _well(r: Rect2, stands: bool) -> void:
	var high := r.size.y / FLOORS.size()
	for i in FLOORS.size():
		var b := UI.snap(Rect2(r.position + Vector2(0, i * high), Vector2(r.size.x, high - 5.0)))
		# (the further down, the warmer)
		UI.ramp(self, b, Color("0a0d12").lerp(Color("2a0f06"), i / 4.0), Color("040608").lerp(Color("3c1606"), i / 4.0))
		UI.frame(self, b, Color("2a2c34").lerp(Color("5a2c14"), i / 4.0), 1.0)
		var tag := Rect2(b.position, Vector2(26, b.size.y))
		UI.ramp(self, tag, Color("3a3d47"), Color("23252c"))
		UI.upright(self, Vector2(tag.get_center().x + 5.0, tag.end.y - 6.0), FLOORS[i], 11)
		# the rail, and what the chain does with it
		var y := b.position.y + 7.0
		UI.hair(self, Rect2(tag.end.x + 4, y, b.size.x - 36, 2), Color("6a6e7a"))
		var x := tag.end.x + 4.0 + fposmod((0.0 if stands else age * 16.0 * d.get("pace", 1.0)) * (1.0 if i % 2 == 0 else -1.0), 34.0)
		while x < b.end.x - 10.0:
			draw_rect(Rect2(x, y - 1.5, 5, 5), Color("8a8e9a"))
			x += 34.0
		var v: Array = d["rows"].filter(func(q): return clampi(int(q["floor"]), 0, 4) == i)
		if v.is_empty():
			continue
		var wide := minf((b.size.x - 40.0) / v.size(), 172.0)
		for k in v.size():
			_window(UI.snap(Rect2(tag.end.x + 7.0 + k * wide, b.position.y + 15.0, wide - 6.0, b.size.y - 20.0)), v[k])


## One machine: what it is called, a lamp, and who is in it.
func _window(b: Rect2, q: Dictionary) -> void:
	var id := "m%d" % int(q["st"])
	var on: bool = int(q["st"]) == pick
	var still: bool = q["halted"] or d.get("halted", false)
	draw_rect(b, Color("0c1a16") if not on else Color("0f3a2d"))
	# it is hot, or it is full
	var h: float = clampf(maxf(q["heat"], 0.0), 0.0, 1.0)
	if h > 0.04:
		UI.ramp(self, Rect2(b.position.x, b.end.y - b.size.y * h, b.size.x, b.size.y * h), Color(HOT, 0.0), Color(HOT, 0.34 + 0.06 * sin(age * 7.0 + b.position.x)))
	if q.has("who"):
		draw_rect(b, Color(0.9, 0.1, 0.16, 0.10 + (0.08 * absf(sin(age * 3.1)) if not still else 0.0)))
	UI.frame(self, b, UI.GLOW if on else (Color("8a2434") if q.has("who") else Color("214a3e")), 2.0 if on else 1.0)
	var lamp := Color("3a3f48")
	if q["jam"] > 0.0:
		lamp = UI.RED if fmod(age, 0.6) < 0.3 else Color("4a0a14")
	elif still:
		lamp = Color("6a5a20")
	elif q["busy"]:
		lamp = Color("49e08a")
	else:
		lamp = Color("c8961e") if fmod(age + b.position.x, 2.4) < 1.2 else Color("6a5010")
	draw_circle(b.position + Vector2(10, 11), 4.5, lamp)
	draw_circle(b.position + Vector2(10, 11), 6.5, Color(lamp, 0.25))
	var name := String(q["calls"]).trim_prefix("the ")
	UI.text(self, b.position + Vector2(20, 16), name, 13, UI.TEXT if on else SUB, "label", 0, b.size.x - 24.0)
	var word: String = q["given"] if q.has("who") else String(q["what"])
	var hue := Color("ff9aa8") if q.has("who") else PALE
	if word == "":
		word = "something is in it" if q["jam"] > 0.0 else ("%d of %d" % [q["keeps"], q["places"]] if int(q["places"]) > 4 else ("stands" if still else "waits"))
	UI.text(self, b.position + Vector2(8, 35), word, 14, hue, "text", 0, b.size.x - 14.0)
	if q["busy"] and b.size.y > 52.0:
		var y := b.end.y - 10.0
		UI.hair(self, Rect2(b.position.x + 8, y, b.size.x - 16, 2), Color("123028"))
		var k := fposmod(age * 0.5, 1.0) if not still else 0.0
		UI.hair(self, Rect2(b.position.x + 8 + (b.size.x - 40.0) * k, y, 24, 2), UI.GLOW if not still else UI.FAINT)
		UI.text(self, Vector2(b.end.x - 8, y - 5), "%d s" % roundi(q["left"]), 11, UI.DIM, "label", 2)
	hot(id, b, _choose.bind(int(q["st"])), String(q["says"]))


func _choose(st: int) -> void:
	pick = st
	said = ""


## The one that has been chosen, and what can be had of it.
func _levers(r: Rect2) -> void:
	var q := _one()
	var g := UI.panel(self, r, UI.titled(String(q.get("name", "")))) if not q.is_empty() else UI.panel(self, r, "")
	draw_rect(g, UI.BLACK)
	if q.is_empty():
		return
	var x := g.position.x + 8.0
	var w := g.size.x - 16.0
	var y := g.position.y + 4.0
	y += para(Vector2(x, y), String(q["says"]), w, 15, SUB, 4) + 6.0
	# ---- who has it, or whom it has
	var b := UI.snap(Rect2(x, y, w, 40))
	draw_rect(b, Color("2a0a12") if q.has("who") else LINE_DEAD)
	UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.RED if q.has("who") else UI.FAINT)
	var word: String = q["given"] + " is in it." if q.has("who") else (UI.titled(String(q["what"])) + "." if String(q["what"]) != "" else "There is nobody in it.")
	UI.text(self, Vector2(x + 14, y + 25), word, 16, Color("ffc2cc") if q.has("who") else UI.DIM, "text", 0, w - 110.0)
	if q.has("who"):
		button("who", Rect2(b.end.x - 92, y + 5, 86, 30), "Look", func(): game.open("droid", {"id": int(q["who"])}), {"emblem": "lens", "size": 14})
	y += 50.0
	# ---- the levers: the next one that comes gets it
	y += UI.heading(self, Vector2(x, y), "With whoever comes next", w, UI.AMBER) + 2.0
	var ways: Array = q["ways"]
	for i in ways.size():
		var c := Rect2(x, y, w, 34)
		button("w%d" % i, c, UI.titled(String(ways[i]["calls"])), _ask.bind(i), {"left": true, "size": 15, "on": int(q["asked"]) == i, "tip": ways[i]["says"]})
		y += 38.0
	if ways.is_empty():
		y += para(Vector2(x, y), "It has no levers. It does what it does.", w, 14, UI.DIM, 2) + 6.0
	y += 6.0
	if q["jam"] > 0.0:
		y += para(Vector2(x, y), "Something has got into it. That has to come out by hand, and not from here.", w, 14, UI.AMBER, 3) + 4.0
	else:
		button("halt", Rect2(x, y, w, 40), "Set it going" if q["halted"] else "Stop it", _stop.bind(int(q["st"])), {"emblem": "cog", "tone": "amber" if q["halted"] else "red", "size": 16})
		y += 48.0
	# ---- and who is on the way
	if y + 60.0 < g.end.y:
		y += UI.heading(self, Vector2(x, y), "On the way", w) + 2.0
		var v: Array = d["line"]
		if v.is_empty():
			UI.text(self, Vector2(x + 2, y + 14), "Nobody, just now.", 14, UI.DIM)
		# (when there are more of them than there is room for, the last line is for turning over)
		var n := int((g.end.y - y - 4.0) / 36.0)
		if v.size() > n:
			n = maxi(1, int((g.end.y - y - 34.0) / 36.0))
		_from = _from if _from < v.size() else 0
		for i in range(_from, mini(v.size(), _from + n)):
			var c := UI.snap(Rect2(x, y, w, 33))
			var k := "l%d" % i
			draw_rect(c, LINE if warm(k) > 0.3 else LINE_LOW)
			UI.text(self, c.position + Vector2(10, 15), v[i]["given"], 14, UI.CYAN if v[i]["on"] else UI.DIM, "label", 0, w - 20.0)
			UI.text(self, c.position + Vector2(10, 29), v[i]["where"], 12, PALE, "text", 0, w - 20.0)
			hot(k, c, func(): game.open("droid", {"id": int(v[i]["id"])}))
			y += 36.0
		if v.size() > n:
			var last := _from + n >= v.size()
			button("turn", Rect2(x, y, w, 28), "From the beginning" if last else "%d behind them" % (v.size() - _from - n), _turn.bind(0 if last else _from + n), {"size": 13})


func _turn(to: int) -> void:
	_from = to


func _heard_it(word: String, well: String, noise := "clamp") -> void:
	bad = word != ""
	said = word if bad else well
	game.sound("click" if bad else noise, 0.7)
	_look()


func _ask(i: int) -> void:
	_heard_it(world.plant_ask(lot, pick, i), "The lever stays where it was put. Whoever comes next will find out.", "ratchet")


func _stop(st: int) -> void:
	var was: bool = _one().get("halted", false)
	_heard_it(world.plant_stop(lot, st), "It goes again." if was else "It stops. It takes a while about it.")


func _all() -> void:
	var was: bool = d.get("halted", false)
	_heard_it(world.plant_stop(lot, -1), "All of it takes a breath, and goes on." if was else "One after another they shut. Then it is quiet, and then it is not.", "press_slam" if not was else "hydraulic")


func _all_down() -> void:
	_heard_it(world.plant_down(lot), "It goes over a good deal more easily than one would think. All along the rail they turn to look.", "klaxon")


func _pace(by: float) -> void:
	world.plant_pace(lot, by)
	game.sound("ratchet", 0.5)
	_look()


## The long red one, how fast it goes, and what it has come to.
func _foot(r: Rect2, stands: bool) -> void:
	UI.plate(self, "cell", r)
	_twice_over("all", Rect2(r.position + Vector2(12, 14), Vector2(214, 70)), "Set all of it going" if stands else "Stop all of it", "Yes. All of it", _all, {"emblem": "press", "tone": "amber" if stands else "red", "size": 19})
	_twice_over("down", Rect2(r.position + Vector2(236, 14), Vector2(186, 70)), "All of them down", "Break the seal", _all_down, {"tone": "red", "size": 16, "tip": "There is a seal on that lever. It sends down everybody who is on the rail, whatever has been decided about them"})
	var x := r.position.x + 444.0
	UI.text(self, Vector2(x, r.position.y + 26), "Pace", 14, NAME, "label")
	var p: float = d.get("pace", 1.0)
	button("slow", Rect2(x, r.position.y + 38, 44, 40), "", _pace.bind(-0.1), {"icon": "minus", "tip": "Slower. It makes it no kinder"})
	UI.inset(self, Rect2(x + 50, r.position.y + 38, 66, 40))
	UI.lit(self, Vector2(x + 83, r.position.y + 65), "%d%%" % roundi(p * 100.0), 18, UI.AMBER if p > 1.2 else UI.GLOW, "label", 1)
	button("fast", Rect2(x + 122, r.position.y + 38, 44, 40), "", _pace.bind(0.1), {"icon": "plus", "tip": "Faster. They come closer together"})
	# ---- it counts them
	x += 196.0
	var v := [["Came in", "came"], ["To pieces", "apart"], ["Up again, whole", "whole"], ["Made anew", "remade"], ["All the way down", "down"], ["Of those, somebody", "somebody"]]
	var w := (r.end.x - x - 230.0) / 3.0
	for i in v.size():
		var at := Vector2(x + (i % 3) * w, r.position.y + 16.0 + (i / 3) * 38.0)
		UI.text(self, at + Vector2(0, 10), v[i][0], 12, PALE, "label", 0, w - 8.0)
		UI.lit(self, at + Vector2(0, 28), "%d" % int(d.get(v[i][1], 0)), 17, Color("ff9aa8") if v[i][1] == "somebody" else UI.GLOW, "label")
	# ---- and who works there, and where they are standing
	x = r.end.x - 226.0
	UI.text(self, Vector2(x, r.position.y + 24), "At work", 14, NAME, "label")
	var crew: Array = d.get("crew", [])
	for i in mini(crew.size(), 10):
		UI.text(self, Vector2(x + (i % 2) * 112.0, r.position.y + 39 + (i / 2) * 12.5), "%s, %s" % [crew[i]["given"], String(crew[i]["at"]).trim_prefix("the ")], 11, SUB, "text", 0, 108.0)
	if crew.is_empty():
		UI.text(self, Vector2(x, r.position.y + 44), "Nobody. It goes by itself.", 13, UI.DIM)
