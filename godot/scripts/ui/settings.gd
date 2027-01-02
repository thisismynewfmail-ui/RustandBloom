extends Screen
## Everything that can be made otherwise.

const TABS := [["Play", "palm"], ["Picture", "focus"], ["Sound", "alarm"], ["World", "fair"], ["Keys", "sort"], ["Language model", "talk"]]
## Which command begins a new part of the page of keys, and what that part is called.
const PARTS := {"forward": "On foot", "use": "In the hand", "bag": "Windows", "vitals": "On the page", "bell": "On wheels, and in the saddle", "inspect": "Beyond the ordinary", "menu": "Everything stands still", "slot1": "The belt"}
const ROW := 51.0  # how high a line of a page is

## What each of them is.
const FINERY := [
	"The same light and the same colours, with rough edges. For machines without a graphics card worth the name.",
	"Lamps have halos, clouds lie in two decks, rain splashes and stands in puddles.",
	"And edges are smooth, and light plays on the bottom of the water. A middling card is glad to do it.",
	"And shadows are soft, edges as fine as they come, and water mirrors what stands beside it. Asks for a good card.",
]

var tab := 0
var waiting := []  # command, which
var server := {}
var said := ""
var asking := false


func begin(o: Dictionary) -> void:
	tab = int(o.get("tab", 0))
	stops = true


func _put(k: String, v: Variant) -> void:
	Prefs.put(k, v)


func key(e: InputEventKey) -> bool:
	if waiting.is_empty():
		return false
	if e.keycode == KEY_DELETE or e.keycode == KEY_BACKSPACE:
		Prefs.bind(waiting[0], waiting[1], "")
	elif e.keycode != KEY_ESCAPE or waiting[0] == "menu":
		Prefs.bind(waiting[0], waiting[1], Prefs.name_of(e))
	waiting = []
	return true


func _gui_input(e: InputEvent) -> void:
	if not waiting.is_empty() and e is InputEventMouseButton and e.pressed:
		if e.button_index not in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
			Prefs.bind(waiting[0], waiting[1], Prefs.name_of(e))
		waiting = []
		accept_event()
		return
	super(e)


func paint() -> void:
	# opened at the front door, there is no world to see behind it, but there is the picture there
	for s: Screen in game.under:
		if s.has_method("still"):
			draw_texture_rect(s.still(), Rect2(Vector2.ZERO, size), false)
	dim(0.55)
	var r := middle(1190, 624)
	var q := sheet(r, "Settings", "cog")
	r.position = q.position - Vector2(23, 24)
	for i in TABS.size():
		button("t%d" % i, Rect2(q.position.x, q.position.y + i * 60, 214, 52), TABS[i][0], func(): tab = i; waiting = [], {"emblem": TABS[i][1], "on": i == tab, "left": true, "size": 16})
	UI.emblem(self, Vector2(q.position.x + 12, q.end.y - 12), "tick", 15.0, 0.8)
	UI.text(self, Vector2(q.position.x + 27, q.end.y - 7), "Kept as soon as it is changed.", 13, UI.DIM)
	var z := Rect2(q.position + Vector2(226, 0), Vector2(r.size.x - 92 - 226, q.size.y))
	match tab:
		0: _play(z)
		1: _picture(z)
		2: _sound(z)
		3: _world_tab(z)
		4: _keys(z, r)
		5: _model(z)


# ------------------------------------------------------------- how a page is laid out

## A piece of metal with its name in it, and black glass let into that. Returns the glass.
## (The letters stand so close there that one space between two words is lost among them.)
func _panel(r: Rect2, s: String) -> Rect2:
	var g := UI.panel(self, r, s)
	draw_rect(g, UI.BLACK)
	return g


## How high a panel with so many lines is.
static func _high(n: int, row := ROW) -> float:
	return 34.0 + n * row


## The `i`th line of a panel, with what it is about: its name, and under that what it does.
## Returns where it lies.
func _line(g: Rect2, i: int, name := "", about := "", row := ROW) -> Rect2:
	var b := UI.snap(Rect2(g.position.x + 2, g.position.y + 2 + i * row, g.size.x - 4, row - 2.0))
	draw_rect(b, Color("002e24") if i % 2 == 0 else Color("00231b"))
	if name != "":
		_words(b, 14.0, name, about, 270.0)
	return b


