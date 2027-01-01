class_name MindCard
extends RefCounted
## How somebody's mind is painted, wherever that is asked for: on the page of whoever has been chosen (F6), and on the glass before their
## eyes (`eyes.gd`). What there is to paint comes from `true_llm_of` and `host_sheet`, and is the same in both.

## What a step of a plan has come to: its sign, its light, and whether it is over.
const STANDS := {
	"todo": ["", Color("35a485"), false], "going": ["arrow", Color("1ee8b4"), false], "there": ["mind", Color("8ceaff"), false],
	"done": ["check", Color("1ee8b4"), true], "failed": ["cross", Color("ff3a5e"), true], "skipped": ["minus", Color("35a485"), true],
}
## What somebody is asked, and what is said of them meanwhile.
const DOES := {
	"wakes": "taking stock of who they are", "decides": "deciding what to do", "plans": "thinking out how", "does": "doing what they came for", "answers": "looking for an answer", "looks back": "going over the day", "wanders": "letting their thoughts wander",
	"dreams": "dreaming", "learns": "making something of it", "gathers up": "gathering up what has been", "is answered": "being answered", "finds the words": "looking for words",
}

static var _flows := {}


## Cut into lines, and remembered: it is painted sixty times in a second, and is the same nearly every time.
static func flow(s: String, px: int, wide: float, kind := "text") -> PackedStringArray:
	var key := "%s|%d|%d|%s" % [s, px, int(wide), kind]
	if not _flows.has(key):
		if _flows.size() > 700:
			_flows.clear()
		_flows[key] = UI.flow(s, px, wide, kind)
	return _flows[key]


## Some lines of it, one under another. Returns how much room that took.
static func para(c: CanvasItem, at: Vector2, s: String, wide: float, px := 14, col := UI.TEXT, most := 99, kind := "text", step := 1.36) -> float:
	var v := flow(s, px, wide, kind)
	var n := mini(v.size(), most)
	for i in n:
		var t := v[i] if i < n - 1 or v.size() <= n else UI.fit(v[i] + " " + v[i + 1], px, kind, wide)
		c.draw_string(UI.font(kind), at + Vector2(0, px + i * px * step), t, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)
	return n * px * step


## In a word or two what goes on in there: for a page with room for a line of it.
## `about` is what they are about, as it is said of them (`status`): whoever sleeps is not awake, and is left alone until morning.
static func state(m: Dictionary, about := "") -> String:
	if m.get("ended", "") != "":
		return "It is over: %s" % m["ended"]
	if not m.get("on", false):
		return "Off. What they remember is kept (%s)." % count(m["memories"], "memory", "memories") if m.get("kept", false) else "Off: they live by their own wits."
	if not m.get("up", false):
		return "Nobody answers. Meanwhile they live by their own wits."
	var asks: String = m.get("asks", "")
	if asks == "":
		return "%s. %s, %s." % ["Asleep, and left alone until they wake" if about.begins_with("sleeping") else "Awake", count(m["memories"], "memory", "memories"), count(m["aims"].size(), "aim", "aims")]
	return "%s, %.0f s" % [Screen.sentence(doing(asks)), m.get("waits", 0.0)]


static func doing(asks: String) -> String:
	return "thinking twice about something" if asks.begins_with("thinks twice") else DOES.get(asks, asks)


static func count(n: int, one: String, many: String) -> String:
	return "%d %s" % [n, one if n == 1 else many]


## What they want, the most wanted first, and how far along they are with it: as much of it as there is room for. Returns how much that was.
static func aims(c: CanvasItem, r: Rect2, v: Array, words: PackedStringArray, beat := 0.0) -> float:
	var y := r.position.y
	var x := r.position.x
	if v.is_empty():
		UI.text(c, Vector2(x, y + 16), "Nothing in particular, just now.", 14, UI.DIM)
		y += 24.0
	for a: Dictionary in v:
		if y > r.end.y - 34.0:
			break
		var on: bool = a["now"]
		var tone := UI.GLOW if on else (UI.TEXT if not a["rests"] else UI.DIM)
		# how badly, as a light down the side
		UI.hair(c, Rect2(x, y + 2.0, 3.0, 14.0), Color(UI.GLOW, 0.25 + 0.75 * float(a["weight"])))
		UI.text(c, Vector2(x + 10, y + 14), Screen.sentence(a["what"]), 14, tone, "bold", 0, r.size.x - 10.0 - (54.0 if a["steps"].size() > 0 else 0.0))
		if a["steps"].size() > 0:
			UI.thread(c, Rect2(r.end.x - 44.0, y + 7.0, 44.0, 4.0), a["along"], UI.GLOW)
		y += 18.0
		var why: String = a["why"] if a["why"] != "" else a["from"]
		if a["rests"]:
			why = "put off for now"
		y += para(c, Vector2(x + 10, y - 1.0), why, r.size.x - 12.0, 12, UI.DIM, 1)
		# (what is behind them is only worth a line each for what they are about)
		var shown := 0
		for s: Dictionary in a["steps"]:
			var k: Array = STANDS[s["stand"]]
			if y > r.end.y - 16.0 or shown > 6 or k[2] and not on:
				continue
			shown += 1
			var now: bool = s["now"]
			var at := Vector2(x + 17, y + 9)
			if k[0] != "":
				UI.icon(c, at, k[0], 11.0, Color(k[1], 0.55 + 0.45 * sin(beat * 4.0) if now else 1.0))
			else:
				UI.frame(c, Rect2(at - Vector2(3.5, 3.5), Vector2(7, 7)), k[1])
			var where: String = s["where"]
			var col: Color = Color("c8ffe9") if now else (UI.DIM if k[2] else UI.TEXT)
			UI.text(c, Vector2(x + 28, y + 13), s["text"], 13, col, "text", 0, r.size.x - 30.0)
			y += 16.0
			var under: String = s["came"] if s["came"] != "" else (where if not k[2] else "")
			if under != "" and y < r.end.y - 14.0:
				UI.text(c, Vector2(x + 28, y + 10), under, 11, Color("ff9aae") if s["stand"] == "failed" else UI.DIM, "text", 0, r.size.x - 30.0)
				y += 13.0
		y += 6.0
	for w in words:
		if y > r.end.y - 14.0:
			break
		UI.icon(c, Vector2(x + 5, y + 8), "hook", 10.0, UI.AMBER if w.contains("that is past") else UI.DIM)
		UI.text(c, Vector2(x + 14, y + 12), Screen.sentence(w), 12, UI.AMBER if w.contains("that is past") else UI.DIM, "text", 0, r.size.x - 14.0)
		y += 16.0
	return y - r.position.y
