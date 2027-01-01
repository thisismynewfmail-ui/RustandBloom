class_name GenesisPage
extends RefCounted
## The table a world is made on: ready-made ones on the left, a look at the land and at whoever lives on it in the middle, and on the right everything that
## can be settled about it beforehand. All of it comes from one list (`world/genesis.rs`): a dial that is added there is on this page.

## What one needs to have seen before one begins. The rest of the dials come out when somebody asks for all of them.
const FEW := ["land", "peaks", "rivers", "heat", "rain", "woods", "places", "crowd", "cities", "height", "years", "strife", "harvest", "blight"]
const SORTS := ["capital", "town", "village", "hamlet"]
const LEFT := 292.0
const MIDDLE := 512.0

var s: Screen  # whose glass it is painted on
var with: Dictionary  # name and seed, as whoever opened this has them
var now := {}  # what has been settled
var table := {}
var usual := {}
var preset := 0
var tab := 0
var full := false
var seen := {}
var busy := false
var said := ""
var _maker: BloomWorld  # nobody's world: it only makes land to be looked at
var _asked := ""
var _still := 0.0
var _about := ""
var _tones := []


func _init(screen: Screen, world: Dictionary) -> void:
	s = screen
	with = world
	table = BloomWorld.genesis_table()
	usual = table["usual"]
	now = usual.duplicate()
	said = BloomWorld.genesis_text(now)
	_tones = BloomWorld.map_realms().map(func(r): return r["tone"])
	_maker = BloomWorld.new()


func close() -> void:
	if _maker:
		_maker.free()
		_maker = null


## What a world is begun with: only what is not as usual, and nothing at all if everything is.
func told() -> Dictionary:
	var d := {}
	for k: String in now:
		if k != "text" and (k in ["size", "shape", "peoples"] or absf(float(now[k]) - float(usual[k])) > 0.0005):
			d[k] = now[k]
	return d


## The same in words.
func text() -> String:
	return ("%s: %s." % [table["presets"][preset]["name"], said]) if preset > 0 else said + "."


## One looks again when nobody has touched anything for a moment.
func process(dt: float) -> void:
	if _maker == null:
		return
	var want := "%d %s" % [int(with["seed"]), JSON.stringify(now)]
	if want != _asked and s._down == "":
		_still += dt
		if _still > 0.35:
			_asked = want
			_still = 0.0
			busy = true
			said = BloomWorld.genesis_text(now)
			_maker.genesis_look(int(with["seed"]), now, int(MIDDLE))
	elif want != _asked:
		_still = 0.0
	if busy:
		var d: Dictionary = _maker.genesis_seen()
		if d.has("image"):
			seen = d
		busy = d["busy"]


func _turn(key: String, v: float) -> void:
	now[key] = v
	preset = -1


func _take(i: int) -> void:
	preset = i
	now = Dictionary(table["presets"][i]["set"]).duplicate()


## Every dial somewhere, but seldom far from the middle, and never so that nobody could live there.
func _chance() -> void:
	now = usual.duplicate()
	preset = -1
	for p: Dictionary in table["pages"]:
		for k: Dictionary in p["knobs"]:
			if randf() < 0.55:
				var t := (randf() + randf()) * 0.5
				var far := lerpf(k["lo"], k["hi"], t)
				now[k["key"]] = snappedf(lerpf(k["usual"], far, 0.8), k["step"])
	now["shape"] = randi() % int(table["shapes"].size())
	now["size"] = [12000, 16000, 20000, 24000, 32000, 32000, 40000][randi() % 7]