func _words(b: Rect2, x: float, name: String, about: String, wide: float, lit := false) -> void:
	var m := b.get_center().y
	UI.text(self, Vector2(b.position.x + x, m + (-3.0 if about != "" else 5.5)), name, 15, UI.GLOW if lit else Color("2fe0ae"), "label", 0, wide)
	if about != "":
		UI.text(self, Vector2(b.position.x + x, m + 15.0), about, 13, Color("5fa892"), "text", 0, wide)


## Something to slide.
func _slide(b: Rect2, k: String, lo: float, hi: float, fmt: String, step := 0.0) -> void:
	slider(k, Rect2(b.position.x + 300, b.get_center().y - 15, 410, 30), Prefs.v[k], lo, hi, func(v): _put(k, v), fmt % Prefs.v[k], step)


## A line that is a switch from one end to the other.
func _switch(b: Rect2, k: String, name: String, about := "") -> void:
	toggle(k, b.grow_individual(-12, 0, -8, 0), "", Prefs.v[k], func(v): _put(k, v))
	_words(b, 76.0, name, about, b.size.x - 86.0, warm(k) > 0.4)


## Two panels side by side under another. Returns where they go.
func _pair(z: Rect2, y: float, h: float) -> Array[Rect2]:
	var w := (z.size.x - 10.0) * 0.5
	return [Rect2(z.position.x, y, w, h), Rect2(z.position.x + w + 10.0, y, w, h)]


## One of several to choose from, side by side.
func _pick(id: String, b: Rect2, i: int, w: float, s: String, on: bool, fn: Callable, emblem := "") -> void:
	var o := {"on": on, "size": 14}
	if emblem != "":
		o["emblem"] = emblem
	button(id, Rect2(b.position.x + 300 + i * (w + 6.0), b.get_center().y - 17, w, 34), s, fn, o)


# ------------------------------------------------------------- the pages

func _play(z: Rect2) -> void:
	var g := _panel(Rect2(z.position, Vector2(z.size.x, _high(5))), "Eye and hand")
	_slide(_line(g, 0, "Field of view", "How much is seen at once"), "fov", 60.0, 120.0, "%d degrees", 1.0)
	_slide(_line(g, 1, "Mouse speed", "How far the eye turns for it"), "sensitivity", 0.05, 1.5, "%.2f")
	_slide(_line(g, 2, "Head movement", "How much a walk rocks the view"), "bob", 0.0, 1.5, "%.2f")
	_slide(_line(g, 3, "Blood", "How much there is of it"), "blood", 0.0, 2.0, "%.1f", 0.1)
	_slide(_line(g, 4, "Size of the interface", "Smaller, and more of the world shows"), "ui", 0.7, 1.0, "%.2f", 0.05)
	var at := _pair(z, z.position.y + _high(5) + 8.0, z.size.y - _high(5) - 8.0)
	var row := (at[0].size.y - 34.0) / 5.0
	g = _panel(at[0], "On the page")
	_switch(_line(g, 0, "", "", row), "names", "Names over people's heads", "What they are doing, and whether they are hurt")
	_switch(_line(g, 1, "", "", row), "bubbles", "Speech bubbles over people's heads", "What is said, over whoever says it")
	_switch(_line(g, 2, "", "", row), "subtitles", "What is said, written out", "At the left edge, with the speaker's name")
	_switch(_line(g, 3, "", "", row), "vitals", "What the body wants", "The window over the left console%s" % _by("vitals"))
	_switch(_line(g, 4, "", "", row), "minimap", "Small map", "At the upper right%s" % _by("minimap"))
	g = _panel(at[1], "How it handles")
	_switch(_line(g, 0, "", "", row), "crosshair", "Crosshair", "The mark in the middle of the page")
	_switch(_line(g, 1, "", "", row), "sway", "Hands lag behind the eye", "What is held follows a moment later")
	_switch(_line(g, 2, "", "", row), "invert", "Upside-down mouse", "Push it away, and look down")
	_switch(_line(g, 3, "", "", row), "hold_crouch", "Hold to crouch", "Otherwise once to go down, and once to get up")
	_switch(_line(g, 4, "", "", row), "auto_jump", "Hop up single blocks", "By walking into them, with no key pressed")


