class_name Hud
extends Control
## What one knows without asking, set in metal round the edges of the picture. At the foot two
## consoles and the belt between them; over the left one a window with one's own face and what
## the body wants; above, hanging from the edge, the hour, the way one faces and the sky; a small
## map at the upper right; and down the left side what has happened and what is said. Everything
## here can be pressed as well, while the pointer is free. Nothing here decides anything.
##
## Every piece of it is a `Pane` with a canvas of its own, and is painted again only when
## something on it has changed: `_arrange` tells each of them every frame what stands on it and
## where it hangs.
##
## The metal is `UI` and `world/plate.rs`; the lines on the left are `Notes`, the map is `Mini`,
## the tray of capsules is `Canister`, and whatever is only there for weapons is `ArmsHud`.

const GoodCard := preload("res://scripts/ui/good_card.gd")  # of what somebody has been made into
## Every need and its picture (`world/emblem.rs`), in the order the world counts them.
const NEEDS := [["food", "food"], ["water", "water"], ["sleep", "energy3"], ["relief", "bladder"], ["wash", "hygiene"], ["company", "company"], ["fun", "fun"], ["comfort", "comfort"], ["safety", "safety"], ["purpose", "purpose"]]
## The six that have a card of their own: picture, name, which need it is (-1 for the body's
## heat), and what helps.
const CARDS := [
	["food", "FOOD", 0, "eat something"], ["water", "WATER", 1, "drink something"], ["energy", "ENERGY", 2, "sleep, or at least sit down"], ["warmth", "WARMTH", -1, "clothes, a fire, a roof; or shade"],
	["hygiene", "HYGIENE", 4, "a bath, a basin, a river"], ["bladder", "BLADDER", 3, "a privy"],
]
## The others only speak up when they run low: which, its picture, and the word for it.
const PLAINTS := [[5, "lonely", "Lonely"], [6, "bored", "Bored"], [7, "sore", "Uncomfortable"], [8, "uneasy", "Uneasy"], [9, "aimless", "Aimless"]]
## The three broad gauges: their light, their sign, and a word about each.
const GAUGES := [[Color("08c996"), "plus", "Health: how whole you are"], [Color("e80f44"), "drop", "Blood. It comes back by itself, if it is let"], [Color("f29a2a"), "bolt", "Breath: running and fighting use it up"]]
const SEASONS := ["spring", "summer", "autumn", "winter"]
const WINDS := ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]

# how large everything is, and how far up from the foot of the page the consoles begin
const DESK := Vector2(495, 107)
const SIDE := Vector2(366, 107)
const BELT := Vector2(488.5, 75)
const ROOF := Vector2(681, 53)
const VITALS := Vector2(432, 228)
const LOW := 113.0
const DIAL := Rect2(198.0, 5.0, 285.0, 29.4)  # the compass, in what hangs from above
const FACE := Rect2(21, 21, 96, 168)  # one's own face, in the window over the left console
const EMBER := Rect2(414.5, 149, 19.4, 55)  # and where the lamp in its side shines

var game: Node
var world: BloomWorld
var me := {}
var aim := {}
var hold := {}
var portrait: Texture2D
var notes := Notes.new()
var mini := Mini.new()
var jar := Canister.new()
var arms := ArmsHud.new()
var dig := -1.0
var spread := 0.0
var compass := 0.0
var mode := ""  # small word under the crosshair
var scoped := false
var line_at := Vector2(8, 500)  # where there is room to type something, under what is being said

# the pieces, the lowest first
var _panes: Array[Pane] = []
var _veil: Pane
var _heads := Node2D.new()
var _middle: Pane
var _sign: Pane
var _part: Pane  # the quarter one has come to,
var _lane: Pane  # and the street
var _strip: Pane
var _piece: Pane  # a piece of somebody that one looks at, and all there is to know of it,
var _piece_high := 0.0  # which takes up so much of the page
var _roof: Pane
var _dial: Control
var _sweep: Pane
var _tape: Pane
var _marks: Pane
var _needle: Pane
var _degrees: Pane
var _vitals: Pane
var _tube: Control
var _beam: Pane
var _left: Pane
var _belts: Pane
var _right: Pane
var _lamps: Array[Pane] = []  # over the left console, over the right one, and in the window's side
var _chips: Pane
var _said: Pane
var _rows: Pane
var _hint: Pane

