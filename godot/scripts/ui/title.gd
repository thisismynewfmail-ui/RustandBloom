extends Screen
## The front door: a ruin in flower, somebody waiting in it, and the way in.

const ABOUT := ["Green valleys, market crosses, long suppers.", "Stone, heraldry, debts of honour.", "Glass towers and corner cafes.", "Neon, noodles, and other people's data.", "Concrete, sirens, and the long war.", "Snow, tea, and red gates.", "Halls under the mountain.", "Tar, rope and bad weather.", "Bone temples in the dry country."]
const PLACES := ["Village", "Town", "Capital"]
const HINTS := ["The bell means the same thing everywhere.", "Rust on the outside. You do not want to know about the inside.", "Shopkeepers go home at night. So should you.", "Anyone can be talked to. Not everyone can be talked round.", "They count us. Nobody knows what they do with the number."]

## What the peoples are called: the same names that everybody uses who lives there.
var _folk: Array = BloomWorld.map_realms().slice(0, 9).map(func(r): return String(r["name"]).substr(0, 1).to_upper() + String(r["name"]).substr(1))
var stage: Diorama
var page := ""  # "", new, load
var worlds := []
var o := {"name": "", "seed": 0, "lore": false, "mind": false}
var me := {"given": "", "family": "", "male": false, "culture": 0, "age": 24.0, "seed": 1, "place": "village"}
var making := false
var told := []
var done := 0.0
var listening := false  # the world is waiting for a storyteller
var word := ""
var signal_ := ""  # what whoever would tell the lore says of itself
var asked := ""


func begin(_o: Dictionary) -> void:
	randomize()
	o["seed"] = randi() % 1000000
	# (a setting for all worlds: the page shows how it stands)
	o["mind"] = bool(Prefs.v["llm_all"])
	me["seed"] = randi() % 1000000
	o["name"] = BloomArt.word(o["seed"])
	stage = Diorama.new()
	add_child(stage)
	move_child(stage, 0)
	stage.setup(Prefs.v["favourite"])
	worlds = Worlds.all()


func finish() -> void:
	pass


func key(e: InputEventKey) -> bool:
	if e.is_action("menu") and making:
		_leave_off()
		return true
	if e.is_action("menu") and page != "":
		page = ""
		stage.recast(Prefs.v["favourite"])
		return true
	return false


func _process(dt: float) -> void:
	super(dt)
	stage.look_at_cursor(mouse / maxf(size.x, 1.0), dt)
	if making and game.world:
		var p: Dictionary = game.world.progress()
		done = lerpf(done, p["done"], 1.0 - exp(-dt * 3.0))
		listening = p["listening"]
		if p["text"] != "" and (told.is_empty() or told[-1] != p["text"]):
			told.append(p["text"])
			if told.size() > 9:
				told.pop_front()
	elif page == "new" and (o["lore"] or o["mind"]):
		_sound_out()


## Is there anybody at the other end of the wire? Asked once for every address, while the page is open.
func _sound_out() -> void:
	var at: String = str(Prefs.v["llm_url"]) + str(Prefs.v["llm_key"])
	if asked != at:
		asked = at
		signal_ = "..."
		BloomArt.inspect("title", Prefs.v["llm_url"], Prefs.v["llm_key"])
	elif signal_ == "...":
		var d = BloomArt.collect("title")
		if d:
			signal_ = "%s. The world will tell its own past." % String(d["error"]).trim_suffix(".") if d.has("error") else "%s is listening." % (d["model"] if d.get("model", "") != "" else "It")


func failed(why: String) -> void:
	making = false
	page = ""
	word = why