## The key that does the same, if there is one.
static func _by(command: String) -> String:
	var k: String = Prefs.hint(command)
	return " (%s)" % k if k != "" else ""


func _picture(z: Rect2) -> void:
	const HIGH := 38.0
	var g := _panel(Rect2(z.position, Vector2(z.size.x, _high(7, HIGH))), "How it is drawn")
	_switch(_line(g, 0, "", "", HIGH), "realism", "Realism", "People smooth and drawn as in an anime, and not in blocks. Everything else about the game is the same")
	_slide(_line(g, 1, "Near distance", "How far the world is there in full", HIGH), "view", 4.0, 16.0, "%d columns", 1.0)
	_slide(_line(g, 2, "Shadows reach", "How far off things still cast one", HIGH), "shadows", 40.0, 260.0, "%d m", 5.0)
	_slide(_line(g, 3, "People drawn", "The nearest first", HIGH), "folk", 30.0, 220.0, "%d", 5.0)
	_slide(_line(g, 4, "Sharpness", "Over 1 is finer than the screen", HIGH), "scale", 0.5, 1.5, "%.2f", 0.05)
	var f := clampi(int(Prefs.v["finery"]), 0, 3)
	var l := _line(g, 5, "Finery", ["The same light, rough edges", "Halos, splashes, puddles", "And smooth edges, light in water", "And soft shadows, mirrors"][f], HIGH)
	for i in 4:
		button("f%d" % i, Rect2(l.position.x + 300 + i * 104.0, l.get_center().y - 17, 98, 34), ["plain", "good", "fine", "finest"][i], func(): _put("finery", i), {"on": f == i, "size": 14, "tip": FINERY[i]})
	_slide(_line(g, 6, "Flashes and flicker", "Of weapons, and of being struck by one", HIGH), "flicker", 0.0, 1.0, "%.2f", 0.05)
	var y := z.position.y + _high(7, HIGH) + 8.0
	var at := _pair(z, y, z.end.y - y)
	g = _panel(Rect2(at[0].position, Vector2(at[0].size.x, _high(3))), "The screen")
	var less: String = game.smooth.word() if game else ""
	_switch(_line(g, 0), "smooth", "Keep it smooth", less if less != "" else "What is missed least goes when pictures come slowly")
	_switch(_line(g, 1), "vsync", "Wait for the screen", "No tearing, and the picture a little later")
	_switch(_line(g, 2), "fullscreen", "Whole screen", "Nothing else round the edges")
	# how it is getting on with all that
	g = _panel(Rect2(at[0].position.x, y + _high(3) + 8.0, at[0].size.x, at[0].size.y - _high(3) - 8.0), "As it is now")
	var n := int(Engine.get_frames_per_second())
	var m := g.get_center().y
	UI.lit(self, Vector2(g.position.x + 118, m + 16), str(n), 42, UI.mood(n / 60.0), "head", 2)
	UI.text(self, Vector2(g.position.x + 132, m - 2), "pictures a second", 15, UI.TEXT, "label")
	UI.bar(self, Rect2(g.position.x + 132, m + 7, g.size.x - 150, 14), n / 60.0, UI.tone(n / 60.0))
	g = _panel(at[1], "If the picture stutters")
	var row := (at[1].size.y - 34.0) / 5.0
	for i in 5:
		var v: Array = [["bulb", "Bring finery down first.", "Nothing else is worth as much."], ["clear", "Then how far shadows reach.", "Far ones are hardly missed."], ["atlas", "Then near distance.", "Beyond it the land is drawn from memory."], ["focus", "Then sharpness.", "At a half the dots are twice as large, and still sharp."], ["company", "How many people last.", "Only a crowd is much work."]][i]
		var b := _line(g, i, "", "", row)
		UI.emblem(self, Vector2(b.position.x + 28, b.get_center().y), v[0], 24.0)
		_words(b, 56.0, v[1], v[2], b.size.x - 66.0)


