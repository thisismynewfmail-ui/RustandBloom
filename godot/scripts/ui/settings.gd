extends Screen
## Everything that can be made otherwise.

const TABS := [["Play", "hand"], ["Picture", "eye"], ["Sound", "ear"], ["World", "sun"], ["Keys", "gear"], ["Language model", "mind"]]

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
	var r := Rect2((size - Vector2(1120, 690)) * 0.5, Vector2(1120, 690))
	var q := sheet(r, "Settings", "gear")
	for i in TABS.size():
		button("t%d" % i, Rect2(q.position.x, q.position.y + 6 + i * 54, 200, 44), TABS[i][0], func(): tab = i, {"icon": TABS[i][1], "on": i == tab})
	var z := Rect2(q.position + Vector2(224, 0), q.size - Vector2(224, 0))
	UI.well(self, z, 14, UI.DEEP)
	z = z.grow(-22)
	match tab:
		0: _play(z)
		1: _picture(z)
		2: _sound(z)
		3: _world_tab(z)
		4: _keys(z)
		5: _model(z)


func _row(z: Rect2, y: float, name: String, k: String, lo: float, hi: float, fmt: String, step := 0.0) -> void:
	UI.text(self, z.position + Vector2(0, y + 21), name, 17, UI.PAPER, "bold")
	slider(k, Rect2(z.position + Vector2(230, y), Vector2(340, 30)), Prefs.v[k], lo, hi, func(v): _put(k, v), fmt % Prefs.v[k], step)


func _switch(z: Rect2, y: float, k: String, name: String, tip := "") -> void:
	toggle(k, Rect2(z.position + Vector2(0, y), Vector2(560, 30)), name, Prefs.v[k], func(v): _put(k, v), tip)


func _play(z: Rect2) -> void:
	_row(z, 4, "Field of view", "fov", 60.0, 120.0, "%d degrees", 1.0)
	_row(z, 48, "Mouse speed", "sensitivity", 0.05, 1.5, "%.2f")
	_row(z, 92, "Head movement", "bob", 0.0, 1.5, "%.2f")
	_switch(z, 140, "invert", "Upside-down mouse")
	_switch(z, 178, "hold_crouch", "Hold to crouch, rather than press")
	_switch(z, 216, "auto_jump", "Hop up single blocks when walking into them")
	_switch(z, 252, "sway", "Hands lag behind the eye")
	_switch(z, 288, "crosshair", "Crosshair")
	_switch(z, 324, "subtitles", "Subtitles")
	_row(z, 362, "Blood", "blood", 0.0, 2.0, "%.1f", 0.1)
	_row(z, 402, "Size of the interface", "ui", 0.75, 1.2, "%.2f", 0.05)


func _picture(z: Rect2) -> void:
	_row(z, 4, "Near distance", "view", 4.0, 16.0, "%d columns", 1.0)
	_row(z, 48, "Shadows reach", "shadows", 40.0, 260.0, "%d m", 5.0)
	_row(z, 92, "People drawn", "folk", 30.0, 220.0, "%d", 5.0)
	_row(z, 136, "Sharpness", "scale", 0.5, 1.5, "%.2f", 0.05)
	_switch(z, 190, "vsync", "Wait for the screen")
	_switch(z, 230, "fullscreen", "Whole screen")
	para(z.position + Vector2(0, 290), "Near distance is the world in full; beyond it the land is drawn from memory all the way to the horizon. If the picture stutters, bring sharpness down first, then shadows.", z.size.x, 16, UI.PALE)


func _sound(z: Rect2) -> void:
	for i in 4:
		_row(z, 4 + i * 44, ["Everything", "Voices", "The world", "Music"][i], ["master", "voices", "world", "music"][i], 0.0, 1.0, "%.2f")


func _world_tab(z: Rect2) -> void:
	_row(z, 4, "Length of a day", "day", 8.0, 240.0, "%d minutes", 1.0)
	_switch(z, 56, "bright_night", "Bright nights", "The sun still sets; it is only easier to see")
	_switch(z, 96, "aging", "People grow old and die of it")
	UI.text(self, z.position + Vector2(0, 156), "Nobody ages past", 17, UI.PAPER, "bold")
	for i in 3:
		var n: int = [0, 25, 40][i]
		button("a%d" % n, Rect2(z.position + Vector2(230 + i * 130, 134), Vector2(120, 34)), ["no limit", "25", "40"][i], func(): _put("stop_aging", n), {"on": int(Prefs.v["stop_aging"]) == n})
	UI.text(self, z.position + Vector2(0, 212), "Season", 17, UI.PAPER, "bold")
	for i in 5:
		button("s%d" % i, Rect2(z.position + Vector2(230 + i * 112, 190), Vector2(104, 34)), ["turning", "spring", "summer", "autumn", "winter"][i], func(): _put("season", i - 1), {"on": int(Prefs.v["season"]) == i - 1})
	para(z.position + Vector2(0, 250), "Holding a season holds it for everyone: crops, weather, and the length of the evenings.", z.size.x, 15, UI.PALE)