func paint() -> void:
	var a := clampf(age / 0.8, 0.0, 1.0)
	var dark := Color(0.0, 0.03, 0.035, 0.86 * a)
	draw_polygon([Vector2.ZERO, Vector2(900, 0), Vector2(700, size.y), Vector2(0, size.y)], [dark, Color(dark, 0), Color(dark, 0), dark])
	if page == "" or making:
		_wires(a)
	# the name: half of it in old iron, half of it in light
	var p := Vector2(70, 142)
	var px := 80
	UI.shadow(self, Rect2(p + Vector2(0, -50), Vector2(820, 36)), 60, 0.22)
	UI.emboss(self, p + Vector2(1.5, 2.5), "RUST", px, 0, -1.0, Color("4a2417", a))
	UI.emboss(self, p, "RUST", px, 0, -1.0, Color("b7795a", a))
	var w := UI.width("RUST", px, "head")
	UI.lit(self, p + Vector2(w + 24, -4), "&", 50, Color(UI.SILVER, a), "head")
	var x := p.x + w + 24 + UI.width("&", 50, "head") + 24
	UI.lit(self, Vector2(x, p.y), "BLOOM", px, Color(UI.GLOW, a), "head")
	UI.vine(self, Vector2(x + UI.width("BLOOM", px, "head") * 0.72, p.y - 62), 1.0, 1.7)
	draw_rect(Rect2(p + Vector2(2, 18), Vector2(minf(age * 900.0, x + UI.width("BLOOM", px, "head") - p.x - 4), 2)), Color(UI.EDGE, a))
	UI.text(self, p + Vector2(3, 44), "> everything here was planted" + ("_" if fmod(age, 1.0) < 0.5 else ""), 19, Color(UI.CYAN, a), "mono")
	if making:
		_making()
		return
	match page:
		"new": _new()
		"load": _load()
		_: _front()
	UI.over(self, Vector2(size.x - 20, size.y - 16), "For adults. Contains horror, violence and gore.", 14, Color(UI.TEXT, 0.8), "text", 2)


## Roots, or wires: they come out of the dark and go into the panel.
func _wires(a: float) -> void:
	var sway := func(i: int) -> Vector2: return Vector2(sin(age * 0.31 + i * 1.7) * 7.0, cos(age * 0.23 + i * 2.3) * 5.0)
	var low := size.y
	var set := [
		[Vector2(-30, 60), Vector2(240, 30), Vector2(150, 330), Vector2(-60, -190), 24.0, Color("12463a")],
		[Vector2(-30, 240), Vector2(130, -30), Vector2(110, 420), Vector2(-150, -50), 15.0, Color("2b3a40")],
		[Vector2(-30, low - 190), Vector2(240, -60), Vector2(330, low - 230), Vector2(20, 170), 20.0, Color("0f5a46")],
		[Vector2(-30, low - 60), Vector2(330, 40), Vector2(480, low - 270), Vector2(30, 260), 28.0, Color("2a2f34")],
		[Vector2(120, low + 30), Vector2(40, -170), Vector2(420, low - 250), Vector2(0, 120), 11.0, Color("1d8a4a")],
		[Vector2(430, low + 30), Vector2(-60, -190), Vector2(560, low - 300), Vector2(-20, 170), 17.0, Color("184f42")],
		[Vector2(700, low + 30), Vector2(-30, -200), Vector2(590, low - 340), Vector2(120, 120), 9.0, Color("3a3f45")],
	]
	for i in set.size():
		var s: Array = set[i]
		var j: Vector2 = sway.call(i)
		UI.cable(self, UI.curve(s[0], s[1] + j, s[2], s[3] - j), s[4], Color(s[5], a))


## A sheet of glass with a terminal on it, leaning away. Returns the space inside.
func _terminal(at: Vector2, s: Vector2) -> Rect2:
	slant(Transform2D(Vector2(1.0, -0.085), Vector2(0.0, 1.0), at))
	var r := Rect2(Vector2.ZERO, s)
	draw_rect(r.grow(9.0), Color(0.0, 0.01, 0.01, 0.55))
	draw_rect(r.grow(5.0), Color("26241f"))
	draw_rect(r, Color("141310"))
	UI.scan(self, r)
	UI.frame(self, r, UI.WIRE, 1.6)
	UI.frame(self, r.grow(2.5), Color(UI.WIRE, 0.18), 2.5)
	hot("sheet", r, Callable())
	return r.grow_individual(-18, -14, -18, -14)


