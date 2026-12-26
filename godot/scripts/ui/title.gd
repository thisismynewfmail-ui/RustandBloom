extends Screen
## The front door: a ruin in flower, somebody waiting in it, and the way in.

const FOLK := ["Hearthland", "The Crown", "Metro", "Kurogane", "Grauwald", "Yukihana", "The Deepworks", "Saltmarch", "Ossuun"]
const ABOUT := ["Green valleys, market crosses, long suppers.", "Stone, heraldry, debts of honour.", "Glass towers and corner cafes.", "Neon, noodles, and other people's data.", "Concrete, sirens, and the long war.", "Snow, tea, and red gates.", "Halls under the mountain.", "Tar, rope and bad weather.", "Bone temples in the dry country."]
const PLACES := ["Village", "Town", "Capital"]
const HINTS := ["The bell means the same thing everywhere.", "Rust on the outside. You do not want to know about the inside.", "Shopkeepers go home at night. So should you.", "Anyone can be talked to. Not everyone can be talked round.", "They count us. Nobody knows what they do with the number."]

var stage: Diorama
var page := ""  # "", new, load
var worlds := []
var o := {"name": "", "seed": 0, "lore": false, "mind": false}
var me := {"given": "", "family": "", "male": false, "culture": 0, "age": 24.0, "seed": 1, "place": "village"}
var making := false
var told := []
var done := 0.0
var word := ""


func begin(_o: Dictionary) -> void:
	randomize()
	o["seed"] = randi() % 1000000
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
	if e.is_action("menu") and page != "" and not making:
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
		if told.is_empty() or told[-1] != p["text"]:
			told.append(p["text"])
			if told.size() > 9:
				told.pop_front()


func failed(why: String) -> void:
	making = false
	page = ""
	word = why


func paint() -> void:
	var a := clampf(age / 0.8, 0.0, 1.0)
	var dark := Color(0.04, 0.02, 0.06, 0.55 * a)
	draw_polygon([Vector2.ZERO, Vector2(760, 0), Vector2(620, size.y), Vector2(0, size.y)], [dark, Color(dark, 0), Color(dark, 0), dark])
	# the name, half in iron and half in flower
	var p := Vector2(64, 150)
	UI.text(self, p + Vector2(4, 6), "Rust", 116, Color(0, 0, 0, 0.5 * a), "title")
	UI.text(self, p, "Rust", 116, Color(UI.RUST.lightened(0.18), a), "title")
	var w := UI.font("title").get_string_size("Rust", HORIZONTAL_ALIGNMENT_LEFT, -1, 116).x
	UI.text(self, p + Vector2(w + 22, 0), "&", 74, Color(UI.PAPER, a), "title")
	UI.text(self, p + Vector2(w + 84, 0), "Bloom", 116, Color(UI.BLOOM, a), "title")
	UI.sprig(self, p + Vector2(w + 300, -86), 1.0, 1.7)
	UI.sprig(self, p + Vector2(40, 22), -1.0, 1.0)
	UI.text(self, p + Vector2(6, 36), "everything here was planted", 19, Color(UI.PALE, a), "light")
	if making:
		_making()
		return
	match page:
		"new": _new()
		"load": _load()
		_: _front()
	UI.text(self, Vector2(size.x - 20, size.y - 16), "For adults. Contains horror, violence and gore.", 14, Color(UI.PALE, 0.7), "text", 2)


func _front() -> void:
	var v := []
	if worlds.size() > 0:
		v.append(["Continue", "play", func(): _open(worlds[0])])
	v.append(["New world", "grow", func(): page = "new"; _sketch()])
	if worlds.size() > 0:
		v.append(["Saved worlds", "book", func(): page = "load"])
	v.append(["Settings", "gear", func(): game.open("settings")])
	v.append(["Quit", "door", func(): game.leave()])
	for i in v.size():
		var t := clampf((age - 0.25 - i * 0.06) / 0.3, 0.0, 1.0)
		button("f%d" % i, Rect2(64 - (1.0 - t) * 60.0, 250 + i * 72, 330, 56), v[i][0], v[i][2], {"icon": v[i][1], "size": 25})
	if worlds.size() > 0:
		UI.text(self, Vector2(410, 285), "%s, %s" % [worlds[0]["name"], worlds[0].get("when", "")], 15, UI.PALE)
	if word != "":
		para(Vector2(64, size.y - 120), word, 640, 16, UI.SUN)
	var fav: Dictionary = Prefs.v["favourite"]
	if fav.has("name"):
		UI.text(self, Vector2(size.x - 260, size.y - 52), "%s, %s" % [fav["name"], fav.get("role", "")], 22, UI.PAPER, "title", 1)


# ------------------------------------------------------------- beginning

func _sketch() -> void:
	stage.recast({"look": BloomWorld.sketch(me)})