func _keys(z: Rect2) -> void:
	UI.text(self, z.position + Vector2(0, 14), "Press a box, then a key or a mouse button. Delete empties it.", 15, UI.PALE)
	button("reset", Rect2(z.end.x - 180, z.position.y - 8, 180, 32), "As they were", func(): Prefs.reset_keys())
	var v := Prefs.COMMANDS
	rows("keys", Rect2(z.position + Vector2(0, 34), z.size - Vector2(0, 34)), v.size(), 38.0, func(i: int, b: Rect2):
		UI.text(self, b.position + Vector2(4, 24), v[i][1], 16)
		for j in 2:
			var on: bool = waiting.size() == 2 and waiting[0] == v[i][0] and waiting[1] == j
			var k: String = Prefs.keys[v[i][0]][j]
			button("k%d%d" % [i, j], Rect2(b.position.x + 390 + j * 200, b.position.y + 2, 190, 31), "press something" if on else (k if k != "" else "-"), func(): waiting = [v[i][0], j], {"on": on}))


# ------------------------------------------------------------- the language model

func _model(z: Rect2) -> void:
	var y := z.position.y
	toggle("llm_on", Rect2(z.position, Vector2(400, 28)), "Let a language model speak for people", Prefs.v["llm_on"], func(v): _put("llm_on", v), "Conversations, letters, books and signs")
	toggle("llm_all", Rect2(z.position + Vector2(430, 0), Vector2(300, 28)), "True LLM Mode", Prefs.v["llm_all"], func(v): _put("llm_all", v), "It also decides what they do: plans, errands, deals, hiring, crimes")
	y += 44
	UI.text(self, Vector2(z.position.x, y + 23), "Address", 16, UI.PALE, "bold")
	field("url", Rect2(z.position.x + 90, y, 430, 34), Prefs.v["llm_url"], func(t): _put("llm_url", t))
	button("ask", Rect2(z.position.x + 534, y, 150, 34), "Asking..." if asking else "Connect", _ask, {"icon": "swap", "off": asking})
	y += 44
	UI.text(self, Vector2(z.position.x, y + 23), "Model", 16, UI.PALE, "bold")
	field("model", Rect2(z.position.x + 90, y, 300, 34), Prefs.v["llm_model"], func(t): _put("llm_model", t), "whatever it is serving")
	UI.text(self, Vector2(z.position.x + 404, y + 23), "Key", 16, UI.PALE, "bold")
	field("key", Rect2(z.position.x + 446, y, 238, 34), Prefs.v["llm_key"], func(t): _put("llm_key", t), "if it wants one", true)
	y += 46
	for s in [["llm_context", "Context", 1024.0, 131072.0, "%d", 256.0], ["llm_max", "Longest answer", 64.0, 4096.0, "%d", 16.0], ["llm_temp", "Temperature", 0.0, 2.0, "%.2f", 0.05], ["llm_top_p", "Top-p", 0.05, 1.0, "%.2f", 0.01], ["llm_top_k", "Top-k", 0.0, 200.0, "%d", 1.0], ["llm_min_p", "Min-p", 0.0, 0.5, "%.2f", 0.01], ["llm_repeat", "Repetition", 1.0, 1.5, "%.2f", 0.01], ["llm_abreast", "Asked at once", 1.0, 8.0, "%d", 1.0]]:
		UI.text(self, Vector2(z.position.x, y + 19), s[1], 15, UI.PAPER, "bold")
		slider(s[0], Rect2(z.position.x + 130, y, 210, 26), Prefs.v[s[0]], s[2], s[3], func(v): _put(s[0], v), s[4] % Prefs.v[s[0]], s[5])
		y += 30
	UI.text(self, Vector2(z.position.x, y + 22), "Thinking", 15, UI.PAPER, "bold")
	for i in 4:
		button("th%d" % i, Rect2(z.position.x + 130 + i * 74, y + 2, 68, 30), ["off", "low", "mid", "high"][i], func(): _put("llm_think", i), {"on": int(Prefs.v["llm_think"]) == i})
	if server.has("sampling"):
		button("take", Rect2(z.position.x, y + 44, 300, 32), "Use the server's own settings", _adopt, {"icon": "check"})
	# what it says about itself
	var b := Rect2(z.position.x + 450, z.position.y + 136, z.size.x - 450, z.size.y - 136)
	UI.well(self, b, 10, UI.NIGHT)
	if server.has("template") and server["template"] != "":
		UI.text(self, b.position + Vector2(12, 22), "How it hears us (its chat template)", 14, UI.PALE, "bold")
		para(b.position + Vector2(12, 28), server["template"], b.size.x - 24, 12, UI.PAPER.darkened(0.1), int((b.size.y - 40) / 16.6))
	else:
		para(b.position + Vector2(12, 10), said if said != "" else "Any server that speaks the OpenAI chat protocol will do: llama.cpp, vLLM, Ollama, LM Studio. Connect to read its model, context length, sampling defaults and chat template.", b.size.x - 24, 15, UI.PALE)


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