func _front() -> void:
	var v := []
	if worlds.size() > 0:
		v.append(["Continue", "<%s>" % worlds[0]["name"], func(): _open(worlds[0])])
	v.append(["New world", "<%s>" % o["name"], func(): page = "new"; _sketch()])
	if worlds.size() > 0:
		v.append(["Saved worlds", "<%d>" % worlds.size(), func(): page = "load"])
	v.append(["Settings", "<adjust>", func(): game.open("settings")])
	v.append(["Quit", "<sleep>", func(): game.leave()])
	var q := _terminal(Vector2(74, 262), Vector2(600, 74 + v.size() * 56))
	UI.lit(self, q.position + Vector2(0, 20), ">MAIN MENU", 25, UI.CYAN, "mono")
	for i in v.size():
		var t := clampf((age - 0.25 - i * 0.08) / 0.3, 0.0, 1.0)
		var k := "f%d" % i
		var b := Rect2(q.position.x - 8, q.position.y + 40 + i * 56, q.size.x + 16, 50)
		var on := warm(k)
		if on > 0.0:
			draw_rect(b, Color(UI.WIRE, 0.20 * on))
			draw_rect(Rect2(b.position, Vector2(4, b.size.y)), Color(UI.CYAN, on))
		var y := b.get_center().y + 9
		var col := UI.CYAN.lerp(Color.WHITE, on * 0.7)
		# it types itself
		var s := "[%s]" % v[i][0]
		s = s.left(int(s.length() * t))
		UI.lit(self, Vector2(b.position.x + 16, y), s, 27, col, "mono")
		if t >= 1.0:
			var rest := UI.fit(v[i][1], 21, "mono", 230.0)
			var x0 := b.position.x + 30 + UI.width(s, 27, "mono")
			var x1 := b.end.x - 14 - UI.width(rest, 21, "mono")
			var dot := x0
			while dot < x1 - 14.0:
				draw_rect(Rect2(dot, y - 3, 2.5, 2.5), Color(UI.CYAN, 0.45))
				dot += 13.0
			UI.text(self, Vector2(x1, y - 1), rest, 21, Color(col, 0.85), "mono")
		hot(k, b, v[i][2])
	slant()
	if worlds.size() > 0:
		UI.over(self, Vector2(86, 262 + 74 + v.size() * 56 + 32), "%s, %s" % [worlds[0]["name"], worlds[0].get("when", "")], 15, UI.TEXT)
	if word != "":
		para(Vector2(74, size.y - 120), word, 640, 16, UI.AMBER)
	var fav: Dictionary = Prefs.v["favourite"]
	if fav.has("name"):
		var s := "%s, %s" % [fav["name"], fav.get("role", "")]
		var w := UI.width(s, 17, "label") + 44
		var b := Rect2(size.x - 260 - w * 0.5, size.y - 78, w, 36)
		UI.shadow(self, b, 8)
		UI.plate(self, "strip", b)
		UI.lit(self, Vector2(b.get_center().x, b.position.y + 24), s, 17, UI.GLOW, "label", 1)


# ------------------------------------------------------------- beginning

func _sketch() -> void:
	stage.recast({"look": BloomWorld.sketch(me)})