func _sound(z: Rect2) -> void:
	var g := _panel(Rect2(z.position, Vector2(z.size.x, _high(4))), "How loud")
	for i in 4:
		var v: Array = [["Everything", "master", "Over all the others"], ["Voices", "voices", "Everybody who talks"], ["The world", "world", "Steps, weather, beasts and machines"], ["Music", "music", "And whoever sits down to play some"]][i]
		_slide(_line(g, i, v[0], v[2]), v[1], 0.0, 1.0, "%.2f")
	var at := _pair(z, z.position.y + _high(4) + 8.0, _high(2))
	g = _panel(at[0], "What is said")
	_switch(_line(g, 0), "bubbles", "Speech bubbles over people's heads", "What is said, over whoever says it")
	_switch(_line(g, 1), "subtitles", "What is said, written out", "At the left edge, with the speaker's name")
	g = _panel(at[1], "Good to know")
	var b := g.grow(-2.0)
	draw_rect(b, Color("00231b"))
	UI.emblem(self, Vector2(b.position.x + 30, b.position.y + 34), "bulb", 27.0)
	para(b.position + Vector2(60, 10), "People babble in tongues of their own. What they mean is written over their heads, or at the left edge, so one of the two had better stay on.", b.size.x - 74, 14, Color("8fcdb8"))


func _world_tab(z: Rect2) -> void:
	var g := _panel(Rect2(z.position, Vector2(z.size.x, _high(3))), "Days and seasons")
	_slide(_line(g, 0, "Length of a day", "From one midnight to the next"), "day", 8.0, 240.0, "%d minutes", 1.0)
	var b := _line(g, 1, "Season", "Turning with the year, or held")
	for i in 5:
		_pick("s%d" % i, b, i, 106.0, ["turning", "spring", "summer", "autumn", "winter"][i], int(Prefs.v["season"]) == i - 1, func(): _put("season", i - 1), ["hourglass", "spring", "summer", "autumn", "winter"][i])
	_switch(_line(g, 2), "bright_night", "Bright nights", "The sun still sets. It is only easier to see.")
	g = _panel(Rect2(z.position.x, z.position.y + _high(3) + 8.0, z.size.x, _high(2)), "Growing old")
	_switch(_line(g, 0), "aging", "People grow old, and die of it", "Off, and everybody stays the age they are")
	b = _line(g, 1, "Nobody ages past", "They grow up to it, and stay there")
	for i in 3:
		var n: int = [0, 25, 40][i]
		_pick("a%d" % n, b, i, 106.0, ["no limit", "25", "40"][i], int(Prefs.v["stop_aging"]) == n, func(): _put("stop_aging", n))
	var c := Rect2(z.position.x, z.position.y + _high(3) + _high(2) + 16.0, z.size.x, 44.0)
	draw_rect(UI.snap(c), Color("00231b"))
	UI.emblem(self, c.position + Vector2(24, 22), "bulb", 21.0)
	UI.text(self, c.position + Vector2(46, 27), "Holding a season holds it for everyone: crops, weather, and the length of the evenings.", 14, Color("8fcdb8"), "text", 0, c.size.x - 58)


## A key as people call it.
static func _called(k: String) -> String:
	if k.begins_with("mouse"):
		return {"mouse1": "Left button", "mouse2": "Right button", "mouse3": "Middle button"}.get(k, "Button %s" % k.substr(5))
	return k if k != "" else "-"


