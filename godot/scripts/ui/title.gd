extends Screen
## The front door: a ruin in flower, somebody waiting in it, and the way in.

const ABOUT := ["Green valleys, market crosses, long suppers.", "Stone, heraldry, debts of honour.", "Glass towers and corner cafes.", "Neon, noodles, and other people's data.", "Black spires, candles, and the long war.", "Snow, tea, and red gates.", "Halls under the mountain.", "Tar, rope and bad weather.", "Bone temples in the dry country."]
const PLACES := [["Village", "homestead"], ["Town", "town"], ["Capital", "crown"]]
const HINTS := ["The bell means the same thing everywhere.", "Rust on the outside. You do not want to know about the inside.", "Shopkeepers go home at night. So should you.", "Anyone can be talked to. Not everyone can be talked round.", "They count us. Nobody knows what they do with the number."]
const LEFT := 56.0  # where every window here begins
const TOP := 194.0

## What the peoples are called: the same names that everybody uses who lives there.
var _folk: Array = BloomWorld.map_realms().slice(0, 9).map(func(r): return String(r["name"]).substr(0, 1).to_upper() + String(r["name"]).substr(1))
var stage: Diorama
var page := ""  # "", make, new, load
var gen: GenesisPage  # what the world that is to be made will be like
var worlds := []
var o := {"name": "", "seed": 0, "lore": false, "mind": false}
var me := {"given": "", "family": "", "male": false, "culture": 0, "age": 24.0, "seed": 1, "place": "village"}
var making := false
var born := false  # is it for the person described here that a world is being made?
var told := []
var done := 0.0
var listening := false  # the world is waiting for a storyteller
var word := ""
var signal_ := ""  # what whoever would tell the lore says of itself
var asked := ""
var _real := false  # in which mode whoever stands there is drawn
var _was := "-"  # which page was open a moment ago, and how long this one has been
var _here := 0.0
var _doomed := ""  # the world whose bin was pressed once, and until when that counts
var _doomed_till := 0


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
	_real = Prefs.v["realism"]
	stage.setup(Prefs.v["favourite"])
	worlds = Worlds.all()
	if BlackBox.lost and word == "":
		word = "The last game ended in the middle of something. What it was doing is written down in %s. Press here to see where that is." % BlackBox.LOST.get_file()


func finish() -> void:
	if gen:
		gen.close()


func key(e: InputEventKey) -> bool:
	if e.is_action("menu") and making:
		_leave_off()
		return true
	if e.is_action("menu") and page != "":
		_back()
		return true
	return false


func _process(dt: float) -> void:
	super(dt)
	if _real != Prefs.v["realism"]:
		_real = Prefs.v["realism"]
		stage.redraw()
	stage.look_at_cursor(mouse / maxf(size.x, 1.0), dt)
	_here += dt
	if Time.get_ticks_msec() > _doomed_till:
		_doomed = ""
	if making and game.world:
		var p: Dictionary = game.world.progress()
		done = lerpf(done, p["done"], 1.0 - exp(-dt * 3.0))
		listening = p["listening"]
		if p["text"] != "" and (told.is_empty() or told[-1] != p["text"]):
			told.append(p["text"])
			if told.size() > 8:
				told.pop_front()
	elif page == "make":
		table().process(dt)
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
	_back()
	word = why


## The picture behind all this, for a window that hides the rest of it.
func still() -> Texture2D:
	return stage.view.get_texture()


func _back() -> void:
	if page == "new":
		page = "make"
		return
	page = ""
	stage.recast(Prefs.v["favourite"])


## The table it is made on. It is put up when somebody first wants it.
func table() -> GenesisPage:
	if gen == null:
		gen = GenesisPage.new(self, o)
	return gen