func _new() -> void:
	var r := Rect2(56, 208, 800, size.y - 232)
	hot("sheet", r, Callable())
	var q := _window(r, "New world", "grow")
	var x := q.position.x
	var y := q.position.y
	var wide := q.size.x
	y += UI.heading(self, Vector2(x, y), "The world", wide)
	UI.text(self, Vector2(x, y + 24), "Name", 16, UI.TEXT, "bold")
	field("name", Rect2(x + 60, y, 276, 36), o["name"], func(t): o["name"] = t)
	UI.text(self, Vector2(x + 358, y + 24), "Seed", 16, UI.TEXT, "bold")
	field("seed", Rect2(x + 408, y, 180, 36), str(o["seed"]), func(t): o["seed"] = int(t) if String(t).is_valid_int() else String(t).hash())
	knob("dice", Vector2(x + 622, y + 18), 19, "swap", func(): o["seed"] = randi() % 1000000; o["name"] = BloomArt.word(o["seed"]), false, "Another world")
	y += 46
	toggle("lore", Rect2(x, y, 330, 30), "Language model writes the lore", o["lore"], func(v): o["lore"] = v, "Histories, books and names are told by the model in Settings, on top of the world's own reckoning")
	toggle("mind", Rect2(x + 358, y, 310, 30), "True LLM Mode", o["mind"], func(v): o["mind"] = v, "The model is everyone's mind. Slow, and strange.")
	y += 36
	if o["lore"] or o["mind"]:
		var ok := signal_.ends_with("listening.")
		UI.icon(self, Vector2(x + 10, y + 12), "signal", 16, UI.GLOW if ok else UI.AMBER)
		UI.text(self, Vector2(x + 26, y + 17), "%s: %s" % [Prefs.v["llm_url"], signal_ if signal_ != "" else "..."], 14, UI.TEXT if ok else UI.AMBER, "text", 0, wide - 170)
		button("wire", Rect2(x + wide - 132, y - 2, 132, 28), "Change", func(): asked = ""; game.open("settings", {"tab": 5}), {"icon": "gear", "size": 13, "tone": "metal"})
		y += 32
	y += 8
	y += UI.heading(self, Vector2(x, y), "You", wide)
	field("given", Rect2(x, y, 226, 36), me["given"], func(t): me["given"] = t, "Given name")
	field("family", Rect2(x + 238, y, 226, 36), me["family"], func(t): me["family"] = t, "Family name")
	button("sex", Rect2(x + 476, y - 1, 118, 38), "Man" if me["male"] else "Woman", func(): me["male"] = not me["male"]; _sketch(), {"icon": "person"})
	knob("face", Vector2(x + 622, y + 18), 19, "swap", func(): me["seed"] = randi() % 1000000; _sketch(), false, "Another face")
	y += 48
	UI.text(self, Vector2(x, y + 22), "Age", 16, UI.TEXT, "bold")
	slider("age", Rect2(x + 60, y, 404, 30), me["age"], 18.0, 75.0, _age, "%d" % int(me["age"]), 1.0)
	y += 44
	UI.text(self, Vector2(x, y + 14), "Of the people of", 16, UI.TEXT, "bold")
	y += 24
	var cw := (wide - 16.0) / 3.0
	for i in _folk.size():
		button("c%d" % i, Rect2(x + (i % 3) * (cw + 8), y + (i / 3) * 44, cw, 39), _folk[i], func(): me["culture"] = i; _sketch(), {"on": me["culture"] == i, "tip": ABOUT[i], "icon": "crest%d" % i, "left": true, "size": 16})
	y += 142
	UI.text(self, Vector2(x, y + 25), "Waking in a", 16, UI.TEXT, "bold")
	for i in 3:
		button("p%d" % i, Rect2(x + 110 + i * 142, y, 134, 38), PLACES[i], func(): me["place"] = PLACES[i].to_lower(), {"on": me["place"] == PLACES[i].to_lower()})
	button("back", Rect2(x, q.end.y - 52, 160, 52), "Back", func(): page = ""; stage.recast(Prefs.v["favourite"]), {"icon": "back", "tone": "metal", "size": 18})
	button("go", Rect2(x + wide - 260, q.end.y - 52, 260, 52), "Begin", _begin, {"icon": "grow", "size": 23, "tone": "amber"})


## A frame at the left of the page, with a key that leads back.
func _window(r: Rect2, title: String, icon: String) -> Rect2:
	var q := UI.window(self, r, title, icon, "lamp", 0.86 + 0.14 * sin(age * 2.1))
	var x := Rect2(r.end.x - 38.4, r.position.y + 9.0, 31, 31)
	UI.plate(self, "lkey_hot" if warm("close") > 0.4 else "lkey", x)
	UI.stamp(self, x.get_center(), "close", 20.0)
	hot("close", x, func(): page = ""; stage.recast(Prefs.v["favourite"]), "Back")
	return q


func _age(v: float) -> void:
	var was := int(me["age"] / 6.0)
	me["age"] = v
	if int(v / 6.0) != was:
		_sketch()


func _begin() -> void:
	if String(o["name"]).strip_edges() == "":
		o["name"] = BloomArt.word(o["seed"])
	making = true
	told = []
	done = 0.0
	var w := {"seed": int(o["seed"]), "name": Worlds.free_name(o["name"])}
	if o["lore"]:
		w["lore"] = 1
	if o["mind"] != bool(Prefs.v["llm_all"]):
		Prefs.put("llm_all", o["mind"])
	game.start(w, me.duplicate())