func _keys(z: Rect2, whole: Rect2) -> void:
	var g := _panel(z, "Every key")
	var k := Rect2(z.end.x - 144, z.position.y + 2, 136, 22)
	UI.plate(self, "gkey_hot" if warm("reset") > 0.4 else "gkey", k)
	UI.icon(self, k.position + Vector2(17, 11), "swap", 13.0)
	UI.text(self, k.position + Vector2(31, 16.2), "AS THEY WERE", 13, UI.TEXT, "label", 0, 100)
	hot("reset", k, func(): Prefs.reset_keys(), "Every key back to what it was at first")
	var c := UI.snap(Rect2(g.position + Vector2(2, 2), Vector2(g.size.x - 4, 32)))
	draw_rect(c, Color("00231b"))
	UI.emblem(self, c.position + Vector2(18, 16), "bulb", 17.0)
	UI.text(self, c.position + Vector2(34, 21), "Press a box, then a key or a mouse button. Delete empties it.", 14, Color("8fcdb8"))
	UI.text(self, Vector2(c.end.x - 312, c.position.y + 21), "FIRST", 12, UI.DIM, "label", 1)
	UI.text(self, Vector2(c.end.x - 106, c.position.y + 21), "OR ELSE", 12, UI.DIM, "label", 1)
	# every command, with a line over each part of them
	var v := []
	for com: Array in Prefs.COMMANDS:
		if PARTS.has(com[0]):
			v.append(PARTS[com[0]])
		v.append(com)
	rows("keys", Rect2(g.position + Vector2(2, 37), g.size - Vector2(4, 37)), v.size(), (g.size.y - 37.1) / 14.0, func(i: int, b: Rect2):
		if v[i] is String:
			UI.heading(self, b.position + Vector2(12, 12), v[i], b.size.x - 24, UI.DIM)
			return
		b = UI.snap(Rect2(b.position, b.size - Vector2(0, 3)))
		var com: String = v[i][0]
		draw_rect(b, Color("002e24"))
		UI.text(self, Vector2(b.position.x + 12, b.get_center().y + 5.5), v[i][1], 15, Color("2fe0ae"), "label", 0, b.size.x - 440)
		for j in 2:
			var on: bool = waiting.size() == 2 and waiting[0] == com and waiting[1] == j
			button("k%d%d" % [Prefs.COMMANDS.find(v[i]), j], Rect2(b.end.x - 412 + j * 206, b.position.y + 2, 200, b.size.y - 4), "press something" if on else _called(Prefs.keys[com][j]), func(): waiting = [com, j], {"tone": "amber" if on else "metal", "size": 14}), false)
	pager("keys", whole, 11)


# ------------------------------------------------------------- the language model