func paint() -> void:
	var now := "making" if making else page
	if now != _was:
		_was = now
		_here = 0.0
	var a := clampf(age / 0.8, 0.0, 1.0)
	var dark := Color(0.0, 0.03, 0.035, 0.86 * a)
	draw_polygon([Vector2.ZERO, Vector2(1000, 0), Vector2(760, size.y), Vector2(0, size.y)], [dark, Color(dark, 0), Color(dark, 0), dark])
	match now:
		"making": _making()
		"make":
			# (it takes the whole page, and the sign outside goes up)
			_make()
			return
		"new": _new()
		"load": _load()
		_: _front()
	_sign()
	# whoever is standing there, and what this is
	if now == "new" or making and born:
		var name := ("%s %s" % [me["given"], me["family"]]).strip_edges()
		_plate(name if name != "" else "Nobody yet", "%d, %s" % [int(me["age"]), _folk[me["culture"]]], "crest%d" % me["culture"])
	else:
		var fav: Dictionary = Prefs.v["favourite"]
		if fav.has("name"):
			_plate(fav["name"], fav.get("role", ""), "heart")
	var s := "For adults. Contains horror, violence and gore."
	var w := UI.width(s, 13) + 42.0
	var b := UI.snap(Rect2(size.x - w - 12.0, size.y - 34.0, w, 24.0))
	draw_rect(b, Color(0.0, 0.02, 0.02, 0.80 * a))
	draw_rect(Rect2(b.position, Vector2(3, b.size.y)), Color(UI.RED, a))
	UI.emblem(self, b.position + Vector2(18, 12), "bounty", 16.0, a)
	UI.text(self, b.position + Vector2(32, 16.8), s, 13, Color(UI.TEXT, a))


# ------------------------------------------------------------- the door itself

## The name of the place: iron, hung from the edge of the page, half of it in old letters and
## half in a tube of light that has seen better days.
func _sign() -> void:
	var t := 1.0 - pow(1.0 - clampf(age / 0.55, 0.0, 1.0), 3.0)
	var r := UI.snap(Rect2(LEFT - 16.0, -10.0 - (1.0 - t) * 200.0, 900.0, 182.0))
	UI.shadow(self, r, 26, 0.62)
	UI.plate(self, "lintel", r)
	UI.flare(self, Rect2(r.get_center().x - 150.0, r.end.y - 15.0, 300.0, 7.0), 0.90 + 0.10 * sin(age * 1.9))
	for x: float in [r.position.x + 26.0, r.end.x - 26.0]:
		# what holds it up there
		UI.plate(self, "cap", Rect2(x - 7.0, r.end.y - 21.0, 14.0, 13.0))
	var g := UI.snap(Rect2(r.position + Vector2(16, 24), Vector2(r.size.x - 32, 124)))
	UI.inset(self, g)
	UI.aura(self, g.grow_individual(-380, 6, 30, 0), Color(UI.GLOW, 0.16))
	UI.scan(self, g, 0.7)
	var px := 73
	var each := [UI.width("RUST", px, "head"), UI.width("&", 46, "head"), UI.width("BLOOM", px, "head")]
	var gap: float = (g.size.x - 44.0 - each[0] - each[1] - each[2]) * 0.5
	var p := Vector2(g.position.x + 22.0, g.position.y + 78.0)
	# iron: a dark edge below, a worn one above
	var f := UI.font("head")
	draw_string(f, p + Vector2(2.2, 3.0), "RUST", HORIZONTAL_ALIGNMENT_LEFT, -1, px, Color("3a1a0e"))
	draw_string(f, p + Vector2(-0.9, -1.1), "RUST", HORIZONTAL_ALIGNMENT_LEFT, -1, px, Color("eab08a"))
	draw_string(f, p, "RUST", HORIZONTAL_ALIGNMENT_LEFT, -1, px, Color("b0633f"))
	var x: float = p.x + each[0] + gap
	UI.lit(self, Vector2(x, p.y - 4.0), "&", 46, UI.SILVER, "head")
	x += each[1] + gap
	# light: one letter of it is not quite well
	for i in 5:
		var c := "BLOOM"[i]
		var at := Vector2(x + UI.width("BLOOM".left(i), px, "head"), p.y)
		var k := 1.0
		if i == 3:
			var u := fposmod(age, 9.0)
			k = 0.22 if u > 6.2 and u < 6.9 and fposmod(u * 13.0, 1.0) < 0.55 else (0.55 if u > 6.9 and u < 7.05 else 1.0)
		for q: Array in [[26, 0.05], [15, 0.07], [6, 0.12]]:
			draw_string_outline(f, at, c, HORIZONTAL_ALIGNMENT_LEFT, -1, px, q[0], Color(UI.GLOW, q[1] * k))
		draw_string(f, at, c, HORIZONTAL_ALIGNMENT_LEFT, -1, px, UI.GLOW.lerp(Color("c8fff0"), 0.25) if k == 1.0 else UI.GLOW.darkened(1.0 - k))
	# (it types itself, once the sign has come down)
	var s := "> everything here was planted"
	s = s.left(int(maxf(age - 0.5, 0.0) * 34.0))
	UI.text(self, g.position + Vector2(24, 109), s + ("_" if fmod(age, 1.0) < 0.5 else ""), 17, UI.CYAN, "mono")
	UI.text(self, g.end - Vector2(104, 15), "v%s" % ProjectSettings.get_setting("application/config/version", ""), 14, UI.DIM, "mono", 2)
	UI.vine(self, Vector2(r.end.x - 96.0, r.end.y - 6.0), 1.0, 1.55)
	UI.vine(self, Vector2(r.position.x + 60.0, r.end.y - 4.0), -1.0, 0.95, false)