func _making() -> void:
	var at := Vector2(70, size.y - 352)
	var q := _terminal(at + Vector2(0, 60), Vector2(minf(size.x - 180, 940), 250))
	UI.lit(self, q.position + Vector2(0, 18), ">GENESIS  %d%%" % int(done * 100.0), 23, UI.CYAN, "mono")
	for i in told.size():
		var a := 1.0 - (told.size() - 1 - i) * 0.10
		var last := i == told.size() - 1
		UI.text(self, q.position + Vector2(0, 44 + i * 19), ("> " if last else "  ") + String(told[i]) + ("_" if last and fmod(age, 0.6) < 0.3 else ""), 17, Color(UI.CYAN if last else UI.WIRE, a), "mono", 0, q.size.x)
	UI.bar(self, Rect2(q.position.x, q.end.y - 14, q.size.x, 22), done, "ice")
	slant()
	# (nobody has to sit it out)
	var y := size.y - 62.0
	button("leave", Rect2(640, y, 150, 38), "Leave off", _leave_off, {"icon": "back", "tone": "metal", "size": 16, "tip": "Back to the menu. Nothing has been made yet."})
	if listening:
		button("hush", Rect2(802, y, 262, 38), "Go on without the model", func(): game.world.hush(), {"icon": "chip", "tone": "amber", "size": 16, "tip": "What it has told by now is kept. The world tells the rest itself."})
	UI.over(self, Vector2(74, size.y - 18), HINTS[int(age / 7.0) % HINTS.size()], 17, UI.TEXT)


## Think better of it.
func _leave_off() -> void:
	game.abandon()
	making = false
	listening = false
	told = []
	page = "new" if o["name"] != "" else ""
	_sketch()


# ------------------------------------------------------------- going back

func _load() -> void:
	var r := Rect2(56, 208, 840, size.y - 232)
	hot("sheet", r, Callable())
	var q := _window(r, "Saved worlds", "disk")
	rows("w", Rect2(q.position, q.size - Vector2(0, 66)), worlds.size(), 104.0, func(i: int, b: Rect2):
		var w: Dictionary = worlds[i]
		var k := "w%d" % i
		var c := b.grow_individual(0, 0, -4, -8)
		UI.card(self, c, UI.CARD if warm(k) < 0.4 else UI.CARD_HIGH, UI.EDGE if warm(k) < 0.4 else UI.ICE)
		var t: Texture2D = w.get("pic")
		var f := Rect2(c.position + Vector2(9, 9), Vector2(138, 78))
		draw_rect(f.grow(1.5), Color("000806"))
		if t:
			draw_texture_rect(t, f, false, Color(0.86, 1.0, 0.96))
			UI.scan(self, f)
		else:
			UI.icon(self, f.get_center() - Vector2(0, 8), "globe", 30, UI.FAINT)
			UI.text(self, f.get_center() + Vector2(0, 26), "no picture", 12, UI.FAINT, "mono", 1)
		UI.lit(self, c.position + Vector2(164, 35), w["name"], 23, UI.GLOW, "label", 0, c.size.x - 230)
		UI.text(self, c.position + Vector2(164, 59), w.get("who", ""), 16, UI.TEXT, "text", 0, c.size.x - 230)
		UI.text(self, c.position + Vector2(164, 80), w.get("when", ""), 15, UI.DIM, "text", 0, c.size.x - 230)
		hot(k, c, _open.bind(w))
		knob("x%d" % i, Vector2(c.end.x - 32, c.get_center().y), 18, "bin", _burn.bind(w), _doomed == w["folder"], "Press twice to destroy this world", UI.RED))
	button("back", Rect2(q.position.x, q.end.y - 52, 160, 52), "Back", func(): page = "", {"icon": "back", "tone": "metal", "size": 18})


var _doomed := ""


func _burn(w: Dictionary) -> void:
	if _doomed != w["folder"]:
		_doomed = w["folder"]
		return
	Worlds.remove(w["folder"])
	worlds = Worlds.all()


func _open(w: Dictionary) -> void:
	making = true
	told = []
	done = 0.0
	game.resume(w["folder"])
