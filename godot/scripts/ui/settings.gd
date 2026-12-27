extends Screen
## Everything that can be made otherwise.

const TABS := [["Play", "hand"], ["Picture", "eye"], ["Sound", "music"], ["World", "globe"], ["Keys", "grid"], ["Language model", "chip"]]

## What each of them is.
const FINERY := [
	"Flat walls and plain light. For machines without a graphics card worth the name.",
	"Every surface has its relief and its sheen, lamps have halos, rain splashes.",
	"And water and puddles mirror what stands beside them. A middling card is glad to do it.",
	"And light stands in the air: shafts through fog, dust and leaves. Asks for a good card.",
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
	dim(0.55)
	var r := Rect2((size - Vector2(1190, 710)) * 0.5, Vector2(1190, 710))
	var q := sheet(r, "Settings", "gear")
	for i in TABS.size():
		button("t%d" % i, Rect2(q.position.x, q.position.y + i * 60, 214, 52), TABS[i][0], func(): tab = i, {"icon": TABS[i][1], "on": i == tab, "left": true, "size": 16})
	var z := Rect2(q.position + Vector2(230, 0), q.size - Vector2(230, 0))
	UI.card(self, z, UI.ROW_LOW, UI.EDGE)
	z = z.grow_individual(-20, -16, -20, -16)
	match tab:
		0: _play(z)
		1: _picture(z)
		2: _sound(z)
		3: _world_tab(z)
		4: _keys(z)
		5: _model(z)


## The darker and lighter lines things are written on.
func _line(z: Rect2, y: float, h: float) -> void:
	draw_rect(Rect2(z.position.x - 12, z.position.y + y, z.size.x + 24, h), UI.ROW)


func _row(z: Rect2, y: float, name: String, k: String, lo: float, hi: float, fmt: String, step := 0.0) -> void:
	_line(z, y - 4, 38)
	UI.text(self, z.position + Vector2(0, y + 21), name, 17, UI.TEXT, "bold")
	slider(k, Rect2(z.position + Vector2(230, y), Vector2(360, 30)), Prefs.v[k], lo, hi, func(v): _put(k, v), fmt % Prefs.v[k], step)


func _switch(z: Rect2, y: float, k: String, name: String, tip := "") -> void:
	toggle(k, Rect2(z.position + Vector2(0, y), Vector2(620, 30)), name, Prefs.v[k], func(v): _put(k, v), tip)


func _play(z: Rect2) -> void:
	_row(z, 4, "Field of view", "fov", 60.0, 120.0, "%d degrees", 1.0)
	_row(z, 48, "Mouse speed", "sensitivity", 0.05, 1.5, "%.2f")
	_row(z, 92, "Head movement", "bob", 0.0, 1.5, "%.2f")
	_row(z, 136, "Blood", "blood", 0.0, 2.0, "%.1f", 0.1)
	_row(z, 180, "Size of the interface", "ui", 0.75, 1.2, "%.2f", 0.05)
	_switch(z, 236, "bubbles", "Speech bubbles over people's heads", "What people say, over the head of whoever says it")
	_switch(z, 276, "subtitles", "Subtitles for what is said to you", "Below the crosshair, with the speaker's name")
	_switch(z, 316, "crosshair", "Crosshair")
	_switch(z, 356, "sway", "Hands lag behind the eye")
	_switch(z, 396, "invert", "Upside-down mouse")
	_switch(z, 436, "hold_crouch", "Hold to crouch, rather than press")
	_switch(z, 476, "auto_jump", "Hop up single blocks when walking into them")


func _picture(z: Rect2) -> void:
	_row(z, 4, "Near distance", "view", 4.0, 16.0, "%d columns", 1.0)
	_row(z, 48, "Shadows reach", "shadows", 40.0, 260.0, "%d m", 5.0)
	_row(z, 92, "People drawn", "folk", 30.0, 220.0, "%d", 5.0)
	_row(z, 136, "Sharpness", "scale", 0.5, 1.5, "%.2f", 0.05)
	_line(z, 176, 46)
	UI.text(self, z.position + Vector2(0, 205), "Finery", 17, UI.TEXT, "bold")
	for i in 4:
		button("f%d" % i, Rect2(z.position + Vector2(230 + i * 116, 180), Vector2(108, 38)), ["plain", "good", "fine", "finest"][i], func(): _put("finery", i), {"on": int(Prefs.v["finery"]) == i})
	para(z.position + Vector2(230, 226), FINERY[clampi(int(Prefs.v["finery"]), 0, 3)], z.size.x - 230, 15, UI.DIM)
	_switch(z, 282, "vsync", "Wait for the screen")
	_switch(z, 322, "fullscreen", "Whole screen")
	para(z.position + Vector2(0, 376), "Near distance is the world in full; beyond it the land is drawn from memory all the way to the horizon. If the picture stutters, bring finery down first, then sharpness, then shadows.", z.size.x, 16, UI.DIM)


func _sound(z: Rect2) -> void:
	for i in 4:
		_row(z, 4 + i * 44, ["Everything", "Voices", "The world", "Music"][i], ["master", "voices", "world", "music"][i], 0.0, 1.0, "%.2f")


func _world_tab(z: Rect2) -> void:
	_row(z, 4, "Length of a day", "day", 8.0, 240.0, "%d minutes", 1.0)
	_switch(z, 58, "bright_night", "Bright nights", "The sun still sets; it is only easier to see")
	_switch(z, 98, "aging", "People grow old and die of it")
	UI.text(self, z.position + Vector2(0, 166), "Nobody ages past", 17, UI.TEXT, "bold")
	for i in 3:
		var n: int = [0, 25, 40][i]
		button("a%d" % n, Rect2(z.position + Vector2(230 + i * 134, 142), Vector2(126, 38)), ["no limit", "25", "40"][i], func(): _put("stop_aging", n), {"on": int(Prefs.v["stop_aging"]) == n})
	UI.text(self, z.position + Vector2(0, 222), "Season", 17, UI.TEXT, "bold")
	for i in 5:
		button("s%d" % i, Rect2(z.position + Vector2(230 + i * 116, 198), Vector2(108, 38)), ["turning", "spring", "summer", "autumn", "winter"][i], func(): _put("season", i - 1), {"on": int(Prefs.v["season"]) == i - 1})
	para(z.position + Vector2(0, 262), "Holding a season holds it for everyone: crops, weather, and the length of the evenings.", z.size.x, 15, UI.DIM)


func _keys(z: Rect2) -> void:
	UI.text(self, z.position + Vector2(0, 18), "Press a box, then a key or a mouse button. Delete empties it.", 15, UI.DIM)
	button("reset", Rect2(z.end.x - 180, z.position.y - 4, 180, 34), "As they were", func(): Prefs.reset_keys(), {"tone": "metal", "icon": "swap"})
	var v := Prefs.COMMANDS
	rows("keys", Rect2(z.position + Vector2(-8, 42), z.size - Vector2(-16, 42)), v.size(), 38.0, func(i: int, b: Rect2):
		UI.row(self, b, i)
		UI.text(self, b.position + Vector2(12, 25), v[i][1], 16)
		for j in 2:
			var on: bool = waiting.size() == 2 and waiting[0] == v[i][0] and waiting[1] == j
			var k: String = Prefs.keys[v[i][0]][j]
			button("k%d%d" % [i, j], Rect2(b.end.x - 416 + j * 208, b.position.y + 3, 200, 32), "press something" if on else (k if k != "" else "-"), func(): waiting = [v[i][0], j], {"tone": "amber" if on else "metal", "size": 14}))


# ------------------------------------------------------------- the language model

func _model(z: Rect2) -> void:
	var y := z.position.y
	toggle("llm_on", Rect2(z.position, Vector2(420, 28)), "Let a language model speak for people", Prefs.v["llm_on"], func(v): _put("llm_on", v), "Conversations, letters, books and signs")
	toggle("llm_all", Rect2(z.position + Vector2(450, 0), Vector2(300, 28)), "True LLM Mode", Prefs.v["llm_all"], func(v): _put("llm_all", v), "It also decides what they do: plans, errands, deals, hiring, crimes")
	y += 44
	UI.text(self, Vector2(z.position.x, y + 24), "Address", 16, UI.TEXT, "bold")
	field("url", Rect2(z.position.x + 90, y, 460, 36), Prefs.v["llm_url"], func(t): _put("llm_url", t))
	button("ask", Rect2(z.position.x + 564, y - 1, 190, 38), "Asking..." if asking else "Connect", _ask, {"icon": "signal", "off": asking, "tone": "amber"})
	y += 48
	UI.text(self, Vector2(z.position.x, y + 24), "Model", 16, UI.TEXT, "bold")
	field("model", Rect2(z.position.x + 90, y, 320, 36), Prefs.v["llm_model"], func(t): _put("llm_model", t), "whatever it is serving")
	UI.text(self, Vector2(z.position.x + 430, y + 24), "Key", 16, UI.TEXT, "bold")
	field("key", Rect2(z.position.x + 474, y, 280, 36), Prefs.v["llm_key"], func(t): _put("llm_key", t), "if it wants one", true)
	y += 54
	var n := 0
	for s in [["llm_context", "Context", 1024.0, 131072.0, "%d", 256.0], ["llm_max", "Longest answer", 64.0, 4096.0, "%d", 16.0], ["llm_temp", "Temperature", 0.0, 2.0, "%.2f", 0.05], ["llm_top_p", "Top-p", 0.05, 1.0, "%.2f", 0.01], ["llm_top_k", "Top-k", 0.0, 200.0, "%d", 1.0], ["llm_min_p", "Min-p", 0.0, 0.5, "%.2f", 0.01], ["llm_repeat", "Repetition", 1.0, 1.5, "%.2f", 0.01], ["llm_abreast", "Asked at once", 1.0, 8.0, "%d", 1.0]]:
		if n % 2 == 0:
			draw_rect(Rect2(z.position.x - 12, y - 3, 460, 32), UI.ROW)
		UI.text(self, Vector2(z.position.x, y + 18), s[1], 15, UI.TEXT, "bold")
		slider(s[0], Rect2(z.position.x + 130, y, 216, 26), Prefs.v[s[0]], s[2], s[3], func(v): _put(s[0], v), s[4] % Prefs.v[s[0]], s[5])
		y += 32
		n += 1
	y += 4
	UI.text(self, Vector2(z.position.x, y + 24), "Thinking", 15, UI.TEXT, "bold")
	for i in 4:
		button("th%d" % i, Rect2(z.position.x + 130 + i * 78, y + 2, 72, 34), ["off", "low", "mid", "high"][i], func(): _put("llm_think", i), {"on": int(Prefs.v["llm_think"]) == i})
	if server.has("sampling"):
		button("take", Rect2(z.position.x, y + 46, 436, 36), "Use the server's own settings", _adopt, {"icon": "check"})
	# what it says about itself
	var b := Rect2(z.position.x + 468, z.position.y + 146, z.size.x - 468, z.size.y - 146)
	UI.card(self, b, UI.CARD_LOW, UI.EDGE)
	if server.has("template") and server["template"] != "":
		UI.heading(self, b.position + Vector2(12, 10), "How it hears us", b.size.x - 24)
		var v := UI.flow(server["template"], 13, b.size.x - 24, "mono")
		for i in mini(v.size(), int((b.size.y - 46) / 16.0)):
			UI.text(self, b.position + Vector2(12, 48 + i * 16), v[i], 13, UI.TEXT, "mono")
	else:
		UI.heading(self, b.position + Vector2(12, 10), "Signal", b.size.x - 24)
		para(b.position + Vector2(12, 30), said if said != "" else "Any server that speaks the OpenAI chat protocol will do: llama.cpp, vLLM, Ollama, LM Studio. Connect to read its model, context length, sampling defaults and chat template.", b.size.x - 24, 15, UI.DIM if said == "" else UI.TEXT)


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