## A plate at somebody's feet, with their name on it.
func _plate(name: String, about: String, sign_name: String) -> void:
	about = about.to_upper()
	name = UI.fit(name, 16, "label", 260.0)
	var aw := UI.width(about, 11, "label") + 14.0 if about != "" else 0.0
	var w := UI.width(name, 16, "label") + 43.0 + (aw + 9.0 if aw > 0.0 else 0.0)
	# (they stand as far to the right of the middle as the page is high)
	var b := UI.snap(Rect2(clampf(size.x * 0.5 + size.y * 0.40 - w * 0.5, 0.0, size.x - w - 12.0), size.y - 66.0, w, 28.0))
	UI.shadow(self, b, 10)
	Mini.bright(self, b)
	UI.icon(self, b.position + Vector2(18, 14), sign_name, 16.0, Color("06322a") if sign_name != "heart" else Color("a01c4c"))
	UI.text(self, b.position + Vector2(33, 19.6), name, 16, Color("06322a"), "label")
	if aw > 0.0:
		var q := Rect2(b.end.x - aw - 8.0, b.position.y + 6.5, aw, 15.0)
		draw_rect(q, Color("04261f"))
		UI.text(self, Vector2(q.get_center().x, q.end.y - 3.6), about, 11, UI.GLOW, "label", 1)


## A window of this page: it comes in from the left. Returns the glass. Without `back` there is
## nowhere to go back to.
func _window(wide: float, high: float, title: String, sign_name: String, back := true) -> Array[Rect2]:
	var t := 1.0 - pow(1.0 - clampf(_here / 0.28, 0.0, 1.0), 3.0)
	var r := UI.snap(Rect2(LEFT - (1.0 - t) * (wide + 90.0), TOP, wide, high))
	if not back:
		_wires(r)
	var q := pane("sheet", r, title, sign_name, _back if back else Callable(), "Back")
	return [q, r]


## As high as there is room for, and no higher than it needs to be.
func _room(most: float) -> float:
	return minf(size.y - TOP - 20.0, most)


## Roots, or wires: they come out of the dark and go into the window.
func _wires(r: Rect2) -> void:
	var a := clampf(age / 0.8, 0.0, 1.0)
	var low := size.y
	var y := r.end.y - 10.0
	var x := r.position.x
	# where from and which way, where to and from which way, how thick, and of what
	var set := [
		[Vector2(-30, 60), Vector2(160, 20), Vector2(x + 40, r.position.y + 150), Vector2(-160, -40), 24.0, Color("12463a")],
		[Vector2(-30, r.end.y + 60), Vector2(110, -60), Vector2(x + 40, r.end.y - 130), Vector2(-150, 30), 15.0, Color("2b3a40")],
		[Vector2(-30, low - 120), Vector2(230, -10), Vector2(x + 96, y), Vector2(20, 170), 20.0, Color("0f5a46")],
		[Vector2(-30, low - 30), Vector2(360, 20), Vector2(x + 250, y), Vector2(30, 250), 28.0, Color("2a2f34")],
		[Vector2(110, low + 30), Vector2(40, -170), Vector2(x + 178, y), Vector2(0, 110), 11.0, Color("1d8a4a")],
		[Vector2(430, low + 30), Vector2(-80, -170), Vector2(x + 400, y), Vector2(-30, 160), 17.0, Color("184f42")],
		[Vector2(720, low + 30), Vector2(-30, -190), Vector2(x + 510, y), Vector2(110, 120), 9.0, Color("3a3f45")],
	]
	for i in set.size():
		var s: Array = set[i]
		var j := Vector2(sin(age * 0.31 + i * 1.7) * 7.0, cos(age * 0.23 + i * 2.3) * 5.0)
		UI.cable(self, UI.curve(s[0], s[1] + j, s[2], s[3] - j), s[4], Color(s[5], a))
		if s[2].y == y:
			# the sleeve it goes into
			var w: float = s[4]
			UI.plate(self, "slab", Rect2(s[2].x - w * 0.5 - 7.0, r.end.y - 4.0, w + 14.0, 17.0), 0.0, Color(1, 1, 1, a))