var _mouse := Vector2(-1, -1)
var _over := ""  # what the pointer is on, on which of them, and a word about it
var _over_on: Pane
var _tip := ""
var _down := ""
var _page := Vector2.ZERO  # how large the page was when everything was last laid out,
var _grain := 0.0  # how fine,
var _window_was := 0  # and which window was open
var _stale := true
var _bubbles := []  # who, text, how long
var _tags := {}  # whose name is showing, and how clearly
var _order := []  # the same, the nearest first
var _faces_t := 0.0
var _me_t := 0.0
var _shown := PackedFloat32Array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
var _heat := 37.0
var _well := 0.0
var _was := PackedFloat32Array()  # the needs a little while ago
var _was_t := 0.0
var _trend := PackedFloat32Array([0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
var _bars := Vector3.ZERO  # health, blood and breath, as the gauges show them
var _belt := PackedFloat32Array([0, 0, 0, 0, 0, 0, 0, 0, 0])
var _belt_moves := false
var _load := 0  # what is on the belt, as a number that is another one when any of it changes
var _slot := 0
var _drawn := false  # is there a weapon in the hand, and up?
var _town := ""
var _town_t := 0.0
var _ward := ""
var _ward_t := 0.0
var _street := ""
var _street_t := 0.0
var _turning := 0.0  # how long one has been on a street that is not the one last named
var _hurt := 0.0
var _clock := 0.0
var _quiet := 0.0  # 1 while a window has the page
var _away := 0.0  # 1 while it has all of it, and the consoles have gone too
var _alone := 0.0  # 1 while only the left one stays
var _open := 1.0  # how far the window over the left console is up
var _made := 0.0  # 1 in creative mode
var _banner := -1.0  # seconds since creative mode began
var _seen := Rect2()  # what is looked at, as it lies on the page
var _seen_t := 0.0
var _seen_of := {}  # what `aim` said of it
var _says := []  # its name, a word more, and the keys for it


## A piece of the page with a canvas of its own, that stays as it was painted. `keep` is told
## everything that stands on it, and has it painted again if any of that is different; to move it
## about costs nothing.
class Pane:
	extends Node2D

	var spots := []  # what can be pressed on it: where, its name, what then, and a word about it
	var shows := []  # what stood on it when it was last painted
	var _paint: Callable


	func _init(paint: Callable) -> void:
		_paint = paint


	func _draw() -> void:
		spots.clear()
		_paint.call(self)


	func keep(on: Array) -> void:
		if on != shows:
			shows = on
			queue_redraw()


	func forget() -> void:
		shows = []
		queue_redraw()


	func spot(id: String, r: Rect2, fn: Callable, tip := "") -> void:
		spots.append([r, id, fn, tip])


	## Hang it so far from where it was painted, on whole pixels.
	func hang(p: Vector2) -> void:
		p = (p * UI.k).round() / UI.k
		if p != position:
			position = p


	func fade(a: float) -> void:
		visible = a > 0.004
		if a != modulate.a:
			modulate.a = a


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	arms.hud = self
	arms.glass = _pane(arms.paint_glass)
	_veil = _pane(_paint_veil)
	add_child(_heads)
	_middle = _pane(_paint_middle)
	arms.works = _pane(arms.paint_works)
	_sign = _pane(_paint_sign)
	_part = _pane(_paint_part)
	_lane = _pane(_paint_lane)
	_strip = _pane(_paint_strip)
	_roof = _pane(_paint_roof)
	_dial = glass(_roof)
	_sweep = _pane(_paint_sweep, _dial)
	_tape = _pane(_paint_tape, _dial)
	_needle = _pane(_paint_needle, _dial)
	_marks = _pane(_paint_marks, _dial)
	_degrees = _pane(_paint_degrees, _roof)
	add_child(mini)
	_panes.append_array(mini.panes)
	# (the window lies behind the console, or it would throw its shadow on it)
	_vitals = _pane(_paint_vitals)
	_tube = glass(_vitals)
	_beam = _pane(_paint_beam, _tube)
	_left = _pane(_paint_left)
	_belts = _pane(_paint_belts)
	arms.plate = _pane(arms.paint_plate)
	_right = _pane(_paint_right)
	_lamps = [_pane(_paint_lamp.bind(64.0), _left), _pane(_paint_lamp.bind(58.2), _right), _pane(_paint_ember, _vitals)]
	_chips = _pane(notes.paint_chips)
	_said = _pane(notes.paint_said)
	arms.leaf = _pane(arms.paint_leaf)
	_piece = _pane(_paint_piece)
	for c: Pane in jar.panes:
		_panes.append(c)
		add_child(c)
	# what is written over everything, windows too
	_rows = _pane(notes.paint_rows)
	_rows.z_index = 10
	_hint = _pane(_paint_hint)
	_hint.z_index = 11


func _pane(paint: Callable, on: Node = self) -> Pane:
	var c := Pane.new(paint)
	_panes.append(c)
	on.add_child(c)
	return c


## An opening: whatever is hung in it ends at its edges.
static func glass(on: Node) -> Control:
	var c := Control.new()
	c.clip_contents = true
	c.mouse_filter = Control.MOUSE_FILTER_IGNORE
	on.add_child(c)
	return c


func _ready() -> void:
	jar.world = world
	mini.world = world
	mini.game = game
	mini.opens = _window.bind("map")
	add_child(jar)
	Prefs.changed.connect(_renew)


## Something was chosen anew: any of it may look different now.
func _renew() -> void:
	_stale = true


## A line at the upper left. `kind` is one of `Notes.KINDS`; `icon` another picture than its own.
func toast(s: String, kind := "word", icon := "") -> void:
	notes.add(s, kind, icon)


func said(e: Dictionary) -> void:
	var host: int = world.host()
	if host > 0 and e["who"] == host:
		# (nobody sees what hangs over the head they look out of. It stands at the foot of the page: `eyes.gd`)
		return
	for i in range(_bubbles.size() - 1, -1, -1):
		if _bubbles[i]["who"] == e["who"] or _bubbles.size() > 13 and i == 0:
			_bubbles[i]["pane"].queue_free()
			_bubbles.remove_at(i)
	var l := {"who": e["who"], "text": e["text"], "secs": e["secs"], "t": 0.0, "at": e["at"], "loud": e["loud"], "px": 0, "up": -1.0}
	l["pane"] = Pane.new(_paint_bubble.bind(l))
	l["pane"].visible = false
	_heads.add_child(l["pane"])
	# (whoever speaks later hangs higher, and the thread from there runs behind the others)
	_heads.move_child(l["pane"], 0)
	_bubbles.append(l)
	if host > 0:
		return
	# written out is what is said to one, or close enough by to be overheard
	var near: float = e["at"].distance_to(world.player_spot() + Vector3(0, 1.6, 0)) if e["at"] != Vector3.ZERO else INF
	if Prefs.v["subtitles"] and (e["to"] == 1 or near < 8.0 * maxf(e["loud"], 0.6)):
		var name: String = e["name"]
		notes.hear(name if name != "" else "Somebody", e["text"], 1 if e["to"] == 1 else 0)


## Somebody has been struck in the middle of it: what they were saying stays as far as it had got, and is soon gone.
func broken_off(who: int) -> void:
	for l: Dictionary in _bubbles:
		var n := _so_far(l)
		if l["who"] == who and n > 0 and n < l["long"]:
			var so := String(l["text"]).left(n).rstrip(" ,;:")
			l["text"] = so if so.right(1) in [".", "!", "?"] else so + "-"
			l["secs"] = 1.0
			l["t"] = 0.8
			_fold(l)


## So many letters of it have been said by now.
static func _so_far(l: Dictionary) -> int:
	return int(l.get("long", 0) * clampf(l["t"] / maxf(l["secs"] * 0.7, 0.3), 0.0, 1.0))


func hurt(v: float) -> void:
	_hurt = minf(_hurt + v, 1.0)


func _process(dt: float) -> void:
	# (while one world is being put away and the next is not there yet, there is nobody to look out for)
	if not is_instance_valid(world) or world.is_queued_for_deletion():
		return
	_clock += dt
	_me_t -= dt
	if _me_t <= 0.0 or me.is_empty():
		# (while the world is in the middle of a step it says nothing: then it is asked again at once)
		var now: Dictionary = world.me()
		if not now.is_empty():
			me = now
			_me_t = 0.09
			_load = (me["belt"] as Array).hash()
			notes.state(_state(), 430.0)
	notes.step(dt)
	var s: Screen = game.screen
	_quiet = move_toward(_quiet, 1.0 if s != null and s.keeps != "all" else 0.0, dt * 6.0)
	_away = move_toward(_away, 1.0 if s != null and s.keeps == "" else 0.0, dt * 6.0)
	_alone = move_toward(_alone, 1.0 if _above() else 0.0, dt * 6.0)
	_hurt = move_toward(_hurt, 0.0, dt * 0.8)
	_town_t = maxf(_town_t - dt, 0.0)
	_ward_t = maxf(_ward_t - dt, 0.0)
	_street_t = maxf(_street_t - dt, 0.0)
	if me.is_empty():
		return
	_follow(dt)
	_notice(dt)
	arms.step(dt)
	jar.step(dt, me["creative"])
	mini.step(dt, Prefs.v["minimap"] and _quiet < 1.0)
	_look(dt)
	_mouse = get_local_mouse_position() if Input.mouse_mode == Input.MOUSE_MODE_VISIBLE else Vector2(-1, -1)
	_point()
	_settle()
	_arrange()
	_over_heads(dt)


## Needles do not jump.
func _follow(dt: float) -> void:
	var v: PackedFloat32Array = me["needs"]
	var k := 1.0 - exp(-dt * 4.0)
	var sum := 0.0
	for i in 10:
		_shown[i] = lerpf(_shown[i], v[i], k)
		sum += _shown[i]
	_heat = lerpf(_heat, me["heat"], k)
	_bars = _bars.lerp(Vector3(me["health"], clampf((me["blood"] - 0.35) / 0.65, 0.0, 1.0), me["wind"]), 1.0 - exp(-dt * 7.0))
	_well = clampf(sum * 0.1, 0.0, 1.0) * lerpf(0.35, 1.0, _bars.x)
	# which way each is going, over the last few seconds
	_was_t += dt
	if _was.is_empty() or _was_t > 3.0:
		for i in _was.size():
			_trend[i] = (v[i] - _was[i]) / _was_t
		_was = v.duplicate()
		_was_t = 0.0
	_slot = me["slot"]
	_belt_moves = false
	for i in 9:
		var to := 1.0 if i == _slot else 0.0
		if _belt[i] != to:
			_belt[i] = lerpf(_belt[i], to, 1.0 - exp(-dt * 16.0)) if absf(_belt[i] - to) > 0.01 else to
			_belt_moves = true
	var up := arms.drawn()
	if up != _drawn:
		_drawn = up
		notes.state(_state(), 430.0)
	if me["town"] != _town:
		_town = me["town"]
		_town_t = 5.0
	if me["ward"] != _ward:
		_ward = me["ward"]
		_ward_t = 5.0 if _ward != "" else 0.0
	# a street is one's street once one has taken a few steps along it, not at every crossing
	_turning = _turning + dt if me["street"] != _street and me["street"] != "" else 0.0
	if _turning > 1.4:
		_street = me["street"]
		_street_t = 4.0
		_turning = 0.0
	var on: bool = me["creative"]
	if not on:
		_banner = -1.0
	elif _banner < 0.0:
		_banner = 0.0
	else:
		_banner += dt
	_made = move_toward(_made, 1.0 if on else 0.0, dt * 4.0)
	_open = move_toward(_open, 1.0 if Prefs.v["vitals"] and not on and _quiet == 0.0 else 0.0, dt * 6.0)


## Whose face can be seen.
func _notice(dt: float) -> void:
	_faces_t -= dt
	if _faces_t <= 0.0:
		_faces_t = 0.22
		for t: Dictionary in _tags.values():
			t["on"] = false
		if Prefs.v["names"] and _quiet < 0.5:
			# (they come the nearest first, and in a crowd that is as many as anybody can read)
			for f: Dictionary in world.faces(17.0).slice(0, 16):
				var id: int = f["id"]
				if not _tags.has(id):
					var fresh := {"id": id, "a": 0.0, "up": -1.0, "far": 0.0, "of": []}
					fresh["pane"] = Pane.new(_paint_tag.bind(fresh))
					fresh["pane"].visible = false
					_heads.add_child(fresh["pane"])
					_tags[id] = fresh
					_order.append(fresh)
				var t: Dictionary = _tags[id]
				t["on"] = true
				var of := [f["name"], f["doing"], roundi(f["health"] * 50.0), f["foe"], f["known"]]
				if t["of"] != of:
					t["of"] = of
					t["name"] = Screen.sentence(f["name"])
					t["doing"] = f["doing"]
					t["health"] = f["health"]
					t["tone"] = UI.RED.lightened(0.15) if f["foe"] else (Color("2fdcaa") if f["known"] else Color("8fd8c4"))
					t["px"] = 0
	for i in range(_order.size() - 1, -1, -1):
		var t: Dictionary = _order[i]
		t["a"] = move_toward(t["a"], 1.0 if t["on"] else 0.0, dt * 4.0)
		if t["a"] <= 0.0 and not t["on"]:
			t["pane"].queue_free()
			_tags.erase(t["id"])
			_order.remove_at(i)


## Is this shown with corners of light round it? Then nothing else goes round it.
static func framed(a: Dictionary) -> bool:
	return a.has("box") and a.get("name", "") != "" and (a["kind"] != "block" or a.get("piece", false) or a["verbs"].size() > 0)


## Follow what is under the crosshair with a frame round it.
func _look(dt: float) -> void:
	var cam := get_viewport().get_camera_3d()
	var on := cam != null and framed(aim) and not scoped
	_seen_t = move_toward(_seen_t, 1.0 if on else 0.0, dt * 9.0)
	if not on:
		return
	if not is_same(aim, _seen_of):
		_seen_of = aim
		_read(aim)
	var b: AABB = aim["box"]
	var lo := Vector2.INF
	var hi := -Vector2.INF
	var s: Vector2 = size / get_viewport().get_visible_rect().size
	# (what lies askew has corners of its own)
	var own: PackedVector3Array = aim.get("corners", PackedVector3Array())
	for i in 8:
		var p := b.get_endpoint(i) if own.is_empty() else own[i]
		if cam.is_position_behind(p):
			return
		var q := cam.unproject_position(p) * s
		lo = lo.min(q)
		hi = hi.max(q)
	var r := Rect2(lo, hi - lo).grow(7.0).intersection(Rect2(Vector2(20, 20), size - Vector2(40, 40)))
	if r.size.x < 1.0 or r.size.y < 1.0:
		return
	# it jumps to a new thing, and then keeps up with it
	var k := 1.0 - exp(-dt * (30.0 if _seen_t > 0.9 else 14.0))
	_seen = r.grow(26.0) if _seen_t < 0.12 else Rect2(_seen.position.lerp(r.position, k), _seen.size.lerp(r.size, k))


## What the strip under the compass says of it: its name, a word more, and the keys for what can
## be done with it.
func _read(a: Dictionary) -> void:
	var keys := []
	if a["kind"] == "person":
		if a.get("dist", 0.0) < 3.4:
			keys = [Prefs.hint("use"), "talk"]
			if a.get("works", false) and a.get("lift", false) and a.get("hand", "") != "" and not me["belt"][_slot] is Dictionary:
				# (whoever hangs in a scrap works, or rides through it in a cup)
				keys += [Prefs.hint("alt"), a["hand"].to_lower(), Prefs.hint("other"), "what it is made of"]
			elif a.get("droid", false):
				# (the right button does the same, for a hand with nothing in it)
				keys += [Prefs.hint("other") if me["belt"][_slot] is Dictionary else Prefs.hint("alt"), "what it is made of"]
	else:
		var verbs: PackedStringArray = a["verbs"]
		# (a thing has three uses at most: the third wants the key for the second, and Shift)
		for i in mini(verbs.size(), 3):
			keys.append([Prefs.hint("use"), Prefs.hint("other"), "Shift " + Prefs.hint("other")][i])
			keys.append(verbs[i].to_lower())
	# (what the right button does with whatever is in the hand is said over the belt; with nothing in it, it is said here. Nothing is said
	# twice: an arm that lies there is picked up with one key or the other, and kicked with one or the other)
	var does: PackedStringArray = a["verbs"] if a["kind"] != "person" else PackedStringArray()
	if a.get("lift", false) and a.get("hand", "") != "" and not me["belt"][_slot] is Dictionary and not does.has("Pick up") and not (a["kind"] == "person" and a.get("works", false)):
		keys += ["Shift " + Prefs.hint("alt") if a["kind"] == "person" else Prefs.hint("alt"), a["hand"].to_lower()]
	# (and with a weapon's place chosen on the belt the button belongs to the weapon: `_hands` in `player.gd`)
	var held = me["belt"][_slot]
	if a.get("kick", false) and not (held is Dictionary and held.get("kind", "") == "weapon") and not does.has("Kick it"):
		keys += [Prefs.hint("attack"), "kick it"]
	_says = [Screen.sentence(a["name"]) if a["kind"] == "person" else UI.titled(a["name"]), a["sub"], keys]


## Where the lines on the left begin. The overseer has tools standing there.
func _log() -> Vector2:
	return game.screen.log_at() if game.busy() and game.screen.has_method("log_at") else Vector2(8, 8)


## Is one looking down on it all?
func _above() -> bool:
	return game.busy() and String(game.screen.name) == "admin"


static func _ease(t: float) -> float:
	return t * t * (3.0 - 2.0 * t)


# ------------------------------------------------------------- the page

## Another page, a finer one, another window or another choice in the settings: then all of it is
## painted anew.
func _settle() -> void:
	UI.tune(self)
	var at: int = game.screen.get_instance_id() if game.screen else 0
	if size == _page and UI.k == _grain and at == _window_was and not _stale and not UI._plates.is_empty():
		return
	_page = size
	_grain = UI.k
	_window_was = at
	_stale = false
	for c in _panes:
		c.forget()
	for t: Dictionary in _order + _bubbles:
		t["px"] = 0
	notes.forget()
	var d := UI.snap(Rect2(_hook() + DIAL.position, DIAL.size))
	_dial.position = d.position
	_dial.size = d.size
	d = UI.snap(Rect2(Vector2(6.0, size.y - 340.0) + FACE.position, FACE.size))
	_tube.position = d.position
	_tube.size = d.size
	_lamps[0].hang(Vector2(8.0 + 417.0, size.y - LOW))
	_lamps[1].hang(Vector2(size.x - 7.7 - SIDE.x + 70.2, size.y - LOW))
	_lamps[2].hang(Vector2(6.0, size.y - 340.0))


## (Where the roof hangs: its left end, on a whole pixel.)
func _hook() -> Vector2:
	return Vector2(roundf((size.x - ROOF.x) * 0.5 * UI.k) / UI.k, 0.0)


## What stands on each piece just now, and where it hangs. What is at the edges goes off them when
## a window wants the page.
func _arrange() -> void:
	var above := _above()
	var gone := _ease(_quiet)
	_veil.fade(gone if not above and _away < 1.0 else 0.0)
	_middle.visible = not scoped and _quiet < 0.1
	if _middle.visible:
		var box := UI.snap(_seen) if _seen_t > 0.02 else Rect2()
		_middle.keep([roundi(spread * 7.0 * UI.k), aim.get("kind", "") == "person", hold.get("raised", false), roundi(dig * 66.0), mode, box, roundi(_seen_t * 24.0), arms.aim_now()])
	arms.arrange(gone)
	_lay_open(gone)
	var there := gone < 1.0
	_roof.visible = there
	_strip.fade(_seen_t if there else 0.0)
	mini.visible = there
	if there:
		var up := -gone * 90.0
		_roof.hang(Vector2(0, up))
		var h: Dictionary = mini.here
		_roof.keep([me["time"], me["date"], roundi(me["hour"] * 8.0), h.get("sky", ""), h.get("weather", ""), roundi(h.get("temp", 0.0)), roundi(h.get("wind", 0.0))])
		_turn()
		_strip.hang(Vector2(0, up - (1.0 - _seen_t) * 8.0))
		_strip.keep(_says)
		mini.position = Vector2(roundf((size.x - 8.0 - Mini.SIZE.x + gone * 260.0) * UI.k) / UI.k, 8.0)
		mini.arrange(Prefs.v["minimap"], -compass, _clock, me["creative"])
	_welcome(1.0 - gone)
	var off := _away * _away * 170.0
	var side := maxf(off, _alone * _alone * 170.0)
	var up2 := _ease(_open)
	_vitals.fade(up2)
	if up2 > 0.0:
		_vitals.hang(Vector2(0, (1.0 - up2) * 60.0 + gone * 200.0))
		_vitals.keep(_body())
		_lamps[2].modulate.a = 0.25 + 0.25 * sin(_clock * 1.7)
		var s := fposmod(_clock * 0.21, 1.7)
		_beam.visible = s < 1.0
		_beam.hang(Vector2(0, FACE.size.y * s))
	_left.visible = off < 170.0
	if _left.visible:
		_left.hang(Vector2(0, off))
		var low := minf(_bars.x, minf(_bars.y, _bars.z)) < 0.25 and _made < 0.5
		_left.keep([roundi(_bars.x * 344.0), roundi(_bars.y * 344.0), roundi(_bars.z * 344.0), roundi(_made * 16.0), roundi(_hurt * 8.0), roundi(_well * 104.0), roundi(me["coins"] * 100.0), above, me["creative"], _touch(_left), breath(8.0) if low else 0])
		var b := 0.94 + 0.06 * sin(_clock * 1.9)
		_lamps[0].modulate = Color(b, b, b)
	_belts.visible = side < 170.0
	_right.visible = side < 170.0
	if side < 170.0:
		_belts.hang(Vector2(0, side))
		_belts.keep([_load, _slot, _clock if _belt_moves else 0.0, _touch(_belts), _good_for(), ArmsCard.wet()])
		_right.hang(Vector2(0, side))
		_right.keep([_load, _slot, _drawn, arms.hand_now(), me["form"], me["creative"], _touch(_right)])
		var b := 0.94 + 0.06 * sin(_clock * 1.9 + 2.0)
		_lamps[1].modulate = Color(b, b, b)
	# what is said, between the lines above it and the plates below
	var log_ := _log()
	_rows.hang(log_)
	_rows.keep(notes.rows_now())
	var talk := there or above
	_chips.visible = talk
	_said.visible = talk
	if talk:
		var foot := size.y - LOW - 12.0 - up2 * 221.5
		_chips.hang(Vector2(log_.x - 1.0, foot))
		_chips.keep(notes.chips_now())
		# (while one types, there is a line to do it on under what the others say)
		var typing: bool = game.busy() and String(game.screen.name) == "say"
		var top := foot - notes.tall
		line_at = Vector2(log_.x, top - 32.0)
		top -= 36.0 if typing else 8.0
		_said.hang(Vector2(log_.x - 1.0, top))
		_said.keep(notes.said_now(top - maxf(log_.y + notes.deep, 60.0) - 12.0, typing))
	jar.arrange(Vector2(size.x - 126.0 + gone * 160.0, size.y - 388.0), aim.get("kind", "") if there else "", there)
	_hint.visible = _tip != ""
	if _hint.visible:
		_hint.keep([_tip, _mouse, arms.hint_now(_over)])


## A piece of somebody that lies there, or hangs on a rack: whose it was, what it can do and what mending it would cost, beside it, as with
## a weapon.
func _lay_open(gone: float) -> void:
	var s = aim.get("item")
	var good := GoodCard.is_one(s)
	var a := _seen_t if gone < 0.1 and good or gone < 0.1 and DroidCard.is_part(s) and not s.get("somebody", false) and not DroidCard.about(s, world).is_empty() else 0.0
	_piece.fade(a)
	if _piece.visible:
		_piece.keep([s.get("look", 0), s.get("info", ""), ArmsCard.wet()] if good else [s["lump"], s["grade"], ArmsCard.wet()])
		_piece_high = GoodCard.card(null, Vector2.ZERO, s) if good else DroidCard.card(null, Vector2.ZERO, s, world)
		# (clear of a word of welcome above it, and of the belt below)
		_piece.hang(Vector2(size.x * 0.5 + 160.0 + 40.0 * (1.0 - a), clampf((size.y - _piece_high) * 0.5, 92.0, maxf(size.y - _piece_high - 130.0, 92.0))))


func _paint_piece(c: Pane) -> void:
	var s = aim.get("item")
	if DroidCard.is_part(s):
		DroidCard.card(c, Vector2.ZERO, s, world)
	elif GoodCard.is_one(s):
		GoodCard.card(c, Vector2.ZERO, s)


## How far something that throbs has got, in eight steps: for less than one of them nothing is
## painted.
func breath(speed: float) -> int:
	return roundi(4.0 + 4.0 * sin(_clock * speed))


# ------------------------------------------------------------- pressing things

## What there is to press at a point: the piece it is on, and what `spot` was told of it.
func _at(p: Vector2) -> Array:
	for i in range(_panes.size() - 1, -1, -1):
		var c := _panes[i]
		if c.spots.is_empty() or not c.is_visible_in_tree():
			continue
		var q := c.get_global_transform().affine_inverse() * p
		for j in range(c.spots.size() - 1, -1, -1):
			if c.spots[j][0].has_point(q):
				return [c, c.spots[j]]
	return []


func under(p: Vector2) -> String:
	var v := _at(p)
	return v[1][1] if v.size() > 0 else ""


## All there is to press just now, where it lies on the page.
var _spots: Array:
	get:
		var v := []
		for c in _panes:
			if c.is_visible_in_tree():
				for s: Array in c.spots:
					var r: Rect2 = s[0]
					v.append([c.get_global_transform() * r, s[1], s[2], s[3]])
		return v


## What the pointer is on, and a word about it.
func _point() -> void:
	_over = ""
	_over_on = null
	_tip = ""
	if _mouse.x < 0.0 or game.busy() and game.screen.over != "":
		return
	var v := _at(_mouse)
	if v.size() > 0:
		_over_on = v[0]
		_over = v[1][1]
		_tip = v[1][3]


## (What of a piece is under the pointer, or being pressed.)
func _touch(c: Pane) -> String:
	return "" if c != _over_on else (_over + "." if _down == _over else _over)


## The left button goes down here, or comes up. True if there was anything to press.
func press(p: Vector2, down := true) -> bool:
	var v := _at(p)
	var id: String = v[1][1] if v.size() > 0 else ""
	if down:
		_down = id
		return id != ""
	var was := _down
	_down = ""
	if id != "" and id == was and v[1][2].is_valid():
		game.sound("click", 0.5)
		v[1][2].call()
	return id != ""


## A key let into the console. Returns where it is, for whoever draws what is on it.
func _key(c: Pane, id: String, r: Rect2, fn: Callable, tip := "") -> Rect2:
	var q := Rect2(r.position + Vector2(0, 1.0 if _down == id else 0.0), r.size)
	UI.plate(c, "ckey_hot" if _over == id else "ckey", q)
	c.spot(id, r, fn, tip)
	return q


## Open a window, or shut it if it is the one that is open.
func _window(n: String, o := {}) -> void:
	var same: bool = game.busy() and String(game.screen.name) == n and (not o.has("page") or game.screen.get("page") == o["page"])
	game.shut_all()
	if not same:
		game.open(n, o)


# ------------------------------------------------------------- letters, light and shadow

## How large letters of that size are on this page: where it is coarse they are made a little
## larger, or nobody could read them.
static func px(n: int) -> int:
	return n if UI.k > 0.9 else (n + 1 if UI.k > 0.72 else n + 2)


static var _pictures := {}


## A picture worked out dot by dot, and kept: `tone` says the colour of each.
static func picture(key: String, w: int, h: int, tone: Callable) -> Texture2D:
	if not _pictures.has(key):
		if _pictures.size() > 400:
			_pictures.clear()
		var i := Image.create(w, h, false, Image.FORMAT_RGBA8)
		for y in h:
			for x in w:
				i.set_pixel(x, y, tone.call(x, y))
		_pictures[key] = ImageTexture.create_from_image(i)
	return _pictures[key]


## From one colour above to another below; or, `across`, from left to right.
static func ramp(c: CanvasItem, r: Rect2, a: Color, b: Color, across := false) -> void:
	r = UI.snap(r)
	var t := picture("%s %s %s" % [a.to_html(), b.to_html(), across], 2 if across else 1, 1 if across else 2, func(x: int, y: int) -> Color: return a if x + y == 0 else b)
	# (from the middle of the one dot to the middle of the other)
	c.draw_texture_rect_region(t, r, Rect2(0.5, 0.0, 1.0, 1.0) if across else Rect2(0.0, 0.5, 1.0, 1.0), Color.WHITE, false, false)


## What shines from the edges of a thing on whatever is round it, `far` across. Dark, and with
## `whole` under all of it as well, it is what the thing throws.
static func glow(c: CanvasItem, r: Rect2, col: Color, far := 6, whole := false) -> void:
	var n := far * 2 + 4
	var t := picture("glow %d" % far, n, n, func(x: int, y: int) -> Color:
		var d := Vector2(maxf(absf(x + 0.5 - n * 0.5) - 2.0, 0.0), maxf(absf(y + 0.5 - n * 0.5) - 2.0, 0.0)).length() / far
		return Color(1, 1, 1, pow(clampf(1.0 - d, 0.0, 1.0), 1.6)))
	RenderingServer.canvas_item_add_nine_patch(c.get_canvas_item(), r.grow(far), Rect2(0, 0, n, n), t.get_rid(), Vector2(far + 1, far + 1), Vector2(far + 1, far + 1), RenderingServer.NINE_PATCH_STRETCH, RenderingServer.NINE_PATCH_STRETCH, whole, col)


static func shade(c: CanvasItem, r: Rect2, far := 14, a := 0.62) -> void:
	glow(c, Rect2(r.position + Vector2(0.0, far * 0.36), r.size), Color(0, 0, 0, a), far, true)


## The lamp in the hump of a console, `half` to either side of its middle: a slot in the metal, a
## thread of light along it that is white where it is brightest, and what it sheds round it.
func _paint_lamp(c: Pane, half: float) -> void:
	const TALL := 21.0
	const LIGHT := [[0.0, Color("fffcca")], [0.19, Color("ffe9ac")], [0.34, Color("ffd589")], [0.50, Color("e3a858")], [0.66, Color("b5762f")], [0.78, Color("8c4f19")], [0.88, Color("6b3f1a")], [0.96, Color("4a3526")], [1.2, Color("3a3434")]]
	var h := roundi(TALL * UI.k)
	var wide := half + 8.0
	var t := picture("lamp %d %d" % [roundi(half), h], 72, h, func(ix: int, iy: int) -> Color:
		var x := absf((ix + 0.5) / 72.0 * 2.0 - 1.0) * wide
		var y := (iy + 0.5) / h * TALL
		var e := x / half
		# the metal of the lid, over what the plate has here
		var d := 1.0 - pow(1.0 - y / 23.0, 2.0)
		var col := Color("50525d").lerp(Color("2c2d33"), d)
		var a := clampf((half + 4.0 - x) * 0.4, 0.0, 1.0) * clampf((y - 4.6) * 1.2, 0.0, 1.0) * clampf((15.2 - y) * 1.2, 0.0, 1.0)
		# the slot
		var slot := clampf(y - 5.6, 0.0, 1.0) * clampf(12.6 - y, 0.0, 1.0) * clampf(half - 7.0 + (y - 6.0) * 1.7 - x, 0.0, 1.0)
		col = col.lerp(Color("2b2629"), slot * 0.95)
		a = maxf(a, slot)
		# what it sheds
		var far := absf(y - 10.6)
		var shed := 0.44 * exp(-pow(far / 6.2, 2.0)) * pow(maxf(1.0 - e * e, 0.0), 1.6)
		var b := shed + a * (1.0 - shed)
		col = col.lerp(Color(1.0, 0.60, 0.19), shed / maxf(b, 0.001))
		a = b
		# and the thread itself
		var i := 1
		while i < LIGHT.size() - 1 and e > LIGHT[i][0]:
			i += 1
		var tone: Color = LIGHT[i - 1][1].lerp(LIGHT[i][1], clampf((e - LIGHT[i - 1][0]) / (LIGHT[i][0] - LIGHT[i - 1][0]), 0.0, 1.0))
		var on := smoothstep(2.7, 0.9, far) * clampf((1.0 - e) * 14.0, 0.0, 1.0)
		b = on + a * (1.0 - on)
		col = col.lerp(tone, on / maxf(b, 0.001))
		return Color(col, b))
	c.draw_texture_rect(t, UI.snap(Rect2(-wide, 0.0, wide * 2.0, TALL)), false)


## (The lamp in the window's side burns a little brighter now and then.)
func _paint_ember(c: Pane) -> void:
	UI.aura(c, EMBER, Color("ff9a2a"))


## Light behind the glass of a broad gauge: hazy above, darker below and towards its right end,
## with a thread along the middle. Two dots wide: its left end and its right.
static func _light(tone: Color, h: int) -> Texture2D:
	return picture("gauge %s %d" % [tone.to_html(false), h], 2, h, func(x: int, y: int) -> Color:
		var base := Color(tone * (1.0 - 0.415 * x), 1.0)
		var t := (y + 0.5) / h
		if absf(y + 0.5 - h * 0.5) < maxf(UI.k * 0.4, 0.51):
			return Color(tone * 0.60, 1.0) if x == 0 else Color(base * 1.35 + Color(0.14, 0.14, 0.14), 1.0)
		if t < 0.5:
			return base.lerp(Color("cdd7d4"), 0.20 * (1.0 - t / 0.5) + 0.26 * exp(-t * 15.0))
		return Color(base * (0.94 - 0.18 * (t - 0.5) / 0.5), 1.0))


## A triangle with smooth edges.
static func tip(c: CanvasItem, a: Vector2, b: Vector2, d: Vector2, tone: Color) -> void:
	c.draw_colored_polygon([a, b, d], tone)
	c.draw_polyline([a, b, d, a], tone, 0.7, true)


## As large as it may be, or as small as it has to be to fit.
static func _fits(s: String, n: int, kind: String, wide: float) -> int:
	while n > 8 and UI.width(s, n, kind) > wide:
		n -= 1
	return n


# ------------------------------------------------------------- the console on the left

func _paint_left(c: Pane) -> void:
	if me.is_empty():
		return
	var p := Vector2(8.0, size.y - LOW)
	shade(c, Rect2(p + Vector2(4, 12), DESK - Vector2(8, 14)))
	UI.plate(c, "console", Rect2(p, DESK), 1.0)
	# whole, blood and breath
	var throb := breath(8.0) * 0.125
	for i in 3:
		var y := p.y + 28.0 + i * 24.0
		var x: float = _bars[i]
		var r := Rect2(p.x + 12.0, y, 172.0, 19.0)
		_gauge(c, r, x, GAUGES[i][0], GAUGES[i][1])
		if x < 0.25 and _made < 0.5:
			c.draw_rect(UI.snap(r), Color(UI.RED, 0.22 * throb))
		c.spot("gauge%d" % i, r, Callable(), GAUGES[i][2])
		var n := Rect2(p.x + 191.0, y - 1.0, 45.0, 21.0)
		UI.plate(c, "cell", n)
		if _made < 0.5:
			var ink := Color("35dcb0") if x > 0.5 else (UI.AMBER if x > 0.25 else UI.RED.lightened(0.2 * throb))
			if i == 0:
				ink = ink.lerp(Color("ff7a90"), _hurt)
			UI.lit(c, Vector2(n.get_center().x, n.end.y - 4.8), "%d" % roundi(x * 100.0), 13, ink, "head", 1)
	if _made > 0.0:
		UI.emboss(c, Vector2(p.x + 178.0, p.y + 66.4), "CREATIVE", 15, 2, -1.0, Color(Color("b6cbd7"), _made), "wide")
	# how one does, in a test tube
	var well := maxf(_well, _made)
	var open: bool = Prefs.v["vitals"]
	var tone := UI.mood(well)
	var k := _key(c, "vitals", Rect2(p.x + 243.5, p.y + 26.5, 53.0, 68.5), game.vitals, "Nothing runs down in creative mode" if _made > 0.5 else "%s what your body wants (%s)" % ["Hide" if open else "Show", Prefs.hint("vitals")])
	UI.emblem(c, k.get_center() + Vector2(0, -1.0), "tube", 38.0, 1.0, tone)
	var bar := UI.snap(Rect2(k.position + Vector2(13.2, k.size.y - 8.6), Vector2(26.6, 3.2)))
	c.draw_rect(bar, Color("04110d"))
	if open or _made > 0.5:
		glow(c, bar, Color(tone, 0.55), 6)
		c.draw_rect(UI.snap(Rect2(bar.position, Vector2(bar.size.x * well, bar.size.y))), tone)
	k = _key(c, "help", Rect2(p.x + 299.5, p.y + 26.5, 51.5, 33.0), _window.bind("help"), "What everything is, and every key (%s)" % Prefs.hint("help"))
	UI.emboss(c, k.get_center() + Vector2(-0.4, 8.2), "?", 19, 1, -1.0, Color("b9bfca"), "wide")
	k = _key(c, "map", Rect2(p.x + 299.5, p.y + 61.5, 51.5, 33.5), _window.bind("map"), "The map (%s)" % Prefs.hint("map"))
	UI.emboss(c, k.get_center() + Vector2(0.0, 5.8), "MAP", 12, 1, -1.0, Color("b9bfca"), "title")
	_purse(c, Rect2(p.x + 357.6, p.y + 26.5, 65.0, 68.0))
	# whose eyes one sees with, and by whose rules
	var above := _above()
	c.draw_rect(UI.snap(Rect2(p.x + 426.4, p.y + 27.0, 60.6, 68.4)), Color("0a0b0d"))
	_mode(c, 0, p, "LIVE", not above, func() -> void: game.shut_all(), "Your own eyes")
	_mode(c, 1, p, Prefs.hint("admin"), above, _window.bind("admin"), "The overseer's view: everything from above (%s)" % Prefs.hint("admin"))
	_mode(c, 2, p, Prefs.hint("creative"), me["creative"], func() -> void: game.creative(not me["creative"]), "Creative mode: nothing runs down, nothing harms you, you can fly, and people fit into capsules (%s)" % Prefs.hint("creative"))


## A broad gauge of the console: a bar of light behind glass, with a sign at its left end and a
## notch where the metal holds it. In creative mode there is nothing to read on it.
func _gauge(c: Pane, r: Rect2, v: float, tone: Color, sign_name: String) -> void:
	r = UI.snap(r)
	UI.plate(c, "cell", r.grow(1.0))
	var a := 1.0 - 0.78 * _made
	var w := roundf(r.size.x * clampf(v, 0.0, 1.0) * UI.k) / UI.k
	if w > 0.6:
		var t := _light(tone, roundi(r.size.y * UI.k))
		c.draw_texture_rect_region(t, Rect2(r.position, Vector2(w, r.size.y)), Rect2(0.5, 0.0, w / r.size.x, t.get_height()), Color(1, 1, 1, a), false, false)
		if v < 0.995:
			UI.hair(c, Rect2(r.position.x + w - 1.0, r.position.y, 1.0, r.size.y), Color(1, 1, 1, 0.55 * a))
	if _made > 0.0:
		c.draw_rect(Rect2(r.position, Vector2(18.0, r.size.y)), Color(tone, 0.13 * _made))
	if _made < 1.0:
		var x := r.position.x + r.size.x * 0.62
		var metal := Color(Color("25272c"), 1.0 - _made)
		c.draw_colored_polygon([Vector2(x - 13.8, r.end.y), Vector2(x - 9.6, r.end.y - 4.8), Vector2(x + 9.6, r.end.y - 4.8), Vector2(x + 13.8, r.end.y)], metal)
		c.draw_polyline([Vector2(x - 13.6, r.end.y - 0.3), Vector2(x - 9.6, r.end.y - 4.7), Vector2(x + 9.6, r.end.y - 4.7), Vector2(x + 13.6, r.end.y - 0.3)], metal, 0.8, true)
		var ink := Color(Color("000d0a") if w > 15.0 else tone.lightened(0.45), 0.95 * (1.0 - _made))
		if sign_name == "plus":
			# (a stouter one than is cut into keys)
			for q: Rect2 in [Rect2(-6.4, -2.1, 12.8, 4.2), Rect2(-2.1, -6.4, 4.2, 12.8)]:
				c.draw_rect(UI.snap(Rect2(r.position + Vector2(11.0, 9.6) + q.position, q.size)), ink)
		else:
			UI.icon(c, r.position + Vector2(11.0, 9.6), sign_name, 13.6, ink)


func _purse(c: Pane, r: Rect2) -> void:
	UI.plate(c, "cell", r, 1.0)
	c.draw_rect(UI.snap(r.grow_individual(-1, -1, -1, -1)), Color("191c20") if _over == "purse" else Color("111316"))
	var coins: float = me["coins"]
	UI.emblem(c, r.position + Vector2(32.5, 26.6), "jar%d" % (0 if coins < 1.0 else (1 if coins < 40.0 else (2 if coins < 250.0 else 3))), 31.0)
	var sum := ("¤%.2f" if coins < 10000.0 else "¤%.0f") % coins
	UI.text(c, r.position + Vector2(32.5, 57.6), sum, _fits(sum, px(11), "label", 60.0), Color("eba64c"), "label", 1)
	c.spot("purse", r, _window.bind("market"), "What you carry in coin. Prices and shares: %s" % Prefs.hint("market"))


## One of the three keys for how the world is looked at.
func _mode(c: Pane, i: int, p: Vector2, s: String, on: bool, fn: Callable, tip_: String) -> void:
	# they lie one above another, with a line of light under each
	var foot := p.y + 46.9 + i * 23.45
	var top := p.y + 28.2 if i == 0 else foot - 20.2
	var r := UI.snap(Rect2(p.x + 428.4, top, 57.2, foot - top))
	var id := "mode%d" % i
	var warm := _over == id
	if on:
		glow(c, r, Color(UI.GLOW, 0.34), 7)
		ramp(c, r, Color("5cf8cb"), Color("109a72"))
		UI.hair(c, Rect2(r.position, Vector2(r.size.x, 1.4)), Color("8ffbe0"))
	else:
		ramp(c, r, Color("0a4537") if warm else Color("00170f"), Color("06291f") if warm else Color("00140d"))
	UI.hair(c, Rect2(r.position.x - 1.2, foot, r.size.x + 2.6, 1.2), Color("808791"))
	UI.hair(c, Rect2(r.end.x, r.position.y, 1.0, r.size.y), Color("565b62"))
	var ink := Color("03402f") if on else (UI.GLOW if warm else Color("5b9682"))
	var at := Vector2(r.position.x + 12.2, (r.position.y + r.end.y) * 0.5 + 0.8)
	match i:
		0:
			_bust(c, at, ink, on)
		1:
			_eye(c, at + Vector2(0, 0.8), ink)
		2:
			UI.emblem(c, at + Vector2(0, 0.2), "cube", 14.0, 1.0 if on or warm else 0.62)
	UI.text(c, Vector2(r.position.x + 39.6, r.end.y - 5.6), s, px(10), ink, "label", 1, 34.0)
	c.spot(id, Rect2(r.position, Vector2(r.size.x, foot - r.position.y + 1.2)), fn, tip_)


## Somebody's head and shoulders, in a line.
func _bust(c: Pane, p: Vector2, ink: Color, on: bool) -> void:
	c.draw_polyline([p + Vector2(-2.0, -7.4), p + Vector2(2.0, -7.4), p + Vector2(3.6, -5.9), p + Vector2(3.6, -2.6), p + Vector2(2.0, -0.9), p + Vector2(-2.0, -0.9), p + Vector2(-3.6, -2.6), p + Vector2(-3.6, -5.9), p + Vector2(-2.0, -7.4)], ink, 1.1, true)
	c.draw_polyline([p + Vector2(-6.0, 6.2), p + Vector2(-6.0, 3.8), p + Vector2(-3.6, 1.4), p + Vector2(3.6, 1.4), p + Vector2(6.0, 3.8), p + Vector2(6.0, 6.2), p + Vector2(-6.0, 6.2)], ink, 1.1, true)
	UI.hair(c, Rect2(p + Vector2(-1.8, -5.0), Vector2(2.6, 1.0)), Color("d8fff4") if on else ink)


## An eye with its lashes, wide open.
func _eye(c: Pane, p: Vector2, ink: Color) -> void:
	c.draw_polyline([p + Vector2(-6.6, 0.0), p + Vector2(-3.4, -3.6), p + Vector2(3.4, -3.6), p + Vector2(6.6, 0.0), p + Vector2(3.4, 3.6), p + Vector2(-3.4, 3.6), p + Vector2(-6.6, 0.0)], ink, 1.1, true)
	c.draw_arc(p, 1.9, 0.0, TAU, 14, ink, 1.1, true)
	for v: Vector2 in [Vector2(-3.9, -5.6), Vector2(0.0, -6.4), Vector2(3.9, -5.6)]:
		c.draw_line(p + v, p + v * 1.17, ink, 1.1, true)


# ------------------------------------------------------------- the window above it

static func _word(v: float) -> String:
	for w: Array in [[0.86, "Thriving"], [0.72, "Doing well"], [0.58, "Getting by"], [0.44, "Worn down"], [0.28, "Struggling"]]:
		if v >= w[0]:
			return w[1]
	return "Failing"


## (What a card shows, from nought to one.)
func _level(i: int) -> float:
	var n: int = CARDS[i][2]
	return _shown[n] if n >= 0 else clampf(1.0 - maxf(absf(_heat - 37.0) - 0.4, 0.0) / 2.6, 0.0, 1.0)


## Which way a need is going: up by one, two or three marks, or down by one.
func _going(n: int, v: float) -> int:
	if n < 0:
		return 0
	var t := _trend[n]
	if t > 0.0008:
		return 1 + int(t > 0.004) + int(t > 0.012)
	return -1 if t < -0.0015 or t < -0.0002 and v < 0.5 else 0


## Everything that stands on the window.
func _body() -> Array:
	var v := [me["name"], roundi(_well * 458.0), roundi(_hurt * 16.0), roundi(_heat * 10.0), roundi(me["feels"]), portrait != null, _touch(_vitals)]
	var least := 1.0
	for i in 6:
		var x := _level(i)
		least = minf(least, x)
		v.append(roundi(x * 214.0))
		v.append(_going(CARDS[i][2], x))
	v.append(breath(6.0) if least < 0.15 else 0)
	return v


func _paint_vitals(c: Pane) -> void:
	if me.is_empty():
		return
	var p := Vector2(6.0, size.y - 340.0)
	var r := Rect2(p, VITALS)
	UI.window(c, r, "Vitals", "", "lamp", 0.84)
	# (no light gets down to the foot of the glass)
	c.draw_rect(UI.snap(Rect2(p.x + 12.0, r.end.y - 11.0, r.size.x - 22.0, 2.0)), Color("0b0c0f"))
	var x := Rect2(r.end.x - 49.0, r.position.y + 10.0, 37.5, 36.0)
	UI.shut(c, x, _over == "shut", _down == "shut")
	c.spot("shut", x, func() -> void: Prefs.put("vitals", false), "Put it away. The test tube brings it back (%s)" % Prefs.hint("vitals"))
	# oneself
	var f := UI.snap(Rect2(p + FACE.position, FACE.size))
	_face(c, f)
	# whatever is most pressing
	var least := 1.0
	var what := ""
	for i in 6:
		var v := _level(i)
		if v < least:
			least = v
			what = CARDS[i][0]
	if least < 0.35:
		var b := UI.snap(Rect2(f.end.x - 30.0, f.position.y + 3.0, 26.0, 27.0))
		c.draw_rect(b, Color("0a1e38"))
		UI.hair(c, Rect2(b.position, Vector2(b.size.x, 1.5)), Color("9ccdf0"))
		UI.emblem(c, b.get_center(), _sign_of(what, least), 20.0, 1.0 if least > 0.12 else 0.10 + 0.1125 * breath(6.0))
	var n := UI.snap(Rect2(f.position.x, f.end.y + 2.0, f.size.x, 18.0))
	c.draw_rect(n, UI.CARD)
	UI.text(c, Vector2(n.get_center().x, n.end.y - 5.4), me["name"], px(11), Color("43d6ac"), "label", 1, n.size.x - 8.0)
	# how one does on the whole
	var o := UI.snap(Rect2(p + Vector2(123, 21), Vector2(246, 41)))
	ramp(c, o, Color("00392b"), Color("004b38"))
	var tone := UI.mood(_well)
	var big := "%d" % roundi(_well * 100.0)
	UI.lit(c, o.position + Vector2(8.0, 24.2), big, 21, tone, "wide")
	UI.text(c, o.position + Vector2(7.4 + UI.width(big, 21, "wide"), 24.2), "%", 12, tone, "wide")
	UI.text(c, o.position + Vector2(236.6, 24.0), _word(_well), 14, Color("3bc9a2") if _well > 0.44 else tone, "label", 2)
	_level_bar(c, Rect2(o.position + Vector2(8.0, 31.0), Vector2(229.0, 4.0)), _well, tone)
	for i in 6:
		_card(c, i, Rect2(p + Vector2(123.0 + (i % 2) * 125.0, 66.0 + (i / 2) * 49.0), Vector2(121, 45)))


static func _sign_of(what: String, v: float) -> String:
	return "energy%d" % clampi(ceili(v * 3.0 - 0.15), 0, 3) if what == "energy" else what


## Oneself on a small screen of one's own.
func _face(c: Pane, f: Rect2) -> void:
	ramp(c, f, Color("2e5f8a"), Color("16324e"))
	for i in 6:
		UI.hair(c, Rect2(f.position.x + 8.0 + i * 16.0, f.position.y, 1.0, f.size.y), Color(1, 1, 1, 0.035))
	if portrait:
		c.draw_texture_rect(portrait, f, false)
	if _hurt > 0.0:
		c.draw_rect(f, Color(UI.RED, _hurt * 0.45))
	# the lines of a picture tube
	var y := f.position.y + 1.0
	while y < f.end.y:
		UI.hair(c, Rect2(f.position.x, y, f.size.x, 1.0), Color(0.0, 0.04, 0.10, 0.20))
		y += 3.0
	UI.frame(c, f, Color(0.02, 0.07, 0.10, 0.9), 1.0)


## (What runs down it. `_arrange` moves it.)
func _paint_beam(c: Pane) -> void:
	ramp(c, Rect2(0.0, -22.0, FACE.size.x + 1.0, 22.0), Color(0.6, 0.9, 1.0, 0.0), Color(0.6, 0.9, 1.0, 0.09))


func _card(c: Pane, i: int, r: Rect2) -> void:
	var of: Array = CARDS[i]
	var warm: bool = of[2] < 0
	var v := _level(i)
	var bad := v < 0.15
	var low := v < 0.32
	UI.plate(c, "card_red" if bad else ("card_amber" if low else "card"), r)
	if bad:
		c.draw_rect(UI.snap(r.grow(-2.0)), Color(UI.RED, 0.0125 * breath(6.0)))
	var tone := Color("ffb6c4") if bad else (Color("ffd9a0") if low else UI.GLOW)
	var small := mini(px(11), 12)
	UI.emblem(c, r.position + Vector2(19.0, 21.7), _sign_of(of[0], v), 21.0)
	UI.text(c, r.position + Vector2(36.0, 16.0), of[1], small, Color("ff9db2") if bad else (Color("f0b46a") if low else Color("5fc6a7")), "label")
	var s := "%.1f" % _heat if warm else "%d" % roundi(v * 100.0)
	UI.lit(c, r.position + Vector2(36.0, 32.0), s, 15, tone, "head")
	UI.text(c, r.position + Vector2(36.6 + UI.width(s, 15, "head"), 32.0), "°" if warm else "%", small, Color(tone, 0.72), "label")
	_level_bar(c, Rect2(r.position + Vector2(7.0, 36.0), Vector2(107.0, 4.6)), v, UI.RED if bad else UI.mood(v), Color("2a020c") if bad else Color("00251c"))
	# which way it is going
	var way := _going(of[2], v)
	var at := r.position + Vector2(r.size.x - 12.0, 12.2)
	for j in way:
		var q := at - Vector2(j * 6.3, 0)
		tip(c, q + Vector2(-2.0, 1.8), q + Vector2(0, -1.9), q + Vector2(2.0, 1.8), Color("dff8f0"))
	if way < 0:
		tip(c, at + Vector2(-2.1, -1.8), at + Vector2(2.1, -1.8), at + Vector2(0, 1.8), Color("ff6a80"))
	c.spot("need" + String(of[0]), r, Callable(), "Feels like %d°. %s" % [roundi(me["feels"]), Screen.sentence(of[3])] if warm else "%s: %s" % [String(of[1]).capitalize(), of[3]])


## A thin bar of light.
func _level_bar(c: Pane, r: Rect2, v: float, tone: Color, dark := Color("00251c")) -> void:
	r = UI.snap(r)
	c.draw_rect(r, dark)
	v = clampf(v, 0.0, 1.0)
	if v < 0.005:
		return
	var q := UI.snap(Rect2(r.position, Vector2(r.size.x * v, r.size.y)))
	glow(c, q, Color(tone, 0.24), 6)
	ramp(c, q, tone.lightened(0.24), tone.darkened(0.26))


# ------------------------------------------------------------- the belt

func _paint_belts(c: Pane) -> void:
	if me.is_empty():
		return
	var p := (Vector2((size.x - BELT.x) * 0.5, size.y - 80.6) * UI.k).round() / UI.k
	shade(c, Rect2(p + Vector2(3, 8), BELT - Vector2(6, 11)))
	UI.plate(c, "belt", Rect2(p, BELT))
	var v: Array = me["belt"]
	for i in 9:
		if i != _slot:
			_place(c, i, p, v[i])
	# (last, so that its light lies on the others)
	_place(c, _slot, p, v[_slot])
	_keys(c, Vector2(size.x * 0.5, p.y - 24.0), _good_for(), 13)


## What can be done with what is in the hand, just here, as keys and words.
func _good_for() -> Array:
	if not game.player.ride.is_empty():
		# (on wheels it is the wheels that matter: what the keys are, for a while)
		if game.player._ways <= 0.0 or _quiet >= 0.1:
			return []
		var v := [[Prefs.hint("use"), "get off"], [Prefs.hint("chase"), "look on from behind" if game.player.third == 0 else "back into the seat"]]
		return v + [[Prefs.hint("jump"), "brake"], [Prefs.hint("lantern"), "lantern"], [Prefs.hint("bell"), "bell"]] if game.player.ride.get("seat", 1) == 0 else v
	var it = me["belt"][_slot]
	if not it is Dictionary or dig >= 0.0 or _quiet >= 0.1:
		return []
	if it.has("tone"):
		return arms.keys(it)
	if it.has("part"):
		return _of_somebody(it)
	if it.has("good") and aim.get("hand", "") == "":
		var v := [[Prefs.hint("alt"), it["use"]]] if it.get("use", "") != "" else []
		if int(it.get("who", 0)) > 0 and aim.get("kind", "none") != "person" and aim.get("verbs", PackedStringArray()).is_empty():
			v.append([Prefs.hint("use"), "talk to it"])
		return v
	if it["name"] != "NPC collar":
		return [[Prefs.hint("alt"), aim["hand"]]] if aim.get("hand", "") != "" else []
	if me["chain"] != "":
		return [[Prefs.hint("attack"), "jerk it; hold to haul"], [Prefs.hint("alt"), "take the collar off"], [Prefs.hint("drop"), "let go of the end"]]
	if it["locked"]:
		return [[Prefs.hint("drop"), "pick up the end of the chain"]]
	return [[Prefs.hint("alt"), "close it round their neck"]] if aim.get("kind", "") == "person" else []


## With a piece of somebody in the hand, or with somebody: down, into something, or onto whoever lacks it. Whoever it is can be talked to.
func _of_somebody(it: Dictionary) -> Array:
	var v := []
	if it["soul"] > 0:
		var other: bool = aim.get("kind", "") == "person" and aim.get("dist", 9.0) < 3.4
		var verbs: PackedStringArray = aim.get("verbs", PackedStringArray())
		if not other and verbs.is_empty():
			v.append([Prefs.hint("use"), "talk to %s" % it["name"].get_slice(" ", 0)])
		if not other and verbs.size() < 2:
			v.append([Prefs.hint("other"), "what it is made of"])
	if aim.get("hand", "") != "":
		v.append([Prefs.hint("alt"), aim["hand"].to_lower()])
	v.append([Prefs.hint("drop"), "throw it"])
	return v


## One place on the belt.
func _place(c: Pane, i: int, p: Vector2, s: Variant) -> void:
	var r := Rect2(p + Vector2(10.0 + i * 52.0, 14.0), Vector2(50, 50))
	var t := _belt[i]
	var on := i == _slot
	var id := "belt%d" % i
	if t > 0.02:
		glow(c, r, Color(Color("3fb4d8"), 0.42 * t), 9)
		UI.ramp(c, r, Color(Color("1b8376"), t), Color(Color("0b5a50"), t))
		UI.frame(c, r.grow(1.0), Color(Color("6f93a6"), t), 1.0)
		UI.frame(c, r, Color(Color("58a3b2"), t), 2.6)
		var e := r.end - Vector2(2.6, 2.6)
		c.draw_colored_polygon([e, e - Vector2(8.0, 0.0), e - Vector2(0.0, 8.0)], Color(Color("74d0ec"), t))
	elif _over == id:
		c.draw_rect(UI.snap(r), UI.CARD_LOW)
	if s is Dictionary:
		var gun: bool = s["room"] > 0
		var q := UI.snap(r.grow(-5.0))
		if gun and not on:
			ramp(c, q, Color("02160f"), Color("06452f"))
		var w := r.size.x * 0.84
		var icon := UI.pic(s, world, w)
		if s.has("tone"):
			ArmsCard.glow(c, r, s, icon == null)
		elif icon and s.has("part"):
			# (the light it lies in says how good it is, as with a weapon)
			UI.aura(c, r, s["hue"].darkened(0.30 if on else 0.55))
		elif icon:
			UI.aura(c, r, Color("2a9484") if on else Color("173f39"))
		if icon:
			c.draw_texture_rect(icon, Rect2(r.get_center() - Vector2(w, w) * 0.5, Vector2(w, w)), false)
		if gun:
			# how much is in it
			var full := clampf(float(s["load"]) / s["room"], 0.0, 1.0)
			var b := UI.snap(Rect2(q.position.x, q.end.y - 3.2, q.size.x * full, 3.2))
			if b.size.x > 0.5:
				var tone := Color("2fe79c") if full > 0.25 else UI.AMBER
				glow(c, b, Color(tone, 0.35), 5)
				c.draw_rect(b, tone)
		var n: int = s["load"] if gun else s["n"]
		if gun or n > 1:
			UI.over(c, r.end - Vector2(4.4, 4.8), str(n), 13, Color("e6f5ee"), "label", 2)
		elif s["max"] == 1 and s["q"] > 1:
			UI.wear(c, r, s["q"])
		if s.get("stolen", false):
			UI.icon(c, Vector2(r.end.x - 8.0, r.position.y + 9.0), "hand", 11.0, UI.RED)
	UI.text(c, r.position + Vector2(3.0, 11.2), str(i + 1), 11, Color("e6fbf4") if on else Color("2b8c70"), "label")
	c.spot(id, r, _pick.bind(i), UI.titled(s["name"]) if s is Dictionary else "")


## Pressing a place on the belt takes it in the hand; with a bag open it is a place like any other.
func _pick(i: int) -> void:
	if game.busy() and game.screen.belted(i):
		return
	world.belt(i)
	me["slot"] = i


# ------------------------------------------------------------- the console on the right

func _paint_right(c: Pane) -> void:
	if me.is_empty():
		return
	var p := UI.snap(Rect2(size.x - 7.7 - SIDE.x, size.y - LOW, 1, 1)).position
	shade(c, Rect2(p + Vector2(4, 12), SIDE - Vector2(8, 14)))
	UI.plate(c, "console", Rect2(p, SIDE), -1.0)
	for v: Array in [[0, "people", "pda", _window.bind("pages", {"page": "people"}), "Who you know, and what they say of you"], [1, "phone", "handset", _window.bind("pages", {"page": "phone"}), "The handset"], [2, "bag", "suit", _window.bind("bag"), "What you wear and carry, and what you can make"]]:
		var r := Rect2(p.x + 10.8 + v[0] * 59.0, p.y + 26.5, 55.0, 68.0)
		UI.plate(c, "cell", r, 1.0)
		var id := "side%d" % v[0]
		var warm := _over == id
		if warm:
			ramp(c, r.grow_individual(-1, -1, -2, -2), Color(UI.GLOW, 0.05), Color(UI.GLOW, 0.17))
		UI.emblem(c, r.position + Vector2(27.2, 34.6 + (1.0 if _down == id else 0.0)), v[2], 47.0 if warm else 45.0)
		# (in creative mode the first one's key belongs to the capsules)
		var key: String = "" if me["creative"] and v[1] == "people" else Prefs.hint(v[1])
		c.spot(id, r, v[3], v[4] if key == "" else "%s (%s)" % [v[4], key])
	_held(c, Rect2(p.x + 190.8, p.y + 26.5, 165.0, 68.0))


## The screen that says what is in one's hand.
func _held(c: Pane, r: Rect2) -> void:
	UI.plate(c, "cell", r)
	var it = me["belt"][_slot]
	if not it is Dictionary:
		UI.icon(c, r.position + Vector2(25.5, 27.5), "hand", 32.0, Color(UI.GLOW, 0.22))
		UI.text(c, r.position + Vector2(6.0, 60.4), "Empty hands", px(11), UI.DIM, "label")
		return
	var icon := UI.pic(it, world, 43.0)
	var arm: bool = it.has("tone")
	if arm:
		arms.held(c, r, it)
	if icon:
		var q := Rect2(r.position + Vector2(4.0, 5.5), Vector2(43, 43))
		UI.aura(c, q, Color("173f39") if not arm else it["tone"].darkened(0.42))
		c.draw_texture_rect(icon, q, false)
	var x := r.position.x + 54.0
	var base := r.position.y + 29.6
	var row := r.position.y + 45.2
	var big := ""
	var small := ""
	var tone := UI.GLOW
	if it["room"] > 0:
		var n := arms.left(it)
		big = str(n)
		small = "/%d +%d" % [it["room"], hold.get("spare", 0)]
		tone = UI.GLOW if n * 4 > it["room"] else (UI.AMBER if n > 0 else UI.RED)
		if hold.get("jammed", false):
			big = "JAM"
			small = ""
			tone = UI.RED
		if _drawn:
			UI.text(c, Vector2(x - 2.0, row), "DRAWN", mini(px(9), 10), Color("f0a43c"), "label", 0, 38.5)
		_reload(c, Rect2(r.position.x + 91.0, r.position.y + 32.6, 70.4, 17.4), n, it["room"])
	elif it["max"] > 1 or it["n"] > 1:
		big = str(it["n"])
		small = "held"
		if it["cut"]:
			# what shape it would go down in
			var form: String = me["form"]
			cap(c, Rect2(x + 1.0, row - 10.6, 16.0, 14.0), Prefs.hint("shape"), 10)
			UI.text(c, Vector2(x + 21.0, row), form, 11, UI.DIM if form == "block" else UI.TEXT, "label", 0, 86.0)
	elif it.has("part"):
		# five as it left the works, and nought when no socket will close on it
		big = str(it["grade"])
		small = "/5"
		tone = it["hue"]
		UI.text(c, Vector2(x, row), it["grade_name"], px(11), UI.AMBER if it["soul"] > 0 else UI.DIM, "label")
	else:
		# one of a kind: how sound it still is
		var q := clampi(it["q"], 1, 5)
		big = str(120 - 20 * q)
		small = "%"
		tone = UI.GRADES[q - 1]
		UI.text(c, Vector2(x, row), "round a neck" if it["locked"] else ["as good as new", "well kept", "worn", "in a bad way", "ruined"][q - 1], px(11), UI.AMBER if it["locked"] else UI.DIM, "label")
	UI.lit(c, Vector2(x, base), big, 22, tone, "head")
	var on := UI.width(big, 22, "head") + 3.6
	if small.begins_with("/") and UI.width(small, px(11), "label") > r.end.x - x - on - 3.0:
		# (a tank takes more than there is room to say: how full it is, the belt shows as well)
		small = small.get_slice(" ", 1)
	UI.text(c, Vector2(x + on, base), small, px(11), Color("57b69a"), "label", 0, r.end.x - x - on - 3.0)
	# (weapons are called all sorts of things, and at length)
	var called := UI.titled(it["name"])
	UI.text(c, r.position + Vector2(6.0, 60.4), called, px(11) if UI.width(called, px(11), "label") < r.size.x - 14.0 else px(9), Color("86d8bd") if not arm else it["tone"], "label", 0, r.size.x - 14.0)


func _reload(c: Pane, r: Rect2, n: int, room: int) -> void:
	r = UI.snap(r)
	var busy: bool = hold.get("loading", false)
	var stuck: bool = hold.get("jammed", false)
	var can: bool = hold.get("arm", false) and (stuck or n < room and hold.get("spare", 0) > 0) and not busy
	var warm := _over == "reload" and can
	c.draw_rect(r, Color("0fbf90") if can else Color("0d5b46"))
	c.draw_rect(r.grow(-1.0 / UI.k if UI.k > 1.0 else -1.0), Color("0b8565") if warm else (Color("06654d") if can else Color("06382b")))
	if busy:
		c.draw_rect(Rect2(r.position + Vector2(1, 1), Vector2((r.size.x - 2.0) * hold.get("done", 0.5), r.size.y - 2.0)), Color(UI.GLOW, 0.45))
	UI.text(c, Vector2(r.get_center().x, r.end.y - 5.2), "RELOAD" if not stuck else "CLEAR IT", px(9) if UI.k > 0.9 else 11, Color("8ff7da") if can or busy else Color("2f9d7d"), "head" if UI.k > 0.9 else "label", 1)
	var word := "Reload (%s)" % Prefs.hint("shape") if not stuck else "It has stuck: clear it (%s)" % Prefs.hint("shape")
	c.spot("reload", r, game.player.reload if can else Callable(), word if can else ("One moment" if busy else ("It is full" if n >= room else "Nothing left to put in it")))


# ------------------------------------------------------------- what hangs from above

func _paint_roof(c: Pane) -> void:
	if me.is_empty():
		return
	var p := _hook()
	shade(c, Rect2(p.x + 6.0, -30.0, ROOF.x - 12.0, 30.0 + ROOF.y - 14.0), 12, 0.42)
	UI.plate(c, "roof", Rect2(p, ROOF))
	# the hour, with the sun where it stands
	_dome(c, p + Vector2(29.5, 22.4))
	UI.lit(c, p + Vector2(51.6, 19.0), me["time"], 13, Color("36d9ac"), "head")
	var s: float = me["season"]
	UI.emblem(c, p + Vector2(56.6, 29.0), SEASONS[int(floor(s + 0.5)) % 4], 11.5)
	var day := _day(me["date"])
	UI.text(c, p + Vector2(66.4, 33.0), day, _fits(day, px(11), "text", 116.0), Color("72c2aa"), "text", 0, 116.0)
	c.spot("clock", Rect2(p + Vector2(10, 4), Vector2(173, 33)), Callable(), "%s, %s" % [me["time"], me["date"]])
	# the sky
	var h: Dictionary = mini.here
	if h.has("sky"):
		UI.text(c, p + Vector2(633.2, 18.0), Screen.sentence(h["weather"]), px(12), Color("45cda5"), "label", 2, 128.0)
		UI.text(c, p + Vector2(633.6, 32.8), "%d°C" % roundi(h["temp"]), px(11), Color("69bda3"), "text", 2)
		if h["wind"] > 8.0:
			UI.text(c, p + Vector2(598.0, 32.8), "wind %d m/s" % roundi(h["wind"]), px(11), UI.DIM, "text", 2)
		UI.emblem(c, p + Vector2(652.8, 21.0), h["sky"], 24.0)


## "Marketday, 1 Blossom of 612", without the day of the week and with the month in front.
static func _day(s: String) -> String:
	var v := s.get_slice(", ", 1).split(" ")
	return "%s %s, Year %s" % [v[1], v[0], v[3]] if v.size() == 4 else s


## Half a sky, and the sun or the moon on its way across it.
func _dome(c: Pane, p: Vector2) -> void:
	var h: float = me["hour"]
	var light := clampf(minf(h - 5.0, 20.0 - h) * 0.7, 0.0, 1.0)
	var day := h >= 6.0 and h < 18.0
	var at := (h - 6.0) / 12.0 if day else fposmod(h - 18.0, 24.0) / 12.0
	var sun := p + Vector2(-cos(at * PI) * 10.0, -sin(at * PI) * 8.2 - 1.6)
	var pts := PackedVector2Array()
	var tones := PackedColorArray()
	for i in 25:
		var a := PI - i * PI / 24.0
		var q := p + Vector2(cos(a) * 13.6, -sin(a) * 15.2)
		var near := clampf(1.0 - q.distance_to(sun) / 24.0, 0.0, 1.0)
		pts.append(q)
		tones.append(Color("0d2a44").lerp(Color("116a55"), light).lerp(Color("2f9c7d") if light > 0.5 else Color("3a6f9c"), near * 0.8))
	c.draw_polygon(pts, tones)
	c.draw_polyline_colors(pts, tones, 0.9, true)
	# the night comes up behind it
	c.draw_colored_polygon([p + Vector2(0.4, 0), p + Vector2(13.0, -4.6), p + Vector2(13.6, 0)], Color(0.0, 0.07, 0.06, 0.86))
	UI.aura(c, Rect2(sun - Vector2(7.5, 7.5), Vector2(15, 15)), Color(1.0, 0.86, 0.45) if day else Color(0.65, 0.80, 1.0))
	c.draw_circle(sun, 2.9, Color("ffe08a") if day else Color("dfeaf6"), true, -1, true)
	c.draw_polyline([p + Vector2(-14.0, 0.4), p + Vector2(-5.2, 0.4), p + Vector2(-3.4, -1.7), p + Vector2(-0.9, -1.7), p + Vector2(0.9, 0.4), p + Vector2(14.0, 0.4)], Color("35c79c"), 1.2, true)


## The compass: a long tape with the winds on it, two units to the degree, that is moved along
## behind its glass.
func _turn() -> void:
	var deg := fposmod(rad_to_deg(compass), 360.0)
	var half := DIAL.size.x * 0.5
	_tape.hang(Vector2(half - deg * 2.0, 0))
	# something keeps looking round
	var s := fposmod(_clock * 0.16, 1.9)
	_sweep.visible = s < 1.0
	_sweep.hang(Vector2(lerpf(DIAL.size.x + 2.0, -28.0, s), 0))
	_degrees.keep([roundi(deg) % 360])
	var spot: Vector3 = world.player_spot()
	var v := []
	for m: Dictionary in game.marks():
		var way: Vector3 = m["at"] - spot
		var d := wrapf(rad_to_deg(atan2(way.x, -way.z)) - deg, -180.0, 180.0) * 2.0
		if absf(d) < half - 8.0:
			v.append([roundf((half + d) * UI.k) / UI.k, m["icon"], m.get("tone", UI.GLOW)])
	_marks.keep(v)


func _paint_tape(c: Pane) -> void:
	# from a quarter of the way round before north to a quarter after it: what one sees is never
	# more than that
	var foot := DIAL.size.y - 0.2
	for i in range(-6, 31):
		var j := posmod(i, 24)
		var tall := 5.0 if j % 3 == 2 else 8.0
		UI.hair(c, Rect2(i * 30.0 - 0.4, foot - tall, 1.3, tall), Color("a34458") if j == 0 else Color("22987a"))
		if j % 3 == 0:
			var main := j % 6 == 0
			UI.text(c, Vector2(i * 30.0, 18.2 if main else 15.2), WINDS[j / 3], 13 if main else px(10), Color("cf5f76") if j == 0 else (Color("35cda0") if main else Color("4fa58a")), "head" if main else "label", 1)


func _paint_sweep(c: Pane) -> void:
	c.draw_rect(UI.snap(Rect2(3.0, 0.8, 24.0, DIAL.size.y - 1.4)), Color("00422f"))
	c.draw_rect(UI.snap(Rect2(0.0, 0.8, 3.6, DIAL.size.y - 1.4)), Color("35f0bb"))


## What lies which way.
func _paint_marks(c: Pane) -> void:
	for m: Array in c.shows:
		var q := Vector2(m[0], DIAL.size.y - 7.0)
		UI.icon(c, q, m[1], 13.0, Color(0, 0, 0, 0.9))
		UI.icon(c, q, m[1], 11.0, m[2])


## Straight ahead; and at both ends the tape goes off into the dark.
func _paint_needle(c: Pane) -> void:
	var half := DIAL.size.x * 0.5
	var t := picture("dusk", 16, 1, func(x: int, _y: int) -> Color: return Color(0.004, 0.012, 0.01, pow(1.0 - (x + 0.5) / 32.0, 4.0)))
	c.draw_texture_rect(t, Rect2(0, 0.6, half * 0.5, DIAL.size.y - 1.2), false)
	c.draw_texture_rect(t, Rect2(half * 2.0, 0.6, -half * 0.5, DIAL.size.y - 1.2), false)
	var foot := DIAL.size.y - 1.0
	UI.aura(c, Rect2(half - 9.5, foot - 12.0, 19.0, 16.0), Color("ff9f2a"))
	tip(c, Vector2(half - 4.8, foot + 0.6), Vector2(half, foot - 6.2), Vector2(half + 4.8, foot + 0.6), Color("ffb648"))


func _paint_degrees(c: Pane) -> void:
	var deg: int = c.shows[0] if c.shows.size() > 0 else 0
	UI.text(c, _hook() + Vector2(DIAL.get_center().x, DIAL.end.y + 12.2), "%s %d°" % [WINDS[roundi(deg / 45.0) % 8], deg], mini(px(12), 13), Color("3fc6a0"), "label", 1)


## What one is looking at, on a strip of glass under the compass: what it is, and the keys for
## what can be done with it.
func _paint_strip(c: Pane) -> void:
	if _says.is_empty():
		return
	var keys: Array = _says[2]
	var big := px(14)
	var small := px(12)
	var name := UI.fit(_says[0], big, "label", 340.0)
	var sub := UI.fit(_says[1], small, "label", 300.0)
	var w := 47.0 + UI.width(name, big, "label") + (UI.width(sub, small, "label") + 10.0 if sub != "" else 0.0) + 16.0
	for i in range(0, keys.size(), 2):
		w += maxf(UI.width(keys[i], 11, "label") + 11.0, 18.0) + UI.width(keys[i + 1], small, "label") + 20.0
	var r := UI.snap(Rect2(size.x * 0.5 - maxf(w, 329.0) * 0.5, 56.4, maxf(w, 329.0), 27.0))
	c.draw_rect(r.grow(1.0), Color(0.0, 0.03, 0.02, 0.62))
	ramp(c, r, Color(Color("004734"), 0.95), Color(Color("002b21"), 0.95))
	UI.hair(c, Rect2(r.position.x, r.end.y - 1.0, r.size.x, 1.0), Color("3a5a50"))
	var y := r.position.y + 13.2
	c.draw_polyline([Vector2(r.position.x + 11.0, y - 4.8), Vector2(r.position.x + 15.4, y), Vector2(r.position.x + 11.0, y + 4.8)], Color("3cebbd"), 2.4, true)
	var x := r.position.x + 26.0
	UI.lit(c, Vector2(x, r.position.y + 17.6), name, big, Color("2be2b2"), "label")
	x += UI.width(name, big, "label") + 10.0
	if sub != "":
		UI.text(c, Vector2(x, r.position.y + 17.4), sub, small, UI.DIM, "label")
	x = r.end.x - 14.6
	for i in range(keys.size() - 2, -1, -2):
		x -= UI.width(keys[i + 1], small, "label")
		UI.text(c, Vector2(x, r.position.y + 17.4), keys[i + 1], small, Color("66bfa8"), "label")
		var kw := maxf(UI.width(keys[i], 11, "label") + 11.0, 18.0)
		x -= kw + 6.0
		cap(c, Rect2(x, r.position.y + 4.8, kw, 17.0), keys[i], 11)
		x -= 14.0


# ------------------------------------------------------------- a word of welcome

## What fills the middle of the page for a moment: a town one comes to, a way of being.
func _welcome(clear: float) -> void:
	var a := 0.0
	if _banner >= 0.0:
		a = clampf(_banner * 4.0, 0.0, 1.0) * clampf((5.0 - _banner) * 0.9, 0.0, 1.0)
	elif _town_t > 0.0:
		a = clampf((5.0 - _town_t) * 1.5, 0.0, 1.0) * clampf(_town_t, 0.0, 1.0)
	_sign.fade(a * clear)
	if _sign.visible:
		_sign.keep([_town, _banner >= 0.0, 1.0 if _banner >= 0.0 else clampf((5.0 - _town_t) * 2.2, 0.0, 1.0)])
	# the quarter under it, and what one says of it; and the street
	var named := _town_t > 0.0 and _banner < 0.0
	var room := clear if _banner < 0.0 or _banner > 5.0 else 0.0
	var y := 160.0 if named else 126.0
	_part.fade(clampf((5.0 - _ward_t) * 1.5 - (0.5 if named else 0.0), 0.0, 1.0) * clampf(_ward_t, 0.0, 1.0) * room)
	if _part.visible:
		_part.hang(Vector2(0, y))
		_part.keep([_ward, me.get("ward_is", "")])
		y += 42.0
	_lane.fade(clampf((4.0 - _street_t) * 2.0, 0.0, 1.0) * clampf(_street_t, 0.0, 1.0) * room)
	if _lane.visible:
		_lane.hang(Vector2(0, y))
		_lane.keep([_street])


func _paint_part(c: Pane) -> void:
	UI.over(c, Vector2(size.x * 0.5, 0.0), _ward, 21, UI.ICE, "label", 1)
	UI.over(c, Vector2(size.x * 0.5, 20.0), me.get("ward_is", ""), 13, Color(UI.TEXT, 0.85), "text", 1)


func _paint_lane(c: Pane) -> void:
	UI.over(c, Vector2(size.x * 0.5, 0.0), _street, 15, Color(UI.AMBER, 0.95), "label", 1)


func _paint_sign(c: Pane) -> void:
	if _banner >= 0.0:
		var line := "Your needs are held full · build, fly, catch"
		var w := maxf(UI.width(line, 13) + 92.0, 312.0)
		var r := UI.snap(Rect2(size.x * 0.5 - w * 0.5, 192.0, w, 65.0))
		shade(c, r, 14, 0.40)
		ramp(c, r, Color(Color("004a3a"), 0.90), Color(Color("002f25"), 0.90))
		UI.frame(c, r, Color("1fa77f"), 1.0)
		UI.hair(c, Rect2(r.position, Vector2(r.size.x, 1.5)), Color("5ce8c2"))
		UI.emblem(c, r.position + Vector2(36.0, 32.5), "cube", 36.0)
		UI.lit(c, r.position + Vector2(70.0, 30.6), "CREATIVE MODE", 18, UI.GLOW, "head")
		UI.text(c, r.position + Vector2(71.0, 49.0), line, 13, UI.TEXT)
		return
	var s := ("open country" if _town == "the wild" else _town).to_upper()
	# (some places are called more than there is room for)
	var tall := _fits(s, 30, "head", size.x - 960.0)
	var tw := UI.width(s, tall, "head")
	var open := clampf((5.0 - _town_t) * 2.2, 0.0, 1.0)
	UI.over(c, Vector2(size.x * 0.5, 134.0), s, tall, UI.GLOW, "head", 1)
	for side: float in [-1.0, 1.0]:
		UI.hair(c, Rect2(size.x * 0.5 + side * (tw * 0.5 + 18.0) - (110.0 * open if side < 0.0 else 0.0), 134.0 - tall * 0.37, 110.0 * open, 1.5), Color(UI.GLOW, 0.6))


# ------------------------------------------------------------- the middle of things

## Behind a window the world is only a picture on a screen.
func _paint_veil(c: Pane) -> void:
	var whole := Rect2(Vector2.ZERO, size)
	c.draw_rect(whole, Color(0.0, 0.008, 0.02, 0.56))
	UI.scan(c, whole, 0.9)


func _paint_middle(c: Pane) -> void:
	var at := (size * 0.5 * UI.k).round() / UI.k
	var tone := UI.ROSE if aim.get("kind", "") == "person" else UI.GLOW
	if _seen_t > 0.02:
		UI.brackets(c, _seen.grow(1.0), Color(0, 0.05, 0.04, 0.55 * _seen_t), 15.0, 4.0)
		UI.brackets(c, _seen, Color(tone, 0.95 * _seen_t), 14.0, 2.0)
	if Prefs.v["crosshair"] and not arms.reticle(c, at, UI.ROSE if aim.get("kind", "") in ["person", "beast"] else Color("35e2b2")):
		# four short strokes and a dot, dark round the edge so that they show on anything
		var off := roundf((6.0 + spread * 7.0) * UI.k) / UI.k
		var strokes := [Rect2(at - Vector2.ONE, Vector2(2, 2))]
		for d: Vector2 in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
			var n := Vector2(absf(d.y), absf(d.x))
			strokes.append(Rect2(at + d * off - n, d * 6.0 + n * 2.0).abs())
		for r: Rect2 in strokes:
			c.draw_rect(r.grow(1.0), Color(0, 0.13, 0.09, 0.86))
		for r: Rect2 in strokes:
			c.draw_rect(r, UI.ROSE if tone == UI.ROSE else Color("35e2b2"))
	if dig >= 0.0:
		var q := UI.snap(Rect2(at + Vector2(-34, 22), Vector2(68, 9)))
		UI.inset(c, q)
		ramp(c, Rect2(q.position + Vector2(1, 1), Vector2(maxf((q.size.x - 2.0) * dig, 0.5), q.size.y - 2.0)), Color("ffd27a"), Color("d8790e"))
	if mode != "":
		UI.over(c, at + Vector2(0, -34), mode, 15, UI.AMBER, "label", 1)


## Keys and what they do, in a row on a strip dark enough to read them on anything.
func _keys(c: Pane, at: Vector2, bits: Array, px: int) -> void:
	if bits.is_empty():
		return
	var gap := 20.0
	var w := -gap
	var wide := []
	for b: Array in bits:
		var kw := maxf(UI.width(b[0], px - 2, "label") + 14, 22.0)
		wide.append([kw, UI.width(b[1], px)])
		w += kw + 8 + wide[-1][1] + gap
	var r := UI.snap(Rect2(at.x - w * 0.5 - 12, at.y - 14, w + 24, 28))
	ramp(c, r, Color(Color("004537"), 0.92), Color(Color("002b22"), 0.92))
	UI.frame(c, r, Color("0e7a5e"), 1.0)
	var x := at.x - w * 0.5
	for i in bits.size():
		cap(c, Rect2(x, at.y - 10, wide[i][0], 20), bits[i][0], px - 2)
		UI.text(c, Vector2(x + wide[i][0] + 8, at.y + 5), bits[i][1], px, UI.TEXT)
		x += wide[i][0] + 8 + wide[i][1] + gap


## One key of the keyboard.
static func cap(c: CanvasItem, r: Rect2, s: String, px := 13) -> void:
	UI.plate(c, "cap", r)
	UI.emboss(c, Vector2(r.get_center().x, r.get_center().y + px * 0.36), s, px, 1, -1.0, UI.SILVER, "label")


## A word about whatever the pointer is on.
func _paint_hint(c: Pane) -> void:
	if _tip != "" and not arms.hint(c, _over, _mouse):
		UI.hint(c, _mouse, _tip)


# ------------------------------------------------------------- over people's heads

## Names, and what is being said. Each hangs over the head it belongs to, or above whatever hangs
## there already: what is said before names, and who is near before who is far.
func _over_heads(dt: float) -> void:
	# (whoever looks out of somebody else has no consoles before them, and sees what is said all the same)
	var clear := 1.0 if game.busy() and game.screen.bubbles else 1.0 - _ease(_quiet)
	var cam := get_viewport().get_camera_3d()
	_heads.visible = clear > 0.0 and cam != null
	var bubbles: bool = Prefs.v["bubbles"]
	var talking := {}
	for i in range(_bubbles.size() - 1, -1, -1):
		var l: Dictionary = _bubbles[i]
		l["t"] += dt
		if l["t"] >= l["secs"] + 0.6:
			l["pane"].queue_free()
			_bubbles.remove_at(i)
		else:
			talking[l["who"]] = true
	if not _heads.visible:
		return
	var s := size / get_viewport().get_visible_rect().size
	var page := Rect2(Vector2(-10.0, 0.0), size + Vector2(20.0, 0.0))
	var eye := cam.global_position
	var up := 1.0 - exp(-dt * 12.0)
	var full := _solid() if _bubbles.size() + _order.size() > 0 else []
	var host: int = world.host()
	host = host if host > 0 else -1
	for l: Dictionary in _bubbles:
		var at: Vector3 = world.head_of(l["who"])
		if at == Vector3.ZERO:
			at = l["at"]
		var a := 0.0
		if bubbles and l["who"] != host and at != Vector3.ZERO and not cam.is_position_behind(at):
			var d := eye.distance_to(at)
			var p := cam.unproject_position(at) * s
			if d <= 13.0 * maxf(l["loud"], 0.6) and page.has_point(p):
				a = clampf(l["t"] * 6.0, 0.0, 1.0) * clampf((l["secs"] + 0.6 - l["t"]) * 2.5, 0.0, 1.0) * clampf((13.0 - d) / 4.0 + 0.4, 0.0, 1.0)
				var big := px(14 if d < 5.0 else (13 if d < 10.0 else 12))
				if l["px"] != big:
					l["px"] = big
					_fold(l)
				if _float(l, p, 13.0, full, up, 260.0):
					l["pane"].keep([big, _so_far(l), roundi(l["x"]), roundi(l["up"])])
				else:
					a = 0.0
		l["pane"].fade(a * clear)
	# the nearest first; but whoever has passed another by less than a step has not passed them
	for t: Dictionary in _order:
		var at: Vector3 = world.head_of(t["id"])
		t["at"] = at
		t["far"] = eye.distance_to(at) if at != Vector3.ZERO and not cam.is_position_behind(at) else INF
	for i in range(1, _order.size()):
		var j := i
		while j > 0 and _order[j]["far"] + 0.6 < _order[j - 1]["far"]:
			var x: Dictionary = _order[j]
			_order[j] = _order[j - 1]
			_order[j - 1] = x
			j -= 1
	for t: Dictionary in _order:
		var d: float = t["far"]
		var a := 0.0
		if d < 17.0 and not (bubbles and talking.has(t["id"])):
			var p := cam.unproject_position(t["at"]) * s
			if page.has_point(p):
				# (while one is near enough to see, also what they are doing)
				var near := d < 8.5 + (0.4 if t.get("near", false) else 0.0)
				if t["px"] == 0 or t["near"] != near:
					t["px"] = px(12)
					t["near"] = near
					_measure(t)
					t["pane"].forget()
				a = t["a"] * clampf((17.0 - d) * 0.35, 0.0, 1.0) * (1.0 if near else 0.75)
				if a > 0.02 and not _float(t, p, 5.0, full, up, 92.0):
					a = 0.0
		if a <= 0.0:
			t["up"] = -1.0
		t["pane"].fade(a * clear)


## Where there is something already: nothing that hangs over a head is to lie half under it.
func _solid() -> Array:
	if game.busy() and game.screen.bubbles:
		return [Rect2(_log(), Vector2(Notes.WIDE, notes.deep))]
	var v := [Rect2(_hook(), ROOF), Rect2(8.0, 8.0, Notes.WIDE, notes.deep), Rect2(_said.position - Vector2(0, notes.high), Vector2(notes.wide, notes.high)), Rect2(_chips.position - Vector2(0, notes.tall), Vector2(430.0, notes.tall))]
	v.append(Rect2(8.0, size.y - LOW, DESK.x, LOW))
	v.append(Rect2((size.x - BELT.x) * 0.5, size.y - 81.0, BELT.x, 81.0))
	v.append(Rect2(size.x - 8.0 - SIDE.x, size.y - LOW, SIDE.x, LOW))
	if _vitals.visible:
		v.append(Rect2(Vector2(6.0, size.y - 340.0), VITALS))
	if _strip.visible:
		v.append(Rect2(size.x * 0.5 - 165.0, 55.0, 330.0, 30.0))
	if Prefs.v["minimap"]:
		v.append(Rect2(size.x - 208.0, 8.0, 200.0, 188.0))
	if _piece.visible:
		v.append(Rect2(_piece.position, Vector2(DroidCard.WIDE, _piece_high)))
	return v + arms.solid()


## Find room for something over a head at `p`, `gap` above it, clear of all that hangs already.
## It goes no further up than `most`; false if there was no room for it.
func _float(l: Dictionary, p: Vector2, gap: float, full: Array, k: float, most: float) -> bool:
	var w: float = l["w"]
	var h: float = l["h"]
	var room: Rect2 = game.screen.open_space() if game.busy() and game.screen.bubbles else Rect2(Vector2.ZERO, size)
	var x := clampf(p.x - w * 0.5, room.position.x + 4.0, maxf(room.end.x - w, room.position.x) - 4.0)
	var y := p.y - gap - h
	for n in 6:
		var free := true
		for r: Rect2 in full:
			if r.intersects(Rect2(x, y, w, h)):
				y = r.position.y - h - 3.0
				free = false
		if free:
			break
	var to := p.y - gap - h - y
	if to > most or y < 2.0:
		return false
	l["up"] = to if l["up"] < 0.0 else lerpf(l["up"], to, k)
	l["x"] = p.x - x
	full.append(Rect2(x, y, w, h))
	l["pane"].hang(Vector2(x, p.y - gap - h - l["up"]))
	return true


func _measure(t: Dictionary) -> void:
	var doing: String = t["doing"] if t["near"] else ""
	var p: int = t["px"]
	t["w"] = ceilf(maxf(UI.width(t["name"], p, "label"), UI.width(doing, p - 1))) + 16.0
	t["h"] = roundf(p * 1.58) + (p + 1.0 if doing != "" else 0.0) + (6.0 if t["health"] < 0.97 else 0.0)


## A name on dark glass, what they are doing under it while one is near enough to see, and how
## badly they are hurt, if they are.
func _paint_tag(c: Pane, t: Dictionary) -> void:
	var p: int = t["px"]
	if p == 0:
		return
	var w: float = t["w"]
	var tone: Color = t["tone"]
	var near: bool = t["near"]
	var r := UI.snap(Rect2(0, 0, w, t["h"]))
	c.draw_rect(r, Color(0.0, 0.06, 0.06, 0.64 if near else 0.44))
	UI.hair(c, Rect2(0, r.end.y - 1.0, w, 1.0), Color(tone, 0.40))
	var y := p * 1.12
	UI.text(c, Vector2(w * 0.5, y), t["name"], p, tone, "label", 1)
	if near and t["doing"] != "":
		y += p + 1.0
		UI.text(c, Vector2(w * 0.5, y), t["doing"], p - 1, Color("bfe0d4"), "text", 1)
	if t["health"] < 0.97:
		var b := UI.snap(Rect2(7.0, y + 4.4, w - 14.0, 3.0))
		c.draw_rect(b, Color(0.20, 0.0, 0.04, 0.9))
		ramp(c, Rect2(b.position, Vector2(b.size.x * clampf(t["health"], 0.0, 1.0), b.size.y)), Color("f0476a"), Color("ffb3c4"), true)


## Cut what is said into lines, once.
func _fold(l: Dictionary) -> void:
	var px: int = l["px"]
	l["lines"] = UI.flow(l["text"], px, 260.0)
	l["long"] = String(l["text"]).length()
	var w := 0.0
	for s: String in l["lines"]:
		w = maxf(w, UI.width(s, px))
	l["w"] = ceilf(w) + 25.0
	l["h"] = l["lines"].size() * roundf(px * 1.30) + 16.0


## What somebody says, on a plate of green glass with a point towards them. The words come one
## after another, as they are said.
func _paint_bubble(c: Pane, l: Dictionary) -> void:
	if l["px"] == 0 or c.shows.size() < 4:
		return
	var px: int = l["px"]
	var v: PackedStringArray = l["lines"]
	var r := UI.snap(Rect2(0, 0, l["w"], l["h"]))
	var x := clampf(c.shows[2], 12.0, r.size.x - 12.0)
	var up: float = c.shows[3]
	if up > 6.0:
		UI.hair(c, Rect2(x - 0.6, r.end.y, 1.2, up + 6.0), Color("0f7a5e"))
	c.draw_rect(r.grow(1.0), Color(0, 0.03, 0.03, 0.62))
	ramp(c, r, Color(Color("00402f"), 0.95), Color(Color("002b22"), 0.95))
	UI.frame(c, r, Color("0f7a5e"), 1.0)
	c.draw_colored_polygon([Vector2(x - 6.0, r.end.y - 0.5), Vector2(x + 6.0, r.end.y - 0.5), Vector2(x, r.end.y + 6.0)], Color("0b5a46"))
	var used := 0
	var n: int = c.shows[1]
	for i in v.size():
		if n <= used:
			break
		UI.text(c, Vector2(12.6, 8.4 + px * 0.94 + i * roundf(px * 1.30)), v[i].substr(0, n - used), px, Color("bdf5e6"))
		used += v[i].length() + 1


# ------------------------------------------------------------- how one is

## Everything about one's state that is worth a plate of its own: picture, word, how bad.
func _state() -> Array:
	var v := []
	var add := func(icon: String, s: String, bad: float) -> void:
		if bad > 0.05:
			v.append([icon, s, clampf(bad, 0.0, 1.0)])
	if _drawn:
		v.append(["pistol", "Weapon drawn", 0.3])
	if me["god"]:
		v.append(["crown", "God mode", 0.0])
	if game.player.aloft or game.player.fly:
		v.append(["wings", "Flying", 0.0])
	add.call("foes", "%d after you" % me["foes"], me["foes"] * 0.6)
	add.call("alarm", "The bell is ringing", me["alarm"])
	arms.woes(add)
	add.call("bleeding", "Bleeding", me["bleeding"] * 5.0)
	add.call("pain", "In pain", (me["pain"] - 0.15) * 1.6)
	add.call("poison", "Poisoned", me["toxin"] * 1.6)
	add.call("sick", "Ill" if me["illness"] == "" else "Ill: %s" % me["illness"], (me["ill"] - 0.08) * 1.5)
	add.call("dazed", "Dazed", (0.75 - me["wits"]) * 1.8)
	add.call("drunk", "Drunk", (me["drunk"] - 0.12) * 1.4)
	add.call("cold", "Freezing" if me["heat"] < 34.5 else "Cold", (36.2 - me["heat"]) * 0.5)
	add.call("hot", "Feverish" if me["ill"] > 0.1 else "Too hot", (me["heat"] - 37.9) * 0.6)
	add.call("tired", "Worn out", (0.18 - me["needs"][2]) * 5.0)
	if me["chain"] != "":
		v.append(["chained", "%s on a chain" % me["chain"], 0.2])
	if me["crouch"]:
		var lit: float = me["lit"]
		if me["seen"] > 0.05:
			v.append(["seen", "Somebody sees you", 0.4 + 0.6 * me["seen"]])
		else:
			v.append(["hidden", "Unseen, %s" % ("in the dark" if lit < 0.25 else ("in half light" if lit < 0.6 else "in plain light")), 0.0])
	for q: Array in PLAINTS:
		add.call(q[1], q[2], (0.24 - me["needs"][q[0]]) * 3.0)
	return v