func _model(z: Rect2) -> void:
	var g := _panel(Rect2(z.position, Vector2(z.size.x, 170)), "Whose mind they have")
	var half := (g.size.x - 6.0) * 0.5
	for i in 2:
		var b := UI.snap(Rect2(g.position.x + 2 + i * (half + 2.0), g.position.y + 2, half, 48))
		draw_rect(b, Color("002e24"))
		if i == 0:
			_switch(b, "llm_on", "Let a language model speak for people", "Conversations, letters, books and signs")
		else:
			_switch(b, "llm_all", "Ask it before things are decided", "Councils, companies, grudges, names. One person's whole mind: %s" % Prefs.hint("admin"))
	var y := g.position.y + 57.0
	var x := g.position.x + 14.0
	UI.text(self, Vector2(x, y + 23), "Address", 15, UI.TEXT, "label")
	field("url", Rect2(x + 74, y, 510, 34), Prefs.v["llm_url"], func(t): _put("llm_url", t))
	button("ask", Rect2(g.end.x - 212, y - 1, 200, 36), "Asking..." if asking else "Connect", _ask, {"icon": "signal", "off": asking, "tone": "amber", "size": 15})
	y += 40.0
	UI.text(self, Vector2(x, y + 23), "Model", 15, UI.TEXT, "label")
	field("model", Rect2(x + 74, y, 340, 34), Prefs.v["llm_model"], func(t): _put("llm_model", t), "whatever it is serving")
	UI.text(self, Vector2(x + 434, y + 23), "Key", 15, UI.TEXT, "label")
	field("key", Rect2(x + 474, y, g.end.x - 12.0 - x - 474, 34), Prefs.v["llm_key"], func(t): _put("llm_key", t), "if it wants one", true)
	# how it is to answer
	var c := Rect2(z.position.x, z.position.y + 178, 444, z.size.y - 178)
	g = _panel(c, "How it answers")
	var foot := 38.0 if server.has("sampling") else 0.0
	var row := (g.size.y - 4.0 - foot) / 9.0
	var n := 0
	for s in [["llm_context", "Context", 1024.0, 131072.0, "%d", 256.0], ["llm_max", "Longest answer", 64.0, 4096.0, "%d", 16.0], ["llm_temp", "Temperature", 0.0, 2.0, "%.2f", 0.05], ["llm_top_p", "Top-p", 0.05, 1.0, "%.2f", 0.01], ["llm_top_k", "Top-k", 0.0, 200.0, "%d", 1.0], ["llm_min_p", "Min-p", 0.0, 0.5, "%.2f", 0.01], ["llm_repeat", "Repetition", 1.0, 1.5, "%.2f", 0.01], ["llm_abreast", "Asked at once", 1.0, 8.0, "%d", 1.0]]:
		var b := _line(g, n, "", "", row)
		UI.text(self, Vector2(b.position.x + 12, b.get_center().y + 5), s[1], 14, Color("2fe0ae"), "label", 0, 122)
		slider(s[0], Rect2(b.position.x + 136, b.get_center().y - 13, 200, 26), Prefs.v[s[0]], s[2], s[3], func(v): _put(s[0], v), s[4] % Prefs.v[s[0]], s[5])
		n += 1
	var b := _line(g, n, "", "", row)
	UI.text(self, Vector2(b.position.x + 12, b.get_center().y + 5), "Thinking", 14, Color("2fe0ae"), "label")
	for i in 4:
		button("th%d" % i, Rect2(b.position.x + 136 + i * 74, b.get_center().y - 15, 70, 30), ["off", "low", "mid", "high"][i], func(): _put("llm_think", i), {"on": int(Prefs.v["llm_think"]) == i, "size": 14})
	if foot > 0.0:
		button("take", Rect2(g.position.x + 2, g.end.y - 36, g.size.x - 4, 34), "Use the server's own settings", _adopt, {"emblem": "tick", "size": 15})
	# what it says about itself
	c = Rect2(c.end.x + 10, c.position.y, z.end.x - c.end.x - 10, c.size.y)
	if server.has("template") and server["template"] != "":
		g = _panel(c, "How it hears us")
		var v := UI.flow(server["template"], 13, g.size.x - 24, "mono")
		var most := int((g.size.y - 14.0) / 16.0)
		for i in mini(v.size(), most):
			UI.text(self, g.position + Vector2(12, 19 + i * 16), v[i] if i < most - 1 or v.size() <= most else "...", 13, UI.TEXT, "mono")
		return
	g = _panel(c, "Signal")
	if said != "":
		UI.emblem(self, g.position + Vector2(24, 25), "tick" if not server.is_empty() else "warn", 21.0)
		para(g.position + Vector2(46, 9), said, g.size.x - 60, 15, UI.TEXT if not server.is_empty() else Color("ffc88a"), 12)
	else:
		UI.emblem(self, g.position + Vector2(24, 25), "bulb", 21.0)
		para(g.position + Vector2(46, 9), "Any server that speaks the OpenAI chat protocol will do: llama.cpp, vLLM, Ollama, LM Studio. Connect to read its model, context length, sampling defaults and chat template.", g.size.x - 60, 15, Color("8fcdb8"))


func _ask() -> void:
	asking = true
	said = ""
	BloomArt.inspect("llm", Prefs.v["llm_url"], Prefs.v["llm_key"])


func _process(dt: float) -> void:
	super(dt)
	if asking:
		var d = BloomArt.collect("llm")
		if d:
			_heard(d)


func _heard(d: Dictionary) -> void:
	asking = false
	if d.has("error"):
		said = d["error"]
		server = {}
		return
	server = d
	said = "It answers."
	if d.get("model", "") != "":
		_put("llm_model", d["model"])
	if d.get("context", 0) > 0:
		_put("llm_context", d["context"])


func _adopt() -> void:
	var s: Dictionary = server["sampling"]
	for k in s:
		if Prefs.v.has("llm_" + k):
			_put("llm_" + k, s[k])