func _front() -> void:
	var first := worlds.is_empty()
	# what it says, its picture, what stands behind it, what it does
	var v := []
	if not first:
		v.append(["New world", "spring", o["name"], _begin_new])
	v.append(["Saved worlds", "atlas", "none yet" if first else str(worlds.size()), func(): page = "load"])
	v.append(["Settings", "cog", "adjust", func(): game.open("settings")])
	v.append(["Quit", "leave", "sleep", func(): game.leave()])
	const CARD := 152.0
	const STEP := 56.0
	var got := _window(640.0, 24.0 + CARD + 10.0 + v.size() * STEP + 18.0, "Main menu", "spring", false)
	var q := got[0]
	var c := Rect2(q.position, Vector2(q.size.x, CARD))
	if first:
		_card_of(c, null, o["name"] if o["name"] != "" else BloomArt.word(o["seed"]), "Nobody has set foot in it yet.", "Six centuries, made while you wait.", "New world", _begin_new, "spring")
	else:
		var w: Dictionary = worlds[0]
		_card_of(c, w.get("pic"), w["name"], w.get("who", ""), w.get("when", ""), "Continue", _open.bind(w), "")
	for i in v.size():
		var k := "f%d" % (i + 1)
		var b := UI.snap(Rect2(q.position.x, c.end.y + 10.0 + i * STEP, q.size.x, STEP - 6.0))
		var on := warm(k)
		var dim_: bool = first and i == 0
		draw_rect(b, (Color("002e24") if not dim_ else Color("001711")).lerp(Color("005c46") if not dim_ else Color("00281f"), on))
		if on > 0.0:
			draw_rect(Rect2(b.position, Vector2(3, b.size.y)), Color(UI.GLOW, on))
		var s := Rect2(b.position + Vector2(6, 5), Vector2(40, 40))
		draw_rect(s, UI.BLACK)
		UI.frame(self, s, Color("0a4a3a"), 1.0)
		UI.emblem(self, s.get_center(), v[i][1], 28.0, 0.5 if dim_ else 1.0)
		UI.lit(self, Vector2(b.position.x + 60, b.get_center().y + 7.0), v[i][0], 19, (Color("2fe0ae") if not dim_ else Color("4b8674")).lerp(Color("d6fff2"), on), "label")
		var m := b.get_center()
		UI.text(self, Vector2(b.end.x - 32, m.y + 5.5), v[i][2], 15, UI.DIM.lerp(UI.TEXT, on), "label", 2, 250)
		draw_polyline([Vector2(b.end.x - 20, m.y - 6), Vector2(b.end.x - 14, m.y), Vector2(b.end.x - 20, m.y + 6)], UI.DIM.lerp(UI.GLOW, on), 2.0, true)
		hot(k, b, v[i][3])
	if word != "":
		_trouble(Rect2(got[1].position.x, got[1].end.y + 24.0, got[1].size.x, 0.0))


## What went wrong the last time, under the window.
func _trouble(r: Rect2) -> void:
	var v := UI.flow(word, 15, r.size.x - 70.0)
	var n := mini(v.size(), 4)
	r.size.y = 22.0 + n * 21.0
	UI.plate(self, "card_amber", r)
	UI.emblem(self, r.position + Vector2(26, 21), "warn", 23.0)
	for i in n:
		UI.text(self, r.position + Vector2(50, 26 + i * 21), v[i] + ("..." if i == n - 1 and v.size() > n else ""), 15, Color("ffe2b0"))
	if BlackBox.lost and word.contains(BlackBox.LOST.get_file()):
		hot("lost", r, func(): BlackBox.show(); word = "")