func paint(q: Rect2, back: Callable, on: Callable) -> void:
	_about = ""
	var low := q.end.y - 50.0
	_ready_made(Rect2(q.position, Vector2(LEFT, low - q.position.y - 8.0)))
	_look_at_it(Rect2(q.position.x + LEFT + 12.0, q.position.y, MIDDLE, low - q.position.y - 8.0))
	_dials(Rect2(q.position.x + LEFT + MIDDLE + 24.0, q.position.y, q.size.x - LEFT - MIDDLE - 24.0, low - q.position.y - 8.0))
	# ---- along the foot of it
	s.button("back", Rect2(q.position.x, low, 120, 50), "Back", back, {"icon": "back", "tone": "metal", "size": 17})
	s.button("g_usual", Rect2(q.position.x + 128, low, 132, 50), "As usual", func(): _take(0), {"icon": "swap", "tone": "metal", "size": 15, "tip": "Every dial back to the middle"})
	s.button("g_chance", Rect2(q.position.x + 268, low, 150, 50), "Surprise me", _chance, {"icon": "dice" if BloomArt.has_emblem("dice") else "swap", "tone": "metal", "size": 15, "tip": "Turn all of them, with one's eyes shut"})
	s.button("go", Rect2(q.end.x - 250, low, 250, 50), "Who are you?", on, {"emblem": "spring", "size": 21, "tone": "amber"})
	s.toggle("g_full", Rect2(q.end.x - 436, low + 9.0, 178, 32), "All the dials", full, func(v): full = v, "Everything there is to turn, a page at a time")
	var b := UI.snap(Rect2(q.position.x + 426, low, q.end.x - 448 - q.position.x - 426, 50))
	s.draw_rect(b, Color("00231b"))
	UI.emblem(s, b.position + Vector2(22, 25), "bulb", 20.0)
	var v := UI.flow(_about if _about != "" else text(), 14, b.size.x - 52.0)
	for i in mini(v.size(), 2):
		UI.text(s, b.position + Vector2(42, (30.0 if v.size() < 2 else 21.0) + i * 18.0), v[i], 14, Color("a4ecd4"))


# ------------------------------------------------------------- what somebody has thought out already

func _ready_made(r: Rect2) -> void:
	var g := UI.panel(s, r, "Ready made")
	s.draw_rect(g, UI.BLACK)
	var v: Array = table["presets"]
	var h := floorf((g.size.y - 8.0) / v.size())
	for i in v.size():
		var k := "gp%d" % i
		var b := UI.snap(Rect2(g.position.x + 4, g.position.y + 4 + i * h, g.size.x - 8, h - 3.0))
		var hot := s.warm(k)
		var mine := preset == i
		s.draw_rect(b, Color("00543f") if mine else Color("001f18").lerp(Color("003d2f"), hot))
		if mine or hot > 0.0:
			s.draw_rect(Rect2(b.position, Vector2(3, b.size.y)), Color(UI.GLOW, 1.0 if mine else hot))
		UI.emblem(s, Vector2(b.position.x + 25, b.get_center().y), v[i]["sign"], minf(h * 0.66, 32.0), 1.0 if mine or hot > 0.4 else 0.72)
		UI.text(s, Vector2(b.position.x + 50, b.get_center().y - 2), v[i]["name"], 15, UI.GLOW if mine else Color("2fe0ae").lerp(Color("d6fff2"), hot), "label", 0, b.size.x - 58)
		UI.text(s, Vector2(b.position.x + 50, b.get_center().y + 14), v[i]["about"], 12, Color("5fa892"), "text", 0, b.size.x - 58)
		if s.over == k:
			_about = v[i]["about"]
		s.hot(k, b, _take.bind(i))


# ------------------------------------------------------------- what comes of it

