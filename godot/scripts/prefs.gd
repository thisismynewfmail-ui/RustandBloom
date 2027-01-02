extends Node
## What the player has chosen, kept between sessions. Autoloaded as `Prefs`.

signal changed

const PATH := "user://prefs.json"
## The picture has been made anew so many times: what was chosen for how much of it is to be drawn was chosen for another one.
const PICTURE := 2

## Every command and its two keys. Mouse buttons are written "mouse1" and so on.
const COMMANDS := [
	["forward", "Walk forward", "W", "Up"], ["back", "Walk back", "S", "Down"], ["left", "Step left", "A", "Left"], ["right", "Step right", "D", "Right"],
	["jump", "Jump", "Space", ""], ["sprint", "Run", "Shift", ""], ["crouch", "Crouch and crawl", "Ctrl", "C"],
	["use", "Use, talk, pick up", "E", "Enter"], ["attack", "Strike, dig; fire or swing a weapon", "mouse1", ""], ["alt", "Place, eat; aim a weapon, or ward off", "mouse2", ""], ["other", "Second thing to do with it; look an android over", "F", ""],
	["drop", "Drop what is held", "Q", ""], ["shape", "Load a weapon (held: look it over); block shape", "R", ""], ["stow", "Put a weapon away, or take it out again", "X", ""], ["turn", "Turn what is being placed", "T", ""],
	["bag", "Bag and hand crafting", "Tab", "I"], ["people", "People you know", "J", ""], ["map", "Map", "M", ""], ["standing", "What they say of you", "K", ""], ["market", "Prices and shares", "N", ""],
	["phone", "Handset", "P", ""], ["party", "Those who walk with you", "O", ""], ["view", "See yourself", "F5", ""],
	["vitals", "What the body wants: show or hide", "V", ""], ["minimap", "Small map: show or hide", "B", ""], ["pointer", "Free the pointer while held", "Alt", ""], ["help", "What everything is, and every key", "F1", ""], ["say", "Say something aloud", "Y", ""],
	["bell", "Riding: the bell", "H", ""], ["lantern", "Riding: the lantern", "L", ""], ["mind", "Behind somebody's eyes: what goes on in there", "L", ""], ["chase", "Riding: from the seat, or from behind", "V", ""],
	["inspect", "Look into someone", "F2", ""], ["creative", "Creative mode", "F4", ""], ["capsule", "Capsule (creative mode): somebody in, or out", "J", ""], ["admin", "The overseer's view", "F6", ""], ["debug", "Under the skin", "F7", ""], ["photo", "Take a picture", "F12", ""],
	["menu", "Menu", "Escape", ""],
	["slot1", "First on the belt", "1", ""], ["slot2", "Second", "2", ""], ["slot3", "Third", "3", ""], ["slot4", "Fourth", "4", ""], ["slot5", "Fifth", "5", ""],
	["slot6", "Sixth", "6", ""], ["slot7", "Seventh", "7", ""], ["slot8", "Eighth", "8", ""], ["slot9", "Ninth", "9", ""],
]

## What is on the buttons of a pad (`pad.gd`).
const BUTTONS := {
	"jump": "A", "use": "X", "other": "Y", "crouch": "B", "drop": "R3", "sprint": "L3", "bag": "VIEW", "menu": "MENU", "map": "D-UP", "shape": "D-DOWN", "turn": "D-LEFT", "stow": "D-RIGHT", "attack": "RT", "alt": "LT",
}

## One is on foot or in a saddle; in creative mode or not; and behind one's own eyes, or somebody else's.
const SHARED := [["vitals", "chase"], ["people", "capsule"], ["lantern", "mind"]]