## The largest thing on the first page: the world one was in last and how it looked when one left
## it, or the one that is waiting to be made.
func _card_of(r: Rect2, pic: Texture2D, name: String, who: String, when: String, label: String, fn: Callable, emblem: String) -> void:
	hot("f0", r, fn)
	UI.plate(self, "card_hot" if warm("f0") > 0.4 else "card", r)
	var f := UI.snap(Rect2(r.position + Vector2(9, 9), Vector2(238, r.size.y - 18)))
	_view(f, pic, emblem)
	var x := f.end.x + 16.0
	var wide := r.end.x - x - 14.0
	UI.lit(self, Vector2(x, r.position.y + 35), name, 23, UI.GLOW, "label", 0, wide)
	UI.text(self, Vector2(x, r.position.y + 58), who, 15, Color("b4ffe8"), "text", 0, wide)
	UI.text(self, Vector2(x, r.position.y + 78), when, 14, Color("5fb89e"), "text", 0, wide)
	var o_ := {"tone": "amber", "size": 18}
	if emblem != "":
		o_["emblem"] = emblem
	else:
		o_["icon"] = "play"
	button("go", Rect2(x, r.end.y - 53, wide + 5.0, 44), label, fn, o_)


## A picture taken in some world, as a screen shows it.
func _view(f: Rect2, pic: Texture2D, emblem := "") -> void:
	draw_rect(f.grow(1.5), Color("000806"))
	if pic:
		# (as much of it as fills the frame)
		var s := pic.get_size()
		var k := maxf(f.size.x / s.x, f.size.y / s.y)
		var part := f.size / k
		draw_texture_rect_region(pic, f, Rect2((s - part) * 0.5, part), Color(0.90, 1.0, 0.97))
		UI.scan(self, f, 0.55)
	else:
		UI.ramp(self, f, Color("3f719c"), Color("234766"))
		var y := f.position.y + 1.0
		while y < f.end.y:
			UI.hair(self, Rect2(f.position.x, y, f.size.x, 1.0), Color(0.0, 0.05, 0.12, 0.17))
			y += 3.0
		if emblem != "":
			UI.aura(self, Rect2(f.get_center() - Vector2(70, 70), Vector2(140, 140)), Color(UI.ROSE, 0.35))
			UI.emblem(self, f.get_center() + Vector2(0, sin(age * 1.3) * 2.0), emblem, 76.0)
		else:
			UI.icon(self, f.get_center() - Vector2(0, 7), "globe", minf(f.size.y * 0.42, 40.0), Color("9fc4e4"))
			UI.text(self, Vector2(f.get_center().x, f.end.y - 10), "no picture", 12, Color("9fc4e4"), "label", 1)
	UI.frame(self, f, Color(0.02, 0.07, 0.10, 0.9), 1.0)


# ------------------------------------------------------------- beginning

func _begin_new() -> void:
	page = "make"


## Everything that can be settled about a world before there is one.
func _make() -> void:
	dim(0.5)
	var t := 1.0 - pow(1.0 - clampf(_here / 0.24, 0.0, 1.0), 3.0)
	var r := UI.snap(Rect2(28.0 - (1.0 - t) * 140.0, 18.0, size.x - 56.0, size.y - 36.0))
	var q := pane("sheet", r, "New world", "spring", _back, "Back")
	table().paint(q, _back, func(): page = "new"; _sketch())


func _sketch() -> void:
	stage.recast({"look": BloomWorld.sketch(me)})


## A piece of metal with its name in it, and black glass let into that. Returns the glass.
func _panel(r: Rect2, s: String) -> Rect2:
	var g := UI.panel(self, r, s)
	draw_rect(g, UI.BLACK)
	return g


## A line that is a switch from one end to the other: what it is, and what it does.
func _switch(b: Rect2, k: String, name: String, about: String) -> void:
	b = UI.snap(b)
	draw_rect(b, Color("002e24"))
	toggle(k, b.grow_individual(-10, 0, -6, 0), "", o[k], func(v): o[k] = v)
	var m := b.get_center().y
	UI.text(self, Vector2(b.position.x + 72, m - 3), name, 15, UI.GLOW if warm(k) > 0.4 else Color("2fe0ae"), "label", 0, b.size.x - 80)
	UI.text(self, Vector2(b.position.x + 72, m + 14), about, 13, Color("5fa892"), "text", 0, b.size.x - 80)