func _look_at_it(r: Rect2) -> void:
	# its name, and the number it is made out of
	s.field("gname", Rect2(r.position, Vector2(232, 36)), with["name"], func(t): with["name"] = t, "what it is called")
	s.field("gseed", Rect2(r.position + Vector2(240, 0), Vector2(120, 36)), str(with["seed"]), func(t): with["seed"] = int(t) if String(t).is_valid_int() else String(t).hash(), "seed")
	s.button("gdice", Rect2(r.position + Vector2(368, 0), Vector2(r.size.x - 368, 36)), "Another", func(): with["seed"] = randi() % 1000000; with["name"] = BloomArt.word(with["seed"]), {"tone": "metal", "icon": "swap", "size": 15, "tip": "The same dials, and another world"})
	# ---- the land
	var side := minf(r.size.x, r.size.y - 36.0 - 8.0 - 112.0)
	var f := UI.snap(Rect2(r.position.x + (r.size.x - side) * 0.5, r.position.y + 44.0, side, side))
	s.draw_rect(f.grow(2.0), Color("000806"))
	s.draw_rect(f, Color("011614"))
	var km := float(now["size"]) / 1000.0
	if seen.has("image"):
		s.draw_texture_rect(seen["image"], f, false, Color(1, 1, 1, 0.5 if busy else 1.0))
		_who_lives_there(f)
	# how large it is, by a line that is so many kilometres long
	var long := 5.0 if km > 12.0 else 1.0
	var w := side * long / km
	var at := Vector2(f.position.x + 12.0, f.end.y - 12.0)
	s.draw_rect(Rect2(at - Vector2(4, 17), Vector2(w + 42.0, 23)), Color(0, 0.03, 0.03, 0.7))
	s.draw_rect(Rect2(at, Vector2(w, 2)), UI.TEXT)
	for e in 2:
		s.draw_rect(Rect2(at + Vector2(w * e - e * 1.5, -5), Vector2(1.5, 7)), UI.TEXT)
	UI.text(s, at + Vector2(w + 6.0, 3.0), "%d km" % int(long), 13, UI.TEXT, "label")
	UI.scan(s, f, 0.35)
	if busy or not seen.has("image"):
		var y := f.position.y + fposmod(s.age * 190.0, f.size.y)
		UI.ramp(s, Rect2(f.position.x, maxf(y - 60.0, f.position.y), f.size.x, minf(60.0, y - f.position.y)), Color(UI.GLOW, 0.0), Color(UI.GLOW, 0.22))
		s.draw_rect(Rect2(f.position.x, y, f.size.x, 1.5), Color(UI.GLOW, 0.8))
		UI.over(s, f.position + Vector2(12, 24), "the plates settle, the first rain falls" + ".".repeat(1 + int(s.age * 3.0) % 3), 15, UI.CYAN, "mono")
	UI.frame(s, f, Color("0a5f4a"), 1.5)
	# ---- and what there is to say about it
	var g := UI.snap(Rect2(r.position.x, f.end.y + 8.0, r.size.x, r.end.y - f.end.y - 8.0))
	s.draw_rect(g, Color("00130f"))
	UI.frame(s, g, Color("073f31"), 1.0)
	if not seen.has("image"):
		return
	var many: PackedInt64Array = seen["many"]
	var line := [
		["%d" % many[0], "capitals"], ["%d" % many[1], "towns"], ["%d" % many[2], "villages"], ["%d" % many[3], "hamlets"], [_grouped(seen["people"]), "people"], ["%d" % seen["ruins"], "ruins"]]
	var step := g.size.x / line.size()
	for i in line.size():
		var c := g.position.x + step * (i + 0.5)
		UI.lit(s, Vector2(c, g.position.y + 27), line[i][0], 20, UI.GLOW, "label", 1)
		UI.text(s, Vector2(c, g.position.y + 43), line[i][1], 12, UI.DIM, "label", 1)
	var kinds := PackedStringArray()
	for k: Dictionary in seen["kinds"]:
		kinds.append("%s %d%%" % [k["name"], roundi(k["share"] * 100.0)])
	UI.text(s, g.position + Vector2(10, 64), "%d%% land, %s km of rivers, mountains of %d m" % [roundi(seen["land"] * 100.0), _grouped(int(seen["rivers"])), int(seen["high"])], 13, Color("8fcdb8"), "text", 0, g.size.x - 20)
	UI.text(s, g.position + Vector2(10, 81), UI.titled(", ".join(kinds)), 13, Color("5fa892"), "text", 0, g.size.x - 20)
	var heavy: float = seen["weight"] / 1024.0
	UI.text(s, g.position + Vector2(10, 98), "Takes about %.1f GB of memory while one plays in it." % heavy, 13, UI.AMBER if heavy > 3.4 else Color("5fa892"), "text", 0, g.size.x - 20)
	# what they live by, and a few lines out of its chronicle
	var y := g.position.y + 115.0
	var by := PackedStringArray()
	for k: Dictionary in seen["by"]:
		by.append("%d %s" % [k["many"], k["name"]])
	if y < g.end.y - 4.0:
		UI.text(s, Vector2(g.position.x + 10, y), "Places that live by what they have: " + ", ".join(by), 13, Color("5fa892"), "text", 0, g.size.x - 20)
	y += 21.0
	for t: Dictionary in seen["told"]:
		if y > g.end.y - 6.0:
			break
		UI.text(s, Vector2(g.position.x + 92, y), "%d years ago" % t["ago"], 12, UI.AMBER, "label", 2)
		UI.text(s, Vector2(g.position.x + 100, y), t["text"], 13, Color("8fcdb8"), "text", 0, g.size.x - 110)
		y += 17.0