var v := {
	"fov": 90.0, "sensitivity": 0.30, "invert": false, "view": 8, "finery": 2, "shadows": 80.0, "folk": 120, "smooth": true, "bob": 0.7, "sway": true, "blood": 1.0, "ui": 1.0,
	"vsync": true, "fullscreen": false, "scale": 1.0, "master": 0.8, "voices": 0.8, "world": 0.9, "music": 0.5, "subtitles": true, "bubbles": true, "names": true, "crosshair": true, "vitals": true, "minimap": true,
	"realism": false,  # everybody smooth and drawn as in an anime, and not in blocks; the game is the same
	"flicker": 1.0,  # how much there may be of flashes, and of whatever jumps about on the picture
	"bright_night": false, "aging": true, "stop_aging": 0, "season": -1, "day": 40.0, "hold_crouch": true, "auto_jump": false,
	"llm_on": false, "llm_all": false, "llm_url": "http://10.0.0.125:5080/v1", "llm_model": "", "llm_key": "", "llm_context": 8192, "llm_temp": 0.8, "llm_top_p": 0.95,
	"llm_top_k": 40, "llm_min_p": 0.05, "llm_repeat": 1.05, "llm_think": 0, "llm_max": 400, "llm_abreast": 2,
	"favourite": {},
}
var keys := {}
## Was it a pad that was touched last? Then it is its buttons that the hints speak of.
var pad := false
## Set while testing: choices then last only as long as the run.
var quiet := false


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	for c in COMMANDS:
		keys[c[0]] = [c[2], c[3]]
	if FileAccess.file_exists(PATH):
		var d = JSON.parse_string(FileAccess.get_file_as_string(PATH))
		if d is Dictionary:
			var stale: bool = int(d.get("picture", 1)) < PICTURE
			for k in d.get("v", {}):
				if v.has(k) and not (stale and k in ["view", "finery", "shadows", "scale"]):
					v[k] = d["v"][k]
			for k in d.get("keys", {}):
				if keys.has(k) and d["keys"][k] is Array and d["keys"][k].size() == 2:
					keys[k] = d["keys"][k]
			# a command there was not yet when this was written down does not take a key from another
			var given: Dictionary = d.get("keys", {})
			for c in COMMANDS:
				if not given.has(c[0]):
					keys[c[0]] = keys[c[0]].map(func(k): return "" if given.keys().any(func(o): return not _share(o, c[0]) and given[o] is Array and k in given[o]) else k)
	bind_all()
	apply()


func save() -> void:
	if quiet:
		return
	var f := FileAccess.open(PATH, FileAccess.WRITE)
	if f:
		f.store_string(JSON.stringify({"v": v, "keys": keys, "picture": PICTURE}, "\t"))


func put(k: String, x: Variant) -> void:
	v[k] = x
	apply()
	save()
	changed.emit()


## Is it never both at once that these two are wanted? Then they may have the same key.
static func _share(a: String, b: String) -> bool:
	return SHARED.has([a, b]) or SHARED.has([b, a])


func bind(command: String, which: int, key: String) -> void:
	# one key does one thing
	if key != "":
		for c in keys:
			for i in 2:
				if keys[c][i] == key and not _share(c, command):
					keys[c][i] = ""
	keys[command][which] = key
	bind_all()
	save()


func reset_keys() -> void:
	for c in COMMANDS:
		keys[c[0]] = [c[2], c[3]]
	bind_all()
	save()


func bind_all() -> void:
	for c in keys:
		if not InputMap.has_action(c):
			InputMap.add_action(c, 0.4)
		InputMap.action_erase_events(c)
		for k in keys[c]:
			var e := event_of(k)
			if e:
				InputMap.action_add_event(c, e)


static func event_of(k: String) -> InputEvent:
	if k == "":
		return null
	if k.begins_with("mouse"):
		var m := InputEventMouseButton.new()
		m.button_index = int(k.substr(5)) as MouseButton
		return m
	var e := InputEventKey.new()
	e.physical_keycode = OS.find_keycode_from_string(k)
	return e


static func name_of(e: InputEvent) -> String:
	if e is InputEventMouseButton:
		return "mouse%d" % e.button_index
	if e is InputEventKey:
		var c: Key = e.physical_keycode if e.physical_keycode != KEY_NONE else e.keycode
		return OS.get_keycode_string(c)
	return ""


## Everything the language model needs to know about how it is to be asked.
func mind() -> Dictionary:
	return {"on": v["llm_on"], "all": v["llm_all"], "url": v["llm_url"], "key": v["llm_key"], "model": v["llm_model"], "context": v["llm_context"], "max": v["llm_max"], "temp": v["llm_temp"], "top_p": v["llm_top_p"],
		"top_k": v["llm_top_k"], "min_p": v["llm_min_p"], "repeat": v["llm_repeat"], "think": v["llm_think"], "abreast": v["llm_abreast"]}


## The key to show in a hint.
func hint(command: String) -> String:
	if pad and BUTTONS.has(command):
		return BUTTONS[command]
	var k: String = keys.get(command, ["", ""])[0]
	return {"mouse1": "LMB", "mouse2": "RMB", "mouse3": "MMB"}.get(k, k)


func apply() -> void:
	if DisplayServer.get_name() == "headless":
		return
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if v["vsync"] else DisplayServer.VSYNC_DISABLED)
	if OS.get_cmdline_user_args().is_empty():
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN if v["fullscreen"] else DisplayServer.WINDOW_MODE_WINDOWED)
	get_window().content_scale_factor = clampf(v["ui"], 0.7, 1.0)
	for b in [["Master", "master"], ["Voices", "voices"], ["World", "world"], ["Music", "music"]]:
		var i := AudioServer.get_bus_index(b[0])
		if i < 0:
			AudioServer.add_bus()
			i = AudioServer.bus_count - 1
			AudioServer.set_bus_name(i, b[0])
			AudioServer.set_bus_send(i, "Master")
		AudioServer.set_bus_volume_db(i, linear_to_db(maxf(v[b[1]], 0.0001)))