func _new() -> void:
	var got := _window(800.0, _room(688.0), "New world", "spring")
	var q := got[0]
	var wide := q.size.x
	# the world
	# (and a line more for whoever is to tell it)
	var more := 32.0 if o["lore"] or o["mind"] else 0.0
	var g := _panel(Rect2(q.position, Vector2(wide, 142 + more)), "The world")
	var x := g.position.x + 12.0
	var y := g.position.y + 10.0
	UI.emblem(self, Vector2(x + 18, y + 18), "atlas", 32.0)
	UI.lit(self, Vector2(x + 44, y + 17), o["name"] if String(o["name"]).strip_edges() != "" else BloomArt.word(o["seed"]), 19, UI.GLOW, "label", 0, g.size.x - 200)
	UI.text(self, Vector2(x + 44, y + 36), table().text() + " Seed %d." % int(o["seed"]), 14, Color("8fcdb8"), "text", 0, g.size.x - 200)
	button("dice", Rect2(g.end.x - 142, y, 130, 36), "Change it", func(): page = "make", {"tone": "metal", "icon": "gear", "size": 15, "tip": "Back to the table it is made on"})
	var half := (g.size.x - 6.0) * 0.5
	_switch(Rect2(g.position.x + 2, g.end.y - 52 - more, half, 50), "lore", "Language model writes the lore", "Books and names, on top of the reckoning")
	_switch(Rect2(g.position.x + 4 + half, g.end.y - 52 - more, half, 50), "mind", "Ask it before things are decided", "Councils, companies, grudges and names")
	if more > 0.0:
		var ok := signal_.ends_with("listening.")
		UI.icon(self, Vector2(x + 8, g.end.y - 16), "signal", 16, UI.GLOW if ok else UI.AMBER)
		UI.text(self, Vector2(x + 24, g.end.y - 11), "%s: %s" % [Prefs.v["llm_url"], signal_ if signal_ != "" else "..."], 14, UI.TEXT if ok else UI.AMBER, "text", 0, g.size.x - 170)
		button("wire", Rect2(g.end.x - 122, g.end.y - 30, 118, 27), "Change", func(): asked = ""; game.open("settings", {"tab": 5}), {"icon": "gear", "size": 13, "tone": "metal"})
	# and whoever walks into it
	g = _panel(Rect2(q.position.x, q.position.y + 150 + more, wide, q.size.y - 150 - 64 - more), "You")
	y = g.position.y + 12.0
	field("given", Rect2(x, y, 214, 36), me["given"], func(t): me["given"] = t, "Given name")
	field("family", Rect2(x + 222, y, 214, 36), me["family"], func(t): me["family"] = t, "Family name")
	for i in 2:
		button("sex%d" % i, Rect2(g.end.x - 12 - 226 + i * 116, y, 110, 36), ["Woman", "Man"][i], func(): me["male"] = i == 1; _sketch(), {"on": me["male"] == (i == 1), "icon": "person", "size": 15})
	y += 47.0
	UI.text(self, Vector2(x, y + 24), "Age", 15, UI.TEXT, "label")
	slider("age", Rect2(x + 52, y + 2, 300, 32), me["age"], 18.0, 75.0, _age, "%d" % int(me["age"]), 1.0)
	button("face", Rect2(g.end.x - 238, y, 226, 36), "Another face", func(): me["seed"] = randi() % 1000000; _sketch(), {"tone": "metal", "icon": "swap", "size": 15})
	y += 50.0
	y += UI.heading(self, Vector2(x, y), "Of the people of", g.size.x - 24, UI.DIM)
	var cw := (g.size.x - 24.0 - 12.0) / 3.0
	var ask: int = me["culture"]
	for i in _folk.size():
		var k := "c%d" % i
		if over == k:
			ask = i
		button(k, Rect2(x + (i % 3) * (cw + 6), y + (i / 3) * 45, cw, 40), _folk[i], func(): me["culture"] = i; _sketch(), {"on": me["culture"] == i, "icon": "crest%d" % i, "left": true, "size": 16})
	y += 137.0
	var b := UI.snap(Rect2(x, y, g.size.x - 24, 28))
	draw_rect(b, Color("00231b"))
	UI.icon(self, b.position + Vector2(16, 14), "crest%d" % ask, 18.0, UI.GLOW)
	UI.text(self, b.position + Vector2(33, 19), ABOUT[ask], 14, Color("8fcdb8"), "text", 0, b.size.x - 40)
	y += 28.0
	# (what is left of it, shared out)
	y += maxf((g.end.y - y - 38.0) * 0.5, 6.0)
	UI.text(self, Vector2(x, y + 25), "Waking in a", 15, UI.TEXT, "label")
	cw = (g.size.x - 24.0 - 112.0 - 12.0) / 3.0
	for i in 3:
		var place: String = PLACES[i][0].to_lower()
		button("p%d" % i, Rect2(x + 112 + i * (cw + 6.0), y, cw, 38), PLACES[i][0], func(): me["place"] = place, {"on": me["place"] == place, "emblem": PLACES[i][1], "size": 15})
	button("back", Rect2(q.position.x, q.end.y - 54, 170, 54), "The world", _back, {"icon": "back", "tone": "metal", "size": 18})
	button("go", Rect2(q.end.x - 290, q.end.y - 54, 290, 54), "Begin", _begin, {"emblem": "spring", "size": 23, "tone": "amber"})