## What people call a country when they live in it.
static func _short(n: String) -> String:
	return UI.titled(n.trim_prefix("the ").trim_prefix("The "))


static func _grouped(n: int) -> String:
	return "%d,%03d" % [n / 1000, n % 1000] if n >= 1000 else str(n)


## The places there will be, where they will be, in the colours of their peoples.
func _who_lives_there(f: Rect2) -> void:
	var taken: Array[Rect2] = []
	var v: Array = seen["places"]
	for i in range(v.size() - 1, -1, -1):
		var p: Dictionary = v[i]
		var at: Vector2 = f.position + Vector2(p["at"]) * f.size
		var tone: Color = _tones[p["culture"]]
		match int(p["kind"]):
			0:
				continue
			1:
				s.draw_rect(Rect2(at - Vector2(3.5, 3.5), Vector2(7, 7)), Color(0, 0.03, 0.03, 0.9))
				s.draw_rect(Rect2(at - Vector2(2.4, 2.4), Vector2(4.8, 4.8)), tone)
			2:
				s.draw_rect(Rect2(at - Vector2(1.6, 1.6), Vector2(3.2, 3.2)), Color(tone, 0.95))
			_:
				s.draw_rect(Rect2(at - Vector2(1, 1), Vector2(2, 2)), Color(tone, 0.8))
		if int(p["kind"]) <= 2:
			_place(i, p, Rect2(at - Vector2(5, 5), Vector2(10, 10)))
	for i in v.size():
		var p: Dictionary = v[i]
		if int(p["kind"]) != 0:
			break
		var at: Vector2 = f.position + Vector2(p["at"]) * f.size
		var tone: Color = _tones[p["culture"]]
		s.draw_circle(at, 10.5, Color(0, 0.03, 0.03, 0.85))
		s.draw_arc(at, 10.0, 0.0, TAU, 28, tone, 1.6, true)
		UI.icon(s, at, "crest%d" % p["culture"], 13.0, tone)
		var wide := UI.width(p["name"], 13, "label") + 10.0
		var right := at.x + 14.0 + wide < f.end.x
		var b := Rect2(at.x + 13.0 if right else at.x - 13.0 - wide, at.y - 9.0, wide, 18.0)
		if not taken.any(func(t): return t.intersects(b)):
			taken.append(b)
			s.draw_rect(b, Color(0, 0.03, 0.03, 0.72))
			UI.text(s, b.position + Vector2(5, 13.4), p["name"], 13, tone.lightened(0.35), "label")
		_place(i, p, Rect2(at - Vector2(11, 11), Vector2(22, 22)))