func _new() -> void:
	var r := Rect2(56, 212, 700, size.y - 246)
	UI.panel(self, r, 20, UI.ENAMEL.darkened(0.08))
	hot("sheet", r, Callable())
	var x := r.position.x + 26
	var y := r.position.y + 22
	UI.text(self, Vector2(x, y + 14), "The world", 21, UI.SUN, "round")
	y += 26
	UI.text(self, Vector2(x, y + 24), "Name", 16, UI.PALE, "bold")
	field("name", Rect2(x + 74, y, 250, 34), o["name"], func(t): o["name"] = t)
	UI.text(self, Vector2(x + 344, y + 24), "Seed", 16, UI.PALE, "bold")
	field("seed", Rect2(x + 396, y, 160, 34), str(o["seed"]), func(t): o["seed"] = int(t) if String(t).is_valid_int() else String(t).hash())
	knob("dice", Vector2(x + 588, y + 17), 17, "swap", func(): o["seed"] = randi() % 1000000; o["name"] = BloomArt.word(o["seed"]), false, "Another world")
	y += 44
	toggle("lore", Rect2(x, y, 310, 30), "Language model writes the lore", o["lore"], func(v): o["lore"] = v, "Histories, books and names are told by the model in Settings, on top of the world's own reckoning")
	toggle("mind", Rect2(x + 330, y, 310, 30), "True LLM Mode", o["mind"], func(v): o["mind"] = v, "The model is everyone's mind. Slow, and strange.")
	y += 46
	draw_line(Vector2(x, y - 6), Vector2(r.end.x - 26, y - 6), Color(UI.INK, 0.4), 2.0)
	UI.text(self, Vector2(x, y + 20), "You", 21, UI.SUN, "round")
	y += 32
	field("given", Rect2(x, y, 210, 34), me["given"], func(t): me["given"] = t, "Given name")
	field("family", Rect2(x + 222, y, 210, 34), me["family"], func(t): me["family"] = t, "Family name")
	button("sex", Rect2(x + 446, y, 100, 34), "Man" if me["male"] else "Woman", func(): me["male"] = not me["male"]; _sketch())
	knob("face", Vector2(x + 588, y + 17), 17, "swap", func(): me["seed"] = randi() % 1000000; _sketch(), false, "Another face")
	y += 48
	UI.text(self, Vector2(x, y + 22), "Age", 16, UI.PALE, "bold")
	slider("age", Rect2(x + 54, y, 360, 30), me["age"], 18.0, 75.0, _age, "%d" % int(me["age"]), 1.0)
	y += 42
	UI.text(self, Vector2(x, y + 16), "Of the people of", 16, UI.PALE, "bold")
	y += 24
	for i in FOLK.size():
		button("c%d" % i, Rect2(x + (i % 3) * 216, y + (i / 3) * 42, 206, 35), FOLK[i], func(): me["culture"] = i; _sketch(), {"on": me["culture"] == i, "tip": ABOUT[i]})
	y += 134
	UI.text(self, Vector2(x, y + 24), "Waking in a", 16, UI.PALE, "bold")
	for i in 3:
		button("p%d" % i, Rect2(x + 110 + i * 130, y, 120, 35), PLACES[i], func(): me["place"] = PLACES[i].to_lower(), {"on": me["place"] == PLACES[i].to_lower()})
	button("go", Rect2(r.end.x - 226, r.end.y - 66, 200, 50), "Begin", _begin, {"icon": "grow", "size": 24, "tone": UI.RUST})
	button("back", Rect2(x, r.end.y - 66, 140, 50), "Back", func(): page = ""; stage.recast(Prefs.v["favourite"]), {"icon": "door"})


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
	if o["mind"]:
		Prefs.put("llm_all", true)
	game.start(w, me.duplicate())


func _making() -> void:
	var r := Rect2(56, size.y - 330, minf(size.x - 112, 900), 280)
	UI.panel(self, r, 20, UI.NIGHT)
	for i in told.size():
		var a := 1.0 - (told.size() - 1 - i) * 0.12
		UI.text(self, r.position + Vector2(26, 40 + i * 23), told[i], 16, Color(UI.PAPER if i == told.size() - 1 else UI.PALE, a), "text", 0, r.size.x - 50)
	UI.tube(self, Rect2(r.position.x + 24, r.end.y - 38, r.size.x - 48, 20), done, UI.BLOOM.lerp(UI.RUST, 0.3))
	UI.text(self, Vector2(r.position.x + 26, r.position.y - 14), HINTS[int(age / 7.0) % HINTS.size()], 17, UI.PALE, "light")


# ------------------------------------------------------------- going back

func _load() -> void:
	var r := Rect2(56, 212, 760, size.y - 246)
	UI.panel(self, r, 20, UI.ENAMEL.darkened(0.08))
	hot("sheet", r, Callable())
	rows("w", Rect2(r.position + Vector2(20, 18), r.size - Vector2(40, 96)), worlds.size(), 100.0, func(i: int, b: Rect2):
		var w: Dictionary = worlds[i]
		var k := "w%d" % i
		draw_style_box(UI.box(UI.DEEP.lerp(UI.ENAMEL, snappedf(warm(k), 0.25)), UI.INK, 2, 12), b.grow_individual(0, 0, -6, -8))
		var t: Texture2D = w.get("pic")
		if t:
			draw_texture_rect(t, Rect2(b.position + Vector2(8, 8), Vector2(134, 76)), false)
		UI.text(self, b.position + Vector2(158, 34), w["name"], 28, UI.PAPER, "title")
		UI.text(self, b.position + Vector2(158, 56), w.get("who", ""), 15, UI.PALE)
		UI.text(self, b.position + Vector2(158, 76), w.get("when", ""), 14, UI.PALE)
		hot(k, b, _open.bind(w))
		knob("x%d" % i, Vector2(b.end.x - 34, b.position.y + 46), 15, "bin", _burn.bind(w), false, "Press twice to destroy this world", UI.RUST))
	button("back", Rect2(r.position.x + 24, r.end.y - 66, 140, 50), "Back", func(): page = "", {"icon": "door"})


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