func _age(v: float) -> void:
	var was := int(me["age"] / 6.0)
	me["age"] = v
	if int(v / 6.0) != was:
		_sketch()


func _begin() -> void:
	if String(o["name"]).strip_edges() == "":
		o["name"] = BloomArt.word(o["seed"])
	making = true
	born = true
	told = []
	done = 0.0
	var w := {"seed": int(o["seed"]), "name": Worlds.free_name(o["name"])}
	var made := table().told()
	if not made.is_empty():
		w["genesis"] = made
	if o["lore"]:
		w["lore"] = 1
	if o["mind"] != bool(Prefs.v["llm_all"]):
		Prefs.put("llm_all", o["mind"])
	game.start(w, me.duplicate())


## What the machine says while a world is made, or remembered.
func _making() -> void:
	var sign_name := "spring" if born else "atlas"
	var got := _window(900.0, 356.0, "Genesis" if born else "Return", sign_name, false)
	var q := got[0]
	var c := Rect2(q.position, Vector2(196, q.size.y - 46))
	UI.plate(self, "card", c)
	UI.emblem(self, Vector2(c.get_center().x, c.position.y + 66), sign_name, 78.0 + 3.0 * sin(age * 2.0))
	UI.lit(self, Vector2(c.get_center().x + 4, c.position.y + 172), "%d%%" % int(done * 100.0), 38, UI.GLOW, "head", 1)
	UI.bar(self, Rect2(c.position.x + 14, c.position.y + 192, c.size.x - 28, 16), done, "green")
	UI.text(self, Vector2(c.get_center().x, c.end.y - 22), "of a world" if born else "remembered", 15, Color("7fc9b2"), "label", 1)
	var g := UI.snap(Rect2(c.end.x + 10, q.position.y, q.end.x - c.end.x - 10, c.size.y))
	UI.inset(self, g)
	UI.scan(self, g, 0.6)
	UI.text(self, g.position + Vector2(16, 28), ">GENESIS" if born else ">RETURN", 19, UI.CYAN, "mono")
	for i in told.size():
		var last := i == told.size() - 1
		var a := 1.0 - (told.size() - 1 - i) * 0.09
		var at := g.position + Vector2(16, 58 + i * 25)
		if last:
			UI.text(self, at, ">", 17, UI.CYAN, "mono")
		UI.text(self, at + Vector2(18, 0), String(told[i]) + ("_" if last and fmod(age, 0.6) < 0.3 else ""), 17, Color(UI.CYAN if last else UI.WIRE, a), "mono", 0, g.size.x - 50)
	var b := UI.snap(Rect2(q.position.x, q.end.y - 36, q.size.x, 36))
	draw_rect(b, Color("00231b"))
	UI.emblem(self, b.position + Vector2(20, 18), "bulb", 19.0)
	# (nobody has to sit it out)
	button("leave", Rect2(b.end.x - 126, b.position.y + 2, 124, 32), "Leave off", _leave_off, {"icon": "back", "tone": "metal", "size": 15, "tip": "Back to the menu. Nothing has been made yet." if born else "Back to the saved worlds"})
	var room := b.size.x - 178.0
	if listening:
		button("hush", Rect2(b.end.x - 372, b.position.y + 2, 240, 32), "Go on without the model", func(): game.world.hush(), {"icon": "chip", "tone": "amber", "size": 15, "tip": "What it has told by now is kept. The world tells the rest itself."})
		room -= 246.0
	UI.text(self, b.position + Vector2(38, 23.5), HINTS[int(age / 7.0) % HINTS.size()], 16, Color("a4ecd4"), "text", 0, room)


## Think better of it.
func _leave_off() -> void:
	game.abandon()
	making = false
	listening = false
	told = []
	page = "new" if born else "load"
	if born:
		_sketch()


# ------------------------------------------------------------- going back