func _place(i: int, p: Dictionary, b: Rect2) -> void:
	var k := "gat%d" % i
	if s.over == k:
		var by: String = p["by"]
		_about = "%s: %s of %s people." % [p["name"], "the capital" if int(p["kind"]) == 0 else ("a " + by + " " if by != "" else "a ") + SORTS[int(p["kind"])], _grouped(int(p["people"]))]
	s.hot(k, b, Callable())


# ------------------------------------------------------------- everything that can be settled

func _dials(r: Rect2) -> void:
	# ---- how large it is
	var y := r.position.y
	var g := UI.snap(Rect2(r.position.x, y, r.size.x, 60))
	s.draw_rect(g, Color("002e24"))
	UI.emblem(s, g.position + Vector2(26, 30), "atlas", 30.0)
	UI.text(s, g.position + Vector2(50, 25), "Size", 16, UI.GLOW, "label")
	var km := float(now["size"]) / 1000.0
	UI.text(s, g.position + Vector2(50, 44), "%s km²" % _grouped(int(km * km)), 13, Color("5fa892"), "text")
	s.slider("g_size", Rect2(g.position.x + 128, g.position.y + 6, g.size.x - 128 - 106, 34), now["size"], table["least"], table["most"], func(x): _turn("size", x), "%d km" % int(km), 1000.0)
	for m: int in [4, 16, 32, 48]:
		var t: float = (m * 1000.0 - table["least"]) / (table["most"] - table["least"])
		UI.text(s, Vector2(g.position.x + 128 + 9.0 + (g.size.x - 128 - 106 - 18.0) * t, g.end.y - 4.0), str(m), 11, UI.DIM, "label", 1)
	if s.over == "g_size":
		_about = "From one edge to the other, from 4,000 to 48,000 metres. On foot one crosses this one in about %s." % _walk(km)
	y += 66.0
	# ---- how it lies in the sea
	var shapes: Array = table["shapes"]
	var w := (r.size.x - 4.0 * (shapes.size() - 1)) / shapes.size()
	for i in shapes.size():
		var k := "gs%d" % i
		s.button(k, Rect2(r.position.x + i * (w + 4.0), y, w, 32), shapes[i]["name"], func(): _turn("shape", i), {"on": int(now["shape"]) == i, "size": 13})
		if s.over == k:
			_about = "%s: %s." % [shapes[i]["name"], shapes[i]["about"]]
	y += 40.0
	# ---- who was set down there
	var folk: Array = table["peoples"]
	w = (r.size.x - 4.0 * (folk.size() - 1)) / folk.size()
	for i in folk.size():
		var k := "gf%d" % i
		var here := int(now["peoples"]) >> i & 1 == 1
		var b := UI.snap(Rect2(r.position.x + i * (w + 4.0), y, w, 46))
		s.draw_rect(b, (Color("004a38") if here else Color("0a0d10")).lerp(Color("006b50"), s.warm(k) * 0.6))
		UI.frame(s, b, Color(_tones[i], 0.9) if here else Color("20272c"), 1.0)
		UI.icon(s, b.position + Vector2(w * 0.5, 17), "crest%d" % i, 20.0, _tones[i] if here else Color("3a444a"))
		UI.text(s, b.position + Vector2(w * 0.5, 41), _short(folk[i]["name"]), 11, UI.TEXT if here else Color("4b565c"), "label", 1, w - 2.0)
		if s.over == k:
			_about = "%s. %s" % [UI.titled(folk[i]["name"]), folk[i]["about"]] if here else "%s will not be there." % UI.titled(folk[i]["name"])
		s.hot(k, b, _plant.bind(i))
	y += 54.0
	# ---- and the dials, a page of them at a time
	var pages: Array = table["pages"]
	var knobs := []
	if full:
		var names := []
		for p: Dictionary in pages:
			names.append([p["name"], p["sign"]])
		s.tabs("gt", Rect2(r.position.x, y, r.size.x, 32), names, tab, func(i): tab = i)
		knobs = pages[tab]["knobs"]
		for i in pages.size():
			if s.over == "gt%d" % i:
				_about = pages[i]["about"]
	else:
		UI.heading(s, Vector2(r.position.x, y + 6.0), "What matters most", r.size.x, UI.DIM)
		for p: Dictionary in pages:
			for k: Dictionary in p["knobs"]:
				if k["key"] in FEW:
					knobs.append(k)
	y += 40.0
	var g2 := UI.snap(Rect2(r.position.x, y, r.size.x, r.end.y - y))
	s.draw_rect(g2, Color("00130f"))
	UI.frame(s, g2, Color("073f31"), 1.0)
	if full:
		UI.text(s, g2.position + Vector2(10, 21), pages[tab]["about"], 14, Color("8fcdb8"), "text", 0, g2.size.x - 20)
		g2 = g2.grow_individual(0, -26, 0, 0)
	var h := minf((g2.size.y - 8.0) / maxf(knobs.size(), 1.0), 46.0)
	for i in knobs.size():
		_dial(knobs[i], UI.snap(Rect2(g2.position.x + 10, g2.position.y + 5 + i * h, g2.size.x - 20, h)))


func _walk(km: float) -> String:
	var h := km / 12.0
	return "%d minutes" % int(h * 60.0) if h < 1.0 else ("an hour" if h < 1.25 else "%.1f hours" % h)


## Somebody is left out, or let in again. One people there has to be.
func _plant(i: int) -> void:
	var v := int(now["peoples"]) ^ (1 << i)
	if v & 511 != 0:
		_turn("peoples", v)


func _dial(k: Dictionary, r: Rect2) -> void:
	var key: String = k["key"]
	var v: float = now[key]
	var moved: bool = absf(v - k["usual"]) > k["step"] * 0.4
	var id := "g_" + key
	var mid := r.position.y + minf(r.size.y * 0.5 - 2.0, 16.0)
	UI.text(s, Vector2(r.position.x, mid + 5), k["name"], 14, UI.GLOW if moved else (UI.TEXT if s.warm(id) > 0.3 else Color("4fb698")), "label", 0, 164)
	var bar := Rect2(r.position.x + 172, mid - 15, r.size.x - 172 - 126, 30)
	# (where the middle of it is)
	var t: float = (k["usual"] - k["lo"]) / (k["hi"] - k["lo"])
	s.draw_rect(Rect2(bar.position.x + 8.0 + (bar.size.x - 18.0) * t, bar.position.y + 1.0, 2.0, 5.0), Color(UI.AMBER, 0.9 if moved else 0.35))
	s.slider(id, bar, v, k["lo"], k["hi"], func(x): _turn(key, x), "", k["step"])
	if r.size.y > 33.0:
		UI.text(s, Vector2(bar.position.x + 2, mid + 21), k["low"], 11, UI.FAINT.lightened(0.18), "text", 0, bar.size.x * 0.5)
		UI.text(s, Vector2(bar.end.x - 2, mid + 21), k["high"], 11, UI.FAINT.lightened(0.18), "text", 2, bar.size.x * 0.5)
	var word := "as usual"
	match String(k["how"]):
		"count": word = str(int(v))
		"years": word = "%d years" % int(v)
		"lean": word = "%+d" % roundi(v * 100.0) if moved else word
		"share": word = "%d%%" % roundi(v * 100.0)
		_: word = ("none" if v < 0.001 else "%d%%" % roundi(v * 100.0)) if moved else word
	UI.text(s, Vector2(r.end.x - 26, mid + 5), word, 14, UI.GLOW if moved else UI.DIM, "label", 2, 96)
	if moved:
		var b := Rect2(r.end.x - 21, mid - 10, 20, 20)
		UI.icon(s, b.get_center(), "swap", 14.0, UI.AMBER if s.warm(id + "!") > 0.4 else Color(UI.AMBER, 0.55))
		s.hot(id + "!", b, func(): _turn(key, k["usual"]), "As usual")
	if s.over == id:
		_about = "%s: %s" % [k["name"], k["about"]]