func _load() -> void:
	const HIGH := 96.0
	var got := _window(860.0, _room(minf(45.0 + maxf(worlds.size(), 3.0) * HIGH + 62.0, 690.0)), "Saved worlds", "atlas")
	var q := got[0]
	var z := Rect2(q.position, q.size - Vector2(0, 62))
	# (no strip left over under the last of them)
	var high := z.size.y / maxf(floorf(z.size.y / HIGH + 0.01), 1.0) - 0.01
	if worlds.is_empty():
		nothing(z, "globe", "No worlds yet. Make one, and it waits for you here.")
	else:
		rows("w", z, worlds.size(), high, _world_row, false)
		if worlds.size() * high > z.size.y:
			pager("w", got[1], 5)
	button("back", Rect2(q.position.x, q.end.y - 54, 170, 54), "Back", _back, {"icon": "back", "tone": "metal", "size": 18})
	if worlds.is_empty():
		button("make", Rect2(q.end.x - 290, q.end.y - 54, 290, 54), "New world", _begin_new, {"emblem": "spring", "size": 19, "tone": "amber"})
	else:
		UI.text(self, Vector2(q.end.x - 2, q.end.y - 20), "one world" if worlds.size() == 1 else "%d worlds" % worlds.size(), 14, UI.DIM, "label", 2)


func _world_row(i: int, b: Rect2) -> void:
	var w: Dictionary = worlds[i]
	var k := "w%d" % i
	var c := UI.snap(b.grow_individual(0, 0, 0, -8))
	var doomed: bool = _doomed == w["folder"]
	UI.plate(self, "card_red" if doomed else ("card_hot" if warm(k) > 0.4 else "card"), c)
	var f := UI.snap(Rect2(c.position + Vector2(8, 8), Vector2((c.size.y - 16.0) * 16.0 / 9.0, c.size.y - 16.0)))
	_view(f, w.get("pic"))
	var x := f.end.x + 16.0
	var wide := c.end.x - 66.0 - x
	var name := UI.fit(w["name"], 21, "label", wide - (62.0 if i == 0 else 0.0))
	UI.lit(self, Vector2(x, c.position.y + 29), name, 21, UI.GLOW if not doomed else Color("ffb0bc"), "label")
	if i == 0 and not doomed:
		var t := UI.snap(Rect2(x + UI.width(name, 21, "label") + 14.0, c.position.y + 14, 46, 17))
		Mini.bright(self, t)
		UI.text(self, Vector2(t.get_center().x, t.end.y - 4.6), "LAST", 11, Color("06322a"), "label", 1)
	UI.text(self, Vector2(x, c.position.y + 51), w.get("who", ""), 15, Color("b4ffe8") if not doomed else Color("ffd0d8"), "text", 0, wide)
	if doomed:
		UI.text(self, Vector2(x, c.position.y + 73), "Press the bin again, and this world is gone for good.", 15, Color("ffc88a"), "bold", 0, wide)
	else:
		var when: String = w.get("when", "")
		UI.emblem(self, Vector2(x + 7, c.position.y + 68), "hourglass", 14.0)
		UI.text(self, Vector2(x + 20, c.position.y + 73), when, 14, Color("5fb89e"), "text", 0, wide * 0.62)
		if w.get("people", 0) > 0:
			var at := x + 20.0 + minf(UI.width(when, 14), wide * 0.62) + 22.0
			UI.emblem(self, Vector2(at + 7, c.position.y + 68), "company", 14.0)
			UI.text(self, Vector2(at + 20, c.position.y + 73), "%d people" % int(w["people"]), 14, Color("5fb89e"), "text", 0, c.end.x - 66.0 - at - 20.0)
	hot(k, c, _open.bind(w))
	var e := Rect2(c.end.x - 52, c.get_center().y - 20, 40, 40)
	UI.pane_key(self, e, "bin", 1 if warm("x%d" % i) > 0.4 else 0)
	if doomed:
		UI.frame(self, e, UI.RED, 2.0)
	hot("x%d" % i, e, _burn.bind(w), "" if doomed else "Destroy this world")


func _burn(w: Dictionary) -> void:
	if _doomed != w["folder"]:
		_doomed = w["folder"]
		_doomed_till = Time.get_ticks_msec() + 5000
		return
	_doomed = ""
	Worlds.remove(w["folder"])
	worlds = Worlds.all()


func _open(w: Dictionary) -> void:
	making = true
	born = false
	told = []
	done = 0.0
	game.resume(w["folder"])
