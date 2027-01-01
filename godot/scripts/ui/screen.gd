class_name Screen
extends Control
## A window: black glass in a metal frame, with things to press on it. Screens paint themselves
## every frame and say, while painting, what can be pressed.

const GoodCard := preload("res://scripts/ui/good_card.gd")  # of what somebody has been made into
var _skins := []
var game: Node
var world: BloomWorld
var age := 0.0
var mouse := Vector2.ZERO
var pointer := Vector2.INF  # where the mouse is said to be, when nobody holds one (`drill.gd`)
var over := ""
var held := {}  # box, i, n, item: what the cursor carries
var frees := true  # does it want the mouse
var stops := false  # does the world stand still for it
var keeps := ""  # what stays of the page beside it: "desk", the consoles and the belt; "left", the left one; "all"
var moves := false  # does it move things about? Then the belt is a rack like any other
var bubbles := false  # do words go on hanging over people's heads while it is open?

var _hot := []
var _warm := {}
var _down := ""
var _down_at := Vector2.ZERO
var _tip := ""
var _card = null
var _fields := {}
var _used := {}
var _rolls := {}
var _paged := {}  # how large the windows are that have keys to turn a page
var _ends := {}  # how far each list is down, and how far it goes
var _boxes := {}
var _fresh := 0.0
var _dropped := ""  # which list is hanging down
var _list := []
var _aside := false  # did the button go down on the page beside the window?


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED


## Override: draw everything.
func paint() -> void:
	pass


## Override: called once when opened, with whatever opened it.
func begin(_o: Dictionary) -> void:
	pass


## Override: called when closed for good.
func finish() -> void:
	pass


## Override to react to keys. Return true to swallow the event.
func key(_e: InputEventKey) -> bool:
	return false


## How much of the page is left for what hangs over people's heads, if any of it goes on hanging there (`bubbles`).
func open_space() -> Rect2:
	return Rect2(Vector2.ZERO, size)


func close() -> void:
	game.shut(self)


func _process(dt: float) -> void:
	age += dt
	_fresh -= dt
	for k in _warm.keys():
		var t := 1.0 if k == over else 0.0
		_warm[k] = move_toward(_warm[k], t, dt * 9.0)
		if _warm[k] <= 0.0 and t == 0.0:
			_warm.erase(k)
	queue_redraw()


func _draw() -> void:
	UI.tune(self)
	_hot.clear()
	_used.clear()
	_tip = ""
	_card = null
	mouse = get_local_mouse_position() if pointer == Vector2.INF else pointer
	_list = []
	paint()
	_dropping()
	for k in _fields.keys():
		if not _used.has(k):
			_fields[k].queue_free()
			_fields.erase(k)
	# whatever is topmost under the mouse
	over = ""
	for i in range(_hot.size() - 1, -1, -1):
		if _hot[i][0].has_point(mouse):
			over = _hot[i][1]
			if _hot[i][4] != "":
				_tip = _hot[i][4]
			break
	if over != "" and not _warm.has(over):
		_warm[over] = 0.0
	if not held.is_empty():
		var r := Rect2(mouse - Vector2(27, 27), Vector2(54, 54))
		var s: Dictionary = held["item"].duplicate()
		s["n"] = held["n"]
		UI.brackets(self, r.grow(4), UI.GLOW, 8.0)
		UI.stack(self, r, s, world)
	elif _card != null and not ArmsCard.about(_card[0], world).is_empty():
		ArmsCard.tip(self, mouse, _card[0], world, _in_hand(), _card[1])
	elif _card != null and DroidCard.is_part(_card[0]):
		DroidCard.tip(self, mouse, _card[0], world, _card[1])
	elif _card != null and GoodCard.is_one(_card[0]):
		GoodCard.tip(self, mouse, _card[0], _card[1])
	elif _card != null:
		UI.explain(self, mouse, _card[0], _card[1])
	elif _tip != "":
		UI.hint(self, mouse, _tip)


## What the player has in the hand, for other things to be held against.
func _in_hand() -> Variant:
	var b: Array = game.hud.me.get("belt", []) if game.hud else []
	return b[int(game.hud.me.get("slot", 0))] if b.size() == 9 else null


## 0 cold .. 1 the mouse is on it.
func warm(id: String) -> float:
	var t: float = _warm.get(id, 0.0)
	return t * t * (3.0 - 2.0 * t)


func hot(id: String, r: Rect2, fn: Callable, tip := "", alt := Callable()) -> void:
	_hot.append([r, id, fn, alt, tip])


## A key with a word on it. `o`: `tone` (green, amber, red, metal), `on`, `off`, `icon`, `size`,
## `emblem` (a painted picture instead), `left` (the word starts at the left), `tip`, and `alt` for
## the other mouse button.
func button(id: String, r: Rect2, label: String, fn: Callable, o := {}) -> void:
	var off: bool = o.get("off", false)
	var on: bool = o.get("on", false)
	var tone: String = o.get("tone", "green")
	var hover := warm(id) > 0.4 and not off
	var q := r
	if _down == id:
		q.position.y += 1.0
	var kind := {"green": "gkey", "amber": "akey", "red": "rkey", "metal": "mkey"}.get(tone, "gkey") as String
	var ink: Color = {"green": UI.GLOW, "amber": Color("fff0d0"), "red": Color("ffd4da"), "metal": UI.SILVER}.get(tone, UI.GLOW)
	if off:
		kind = "mkey_off" if tone == "metal" else "gkey_off"
		ink = Color("2c7a64") if tone != "metal" else Color("6b6e7a")
	elif on:
		kind = "mkey_on" if tone == "metal" else "gkey_on"
		ink = UI.GLOW if tone == "metal" else Color("00221a")
	elif hover:
		kind += "_hot"
		if tone == "green":
			ink = Color("d6f4ff")
	UI.plate(self, kind, q)
	var emblem: String = o.get("emblem", "")
	var icon: String = o.get("icon", emblem)
	var px := clampf(r.size.y * 0.52, 12.0, 30.0)
	var fs: int = o.get("size", clampi(int(r.size.y * 0.42), 13, 24))
	var room := r.size.x - 18.0 - (px + 7.0 if icon != "" and label != "" else 0.0)
	while label != "" and UI.width(label, fs, "label") > room and fs > 12:
		fs -= 1
	var tw := minf(UI.width(label, fs, "label"), room) if label != "" else 0.0
	var x := q.position.x + (10.0 if o.get("left", false) else (r.size.x - tw - (px + 7.0 if icon != "" and label != "" else 0.0)) * 0.5)
	if icon != "":
		var at := Vector2(x + px * 0.5, q.get_center().y) if label != "" else q.get_center()
		if emblem != "":
			UI.emblem(self, at, emblem, px * 1.1, 0.4 if off else 1.0)
		elif tone == "metal" and not on:
			UI.stamp(self, at, icon, px, Color(1, 1, 1, 0.4 if off else 1.0))
		else:
			UI.icon(self, at, icon, px, ink)
		x += px + 7.0
	if label != "":
		var y := q.get_center().y + fs * 0.36
		if tone == "metal" and not on:
			UI.emboss(self, Vector2(x, y), label, fs, 0, room, ink, "label")
		else:
			UI.text(self, Vector2(x, y), label, fs, ink, "label", 0, room)
	if not off:
		hot(id, r, fn, o.get("tip", ""), o.get("alt", Callable()))
	elif o.get("tip", "") != "":
		hot(id, r, Callable(), o["tip"])


## A square key with a pictogram, `r` from its middle to its sides.
func knob(id: String, p: Vector2, r: float, icon: String, fn: Callable, on := false, tip := "", light := UI.GLOW) -> void:
	var q := Rect2(p - Vector2(r, r) + Vector2(0, 1.0 if _down == id else 0.0), Vector2(r, r) * 2.0)
	UI.key(self, q, icon, 2 if on else (1 if warm(id) > 0.4 else 0), light)
	hot(id, Rect2(p - Vector2(r, r), Vector2(r, r) * 2.0), fn, tip)


## The pages of a window, side by side. `names`: [what it says, its pictogram].
func tabs(id: String, r: Rect2, names: Array, at: int, fn: Callable) -> void:
	# each as wide as what is on it; in smaller letters, if there is not room enough; and only then all as narrow as it takes
	var px := 18.0
	var fs := 16
	var wide := PackedFloat32Array()
	var sum := INF
	while sum > r.size.x and fs > 11:
		fs -= 1
		px = 18.0 if fs > 13 else 15.0
		wide.clear()
		sum = 0.0
		for n: Array in names:
			wide.append(UI.width(String(n[0]).to_upper(), fs, "label") + (26.0 if fs > 13 else 20.0) + (px + 7.0 if n.size() > 1 else 0.0))
			sum += wide[-1] + 4.0
	var k := minf(r.size.x / maxf(sum, 1.0), 1.0)
	UI.hair(self, Rect2(r.position.x, r.end.y - 1.5, r.size.x, 1.5), Color("0d9a72"))
	var x := r.position.x
	for i in names.size():
		var q := UI.snap(Rect2(x, r.position.y, wide[i] * k, r.size.y - 1.5))
		x += (wide[i] + 4.0) * k
		var key_ := "%s%d" % [id, i]
		var on := i == at
		var hover := warm(key_) > 0.4
		if on:
			UI.ramp(self, q, Color("007256"), Color("004a38"))
			UI.frame(self, q, Color("12b088"), 1.0)
			UI.flare(self, Rect2(q.position.x + q.size.x * 0.06, q.position.y - 3.4, q.size.x * 0.88, 5.0))
		else:
			UI.ramp(self, q, Color("003d2f") if hover else Color("00271e"), Color("002e23") if hover else Color("001a14"))
			UI.frame(self, q, Color("0a5f4a") if hover else Color("073f31"), 1.0)
		var g: String = names[i][1] if names[i].size() > 1 else ""
		var s: String = String(names[i][0]).to_upper()
		var room := q.size.x - 16.0 - (px + 7.0 if g != "" else 0.0)
		var tw := minf(UI.width(s, fs, "label"), room)
		var at_x := q.get_center().x - (tw + (px + 7.0 if g != "" else 0.0)) * 0.5
		if g != "":
			var p := Vector2(at_x + px * 0.5, q.get_center().y)
			if BloomArt.has_emblem(g):
				UI.emblem(self, p, g, px, 1.0 if on or hover else 0.6)
			else:
				UI.icon(self, p, g, px, UI.GLOW if on else UI.DIM)
			at_x += px + 7.0
		UI.text(self, Vector2(at_x, q.get_center().y + fs * 0.36), s, fs, Color("4fe3bb") if on else (UI.TEXT if hover else Color("3f9c80")), "label", 0, room)
		hot(key_, q, fn.bind(i))


func slider(id: String, r: Rect2, v: float, lo: float, hi: float, fn: Callable, label := "", step := 0.0) -> void:
	var t := clampf((v - lo) / (hi - lo), 0.0, 1.0)
	var bar := Rect2(r.position + Vector2(0, r.size.y * 0.5 - 8), Vector2(r.size.x, 16))
	UI.inset(self, bar)
	var x := bar.position.x + 9.0 + (bar.size.x - 18.0) * t
	for i in 11:
		var m := bar.position.x + 9.0 + (bar.size.x - 18.0) * i / 10.0
		UI.hair(self, Rect2(m - 0.5, bar.end.y + 2.0, 1.0, 3.0), UI.FAINT)
	var lit := Rect2(bar.position + Vector2(2, 3), Vector2(maxf(x - bar.position.x - 2.0, 0.0), 10))
	UI.column(self, Rect2(lit.position, lit.size), 1.0, UI.GLOW.darkened(0.25))
	UI.hair(self, Rect2(lit.position.x, bar.get_center().y - 0.7, lit.size.x, 1.4), Color("b8fff0"))
	var h := Rect2(x - 8, bar.get_center().y - 13, 16, 26)
	UI.plate(self, "lkey_hot" if warm(id) > 0.4 or _down == id else "lkey", h)
	for i in 3:
		UI.hair(self, Rect2(h.position.x + 4.5, h.get_center().y - 4.5 + i * 4.0, 7.0, 1.2), Color(0.1, 0.1, 0.13, 0.8))
	if label != "":
		var q := Rect2(r.position + Vector2(r.size.x + 14, r.size.y * 0.5 - 13), Vector2(maxf(UI.width(label, 16, "label") + 18.0, 70.0), 26))
		UI.inset(self, q)
		UI.lit(self, Vector2(q.end.x - 9, q.get_center().y + 6), label, 16, UI.GLOW, "label", 2)
	hot(id, r.grow_individual(10, 4, 10, 4), Callable())
	if _down == id:
		var y := lo + (hi - lo) * clampf((mouse.x - bar.position.x - 9.0) / (bar.size.x - 18.0), 0.0, 1.0)
		if step > 0.0:
			y = snappedf(y, step)
		if absf(y - v) > (hi - lo) * 0.0005:
			fn.call(y)


func toggle(id: String, r: Rect2, label: String, on: bool, fn: Callable, tip := "") -> void:
	var w := 50.0
	var bar := Rect2(r.position + Vector2(0, r.size.y * 0.5 - 11), Vector2(w, 22))
	UI.inset(self, bar)
	var hover := warm(id) > 0.4
	var glow := Rect2(bar.position + Vector2(3, 3), Vector2(w - 28, 16)) if on else Rect2(bar.position + Vector2(25, 3), Vector2(w - 28, 16))
	draw_rect(glow, UI.CARD_HIGH if on else Color("1a0710"))
	draw_rect(Rect2(glow.get_center() - Vector2(5, 1.5), Vector2(10, 3)) if not on else Rect2(glow.get_center() - Vector2(1.5, 5), Vector2(3, 10)), UI.GLOW if on else Color("8c2338"))
	UI.plate(self, "lkey_hot" if hover else "lkey", Rect2(bar.position + Vector2(w - 25 if on else 1.0, -1), Vector2(24, 24)))
	UI.text(self, r.position + Vector2(w + 13, r.size.y * 0.5 + 6), label, 16, UI.GLOW if hover else UI.TEXT, "text", 0, r.size.x - w - 13)
	hot(id, r, fn.bind(not on), tip)


## Put the cursor in a field.
func write_in(id: String) -> void:
	if _fields.has(id):
		_fields[id].grab_focus()


## Is anybody typing?
func typing() -> bool:
	for k in _fields:
		if _fields[k].has_focus():
			return true
	return false


## Somewhere to type. `fn` gets the text whenever it changes; `enter` when it is meant.
## `look`: another `font`, `size` or `bare`, when whoever asks draws the frame themselves.
func field(id: String, r: Rect2, text: String, fn: Callable, hint := "", secret := false, enter := Callable(), look := {}) -> void:
	if not look.get("bare", false):
		var on: bool = _fields.has(id) and _fields[id].has_focus()
		UI.card(self, r, UI.CARD_LOW, UI.GLOW if on else UI.EDGE)
	_used[id] = true
	var e: LineEdit
	if _fields.has(id):
		e = _fields[id]
	else:
		e = LineEdit.new()
		e.text = text
		e.placeholder_text = hint
		e.secret = secret
		for k in ["normal", "focus", "read_only"]:
			e.add_theme_stylebox_override(k, StyleBoxEmpty.new())
		e.add_theme_font_override("font", look.get("font", UI.font("label")))
		e.add_theme_font_size_override("font_size", look.get("size", 16))
		e.add_theme_color_override("font_color", look.get("tone", UI.GLOW))
		e.add_theme_color_override("caret_color", UI.AMBER)
		e.add_theme_color_override("selection_color", UI.CARD_HIGH)
		e.add_theme_color_override("font_placeholder_color", look.get("faint", UI.FAINT))
		e.text_changed.connect(fn)
		if enter.is_valid():
			e.keep_editing_on_text_submit = true
			e.text_submitted.connect(func(_t): enter.call())
		add_child(e)
		_fields[id] = e
	if e.placeholder_text != hint:
		e.placeholder_text = hint
	if e.text != text and (not e.has_focus() or text == ""):
		e.text = text
	e.position = r.position + Vector2(9, 0)
	e.size = r.size - Vector2(18, 0)


## A scrolling list of whole rows. `row` gets the index and its place.
## With `bar`, there is one to say how far down it is; without, keys do that (`pager`).
func rows(id: String, r: Rect2, n: int, h: float, row: Callable, bar := true) -> void:
	var fit := maxi(int(r.size.y / h), 1)
	var top: int = clampi(_rolls.get(id, 0), 0, maxi(n - fit, 0))
	_rolls[id] = top
	_ends[id] = [top, maxi(n - fit, 0)]
	_hot.append([r, "roll:" + id, Callable(), Callable(), ""])
	for i in range(top, mini(top + fit, n)):
		row.call(i, Rect2(r.position + Vector2(0, (i - top) * h), Vector2(r.size.x - (15 if n > fit and bar else 0), h)))
	if n > fit and bar:
		var t := Rect2(r.end.x - 9, r.position.y, 8, r.size.y)
		UI.inset(self, t)
		var k := maxf(r.size.y * fit / n, 18.0)
		UI.plate(self, "cap", Rect2(t.position.x, t.position.y + (r.size.y - k) * top / (n - fit), 8, k))


## Keys in the side of the window that turn the list `id`, as on any reader. `r` is the window.
## Those that would not move it are dark.
func pager(id: String, r: Rect2, page := 6) -> void:
	_paged[Vector2i(r.size.round())] = true
	var x := r.end.x - UI.FRAME[4] - 32.0
	var y := r.end.y - UI.FRAME[3] - 141.0
	var at: Array = _ends.get(id, [0, 0])
	var step := func(d: int) -> void: _rolls[id] = _rolls.get(id, 0) + d
	for v in [["up", -1], ["up2", -page], ["down2", page], ["down", 1]]:
		var q := Rect2(x, y, 27, 33 if String(v[0]).ends_with("2") else 26)
		var k := "turn:%s:%s" % [id, v[0]]
		var can: bool = at[0] > 0 if v[1] < 0 else at[0] < at[1]
		var hover := can and warm(k) > 0.4
		UI.plate(self, "gkey_hot" if hover else ("gkey" if can else "gkey_off"), q)
		UI.icon(self, q.get_center(), v[0], 15.0, UI.ICE if hover else (UI.GLOW if can else Color("2f8a70")))
		if can:
			hot(k, q, step.bind(v[1]))
		y += q.size.y + 5.0


func roll_to(id: String, i: int) -> void:
	_rolls[id] = i


## A key that drops a list: what is chosen stands on it (or `word`, where choosing only does
## something once). `items` are words, or [word, picture].
func drop(id: String, r: Rect2, items: Array, at: int, fn: Callable, word := "", tip := "") -> void:
	r = UI.snap(r)
	var open_ := _dropped == id
	var hover := warm(id) > 0.4 or open_
	draw_rect(r.grow(1.0), Color("04110d"))
	UI.ramp(self, r, Color("006850") if hover else Color("00513f"), Color("004b39") if hover else Color("00382b"))
	UI.frame(self, r, Color("8fd8f2") if open_ else Color("0e8a68"), 1.0)
	var it = items[at] if at >= 0 and at < items.size() else word
	var s := String(it[0] if it is Array else it)
	UI.text(self, r.position + Vector2(10, r.size.y * 0.5 + 5.0), s, 14, Color("5fe8c0"), "label", 0, r.size.x - 34.0)
	var c := Vector2(r.end.x - 13.0, r.get_center().y)
	draw_colored_polygon([c + Vector2(-6, -4), c + Vector2(6, -4), c + Vector2(0, 5)], UI.GLOW)
	hot(id, r, func(): _dropped = "" if _dropped == id else id, "" if open_ else tip)
	if open_:
		_list = [id, r, items, at, fn]


## The list that has dropped, over everything else on the page.
func _dropping() -> void:
	if _dropped == "" or _list.is_empty():
		_dropped = ""
		return
	var r: Rect2 = _list[1]
	var items: Array = _list[2]
	var fn: Callable = _list[4]
	var h := 28.0
	var most := mini(items.size(), maxi(int((size.y - r.end.y - 20.0) / h), 4))
	var wide := r.size.x
	for x in items:
		wide = maxf(wide, UI.width(String(x[0] if x is Array else x), 14, "label") + (58.0 if x is Array else 34.0))
	var q := Rect2(minf(r.position.x, size.x - wide - 8.0), r.end.y + 3.0, wide, most * h + 6.0)
	# anywhere else puts it away
	hot("drop:away", Rect2(Vector2.ZERO, size), func(): _dropped = "")
	UI.shadow(self, q, 12)
	draw_rect(q.grow(1.5), Color("8fd8f2"))
	draw_rect(q, Color("00201a"))
	var me := String(_list[0])
	rows("drop:" + me, q.grow(-3.0), items.size(), h, func(i: int, b: Rect2):
		var k := "drop:%s:%d" % [me, i]
		var on := i == int(_list[3])
		var hover := warm(k) > 0.3
		draw_rect(b, Color("00705a") if hover else (Color("004a3a") if on else (Color("002c23") if i % 2 == 0 else Color("00261e"))))
		var x := b.position.x + 10.0
		if items[i] is Array:
			UI.badge(self, Vector2(x + 8.0, b.get_center().y), items[i][1], 18.0)
			x += 26.0
		UI.text(self, Vector2(x, b.get_center().y + 5.0), String(items[i][0] if items[i] is Array else items[i]), 14, UI.GLOW if on or hover else UI.TEXT, "label", 0, b.end.x - x - 6.0)
		hot(k, b, func(): _dropped = ""; fn.call(i)))


# ------------------------------------------------------------- things in boxes

func things(b: Variant) -> Array:
	var k := str(b)
	if _fresh <= 0.0:
		_boxes.clear()
		_fresh = 0.15
	if not _boxes.has(k):
		_boxes[k] = world.slots(b)
	return _boxes[k]


func stale() -> void:
	_fresh = 0.0


## A grid of slots one can take from and put into. `send` is where shift-click goes.
func grid(b: Variant, at: Vector2, first: int, count: int, cols: int, px: float, send: Variant = null, mark := -1) -> void:
	var v := things(b)
	for i in count:
		var j := first + i
		if j >= v.size():
			break
		var r := Rect2(at + Vector2(i % cols, i / cols) * (px + UI.GAP), Vector2(px, px))
		var id := "%s/%d" % [b, j]
		UI.slot(self, r, j == mark, warm(id) > 0.3)
		var s = v[j]
		var mine: bool = not held.is_empty() and str(held["box"]) == str(b) and held["i"] == j
		UI.stack(self, r, s, world, mine and held["n"] >= held["item"]["n"])
		hot(id, r, _grab.bind(b, j, send, false), "", _grab.bind(b, j, send, true))
		if over == id and s is Dictionary and held.is_empty():
			_card = [s, ""]


func _grab(b: Variant, i: int, send: Variant, half: bool) -> void:
	var v := things(b)
	var s = v[i] if i < v.size() else null
	if held.is_empty():
		if not s is Dictionary:
			return
		if Input.is_key_pressed(KEY_SHIFT) and send != null:
			_pass_thing(b, i, send)
			game.sound("pop", 0.5)
			stale()
			return
		held = {"box": b, "i": i, "n": ceili(s["n"] * 0.5) if half else s["n"], "item": s, "new": true}
		game.sound("tick", 0.4)
		return
	var n: int = 1 if half else held["n"]
	if _shift_thing(held["box"], held["i"], b, i, n):
		game.sound("tick", 0.5)
		held["n"] -= n
		if held["n"] <= 0:
			held = {}
	else:
		held = {}
	stale()


## How a thing gets from one place to another, and how a stack is sent across. (F6 does both from above: nobody is robbed by it.)
func _shift_thing(from: Variant, i: int, to: Variant, j: int, n: int) -> bool:
	return world.move_item(from, i, to, j, n)


func _pass_thing(b: Variant, i: int, to: Variant) -> void:
	world.send_item(b, i, to)


func _gui_input(e: InputEvent) -> void:
	if e is InputEventMouseButton:
		mouse = e.position
		var hit = null
		for i in range(_hot.size() - 1, -1, -1):
			if _hot[i][0].has_point(mouse):
				hit = _hot[i]
				break
		if e.button_index == MOUSE_BUTTON_WHEEL_UP or e.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			if e.pressed:
				var d := -1 if e.button_index == MOUSE_BUTTON_WHEEL_UP else 1
				for h in _hot:
					if String(h[1]).begins_with("roll:") and h[0].has_point(mouse):
						var k := String(h[1]).substr(5)
						_rolls[k] = _rolls.get(k, 0) + d * 2
				wheel(d)
			return
		if e.button_index == MOUSE_BUTTON_LEFT and keeps != "" and (_aside if not e.pressed else hit == null):
			# the consoles can be pressed while a window is open
			_aside = game.hud.press(mouse, e.pressed) and e.pressed
			if _aside or not e.pressed:
				accept_event()
				return
		if e.pressed:
			_down = hit[1] if hit else ""
			_down_at = mouse
			if hit == null:
				miss(e.button_index)
				return
			var alt: Callable = hit[3]
			if e.button_index == MOUSE_BUTTON_RIGHT and alt.is_valid():
				_carry_out(String(hit[1]) + " (right)", alt)
			elif e.button_index == MOUSE_BUTTON_LEFT and String(hit[1]).contains("/") and hit[2].is_valid():
				if e.double_click and twice(hit[1]):
					accept_event()
					return
				_carry_out(hit[1], hit[2])
		else:
			var was := _down
			_down = ""
			if hit and hit[1] == was and e.button_index == MOUSE_BUTTON_LEFT and hit[2].is_valid() and not String(hit[1]).contains("/"):
				game.sound("click", 0.5)
				_carry_out(hit[1], hit[2])
			elif not held.is_empty() and mouse.distance_to(_down_at) > 24.0 and hit and hit[2].is_valid() and String(hit[1]).contains("/"):
				# dragged across rather than clicked twice
				_carry_out(hit[1], hit[2])
		accept_event()


## Do what that key is there for; and have it written down first, for whoever's game ends in the middle of it.
func _carry_out(id: String, fn: Callable) -> void:
	BlackBox.note("%s: %s" % [name, id])
	fn.call()


## Clicked on nothing. Whatever the cursor carries is thrown out.
func miss(button: int) -> void:
	if not held.is_empty():
		if str(held["box"]) == "me" and world.has_method("throw_from"):
			world.throw_from(held["i"], held["n"] if button == MOUSE_BUTTON_LEFT else 1)
			game.sound("swish", 0.4)
			stale()
		held = {}


func wheel(_d: int) -> void:
	pass


## Pressed twice, on a place for a thing. True if that did something of its own.
func twice(_id: String) -> bool:
	return false


## A place on the belt was pressed, under the window. True if that meant anything here.
func belted(i: int) -> bool:
	if moves:
		_grab("me", i, null, false)
	return moves


# ------------------------------------------------------------- common furniture

## Room for a window so large, in the middle of the page, or of what the consoles leave of it.
func middle(w: float, h: float) -> Rect2:
	var foot := 118.0 if keeps == "desk" else 0.0
	h = minf(h, size.y - foot - 12.0)
	return Rect2(((size - Vector2(w, h + foot)) * 0.5).round(), Vector2(w, h))


## The window itself, which slides in. Returns the glass inside. `lamp`: which light burns in its
## side (`lamp`, `lamp_red`, `lamp_green`, `lamp_ice`).
func sheet(r: Rect2, title: String, icon := "", lamp := "lamp") -> Rect2:
	var t := 1.0 - pow(1.0 - clampf(age / 0.20, 0.0, 1.0), 3.0)
	r.position.y += (1.0 - t) * 22.0
	modulate.a = clampf(age / 0.12, 0.0, 1.0)
	r = UI.snap(r)
	var q := UI.window(self, r, title, icon, lamp, 0.86 + 0.14 * sin(age * 2.1), _keys_below(r))
	hot("sheet", r, Callable())
	shut_key("close", r, close)
	if age < 0.16:
		# the tube warms up
		draw_rect(q.grow(9.0), Color(UI.GLOW, 0.16 * (1.0 - age / 0.16)))
	return q


## How much of the side of a window its paging keys take up: its name has to stop above them.
func _keys_below(r: Rect2) -> float:
	return 196.0 if _paged.has(Vector2i(r.size.round())) else 0.0


## The key above a window's title, that puts it away.
func shut_key(id: String, r: Rect2, fn: Callable, tip := "Close") -> void:
	var b := _corner(r)
	UI.shut(self, b, warm(id) > 0.4, _down == id)
	hot(id, b, fn, tip)


## (Where that key is.)
static func _corner(r: Rect2) -> Rect2:
	return Rect2(r.end.x - 49.0, r.position.y + 10.0, 37.5, 36.0)


## One of several windows on the same page. With no `fn` it cannot be shut. Returns the glass.
func pane(id: String, r: Rect2, title: String, icon := "", fn := Callable(), tip := "Close", lamp := "lamp") -> Rect2:
	r = UI.snap(r)
	hot(id, r, Callable())
	var q := UI.window(self, r, title, icon, lamp, 0.86 + 0.14 * sin(age * 2.1), _keys_below(r))
	if fn.is_valid():
		shut_key(id + ":shut", r, fn, tip)
	else:
		UI.plate(self, "stud", _corner(r))
	return q


## One line of a list to choose from.
func choice(id: String, r: Rect2, i: int, s: String, on: bool, fn: Callable, left := 12.0) -> void:
	var hover := warm(id) > 0.3
	UI.row(self, r, i, on, hover)
	UI.text(self, r.position + Vector2(left, r.size.y * 0.5 + 5.5), s, 15, UI.GLOW if on or hover else UI.TEXT, "bold" if on else "text", 0, r.size.x - left - 6.0)
	hot(id, r, fn)


## Gauges in columns, as people like to read them.
func meters(at: Vector2, v: Array, w: float, cols := 2) -> float:
	var per := ceili(v.size() / float(cols))
	for i in v.size():
		var p := at + Vector2((i / per) * (w + 20.0), (i % per) * 28.0)
		UI.text(self, p + Vector2(0, 15), UI.titled(v[i]["name"]), 15, UI.TEXT, "text", 0, w * 0.40)
		var x: float = v[i]["v"] * clampf((age - 0.1 - i * 0.02) / 0.35, 0.0, 1.0)
		UI.bar(self, Rect2(p + Vector2(w * 0.42, 2), Vector2(w * 0.58, 17)), x, v[i].get("tone", UI.tone(v[i]["v"])))
	return per * 28.0


func para(at: Vector2, s: String, width: float, px := 16, col := UI.TEXT, most := 99) -> float:
	var v := UI.flow(s, px, width)
	for i in mini(v.size(), most):
		UI.text(self, at + Vector2(0, (i + 1) * px * 1.38), v[i], px, col)
	return mini(v.size(), most) * px * 1.38


## A screen with nothing to show says so.
func nothing(r: Rect2, icon: String, s: String) -> void:
	var c := r.get_center() - Vector2(0, 24)
	UI.brackets(self, Rect2(c - Vector2(66, 66), Vector2(132, 132)), UI.FAINT, 20.0, 2.0)
	UI.beacon(self, c, icon, 74, Color(UI.GLOW, 0.26 + 0.05 * sin(age * 1.8)), 0.4)
	var v := UI.flow(s, 17, minf(r.size.x - 40.0, 460.0))
	for i in v.size():
		UI.text(self, Vector2(c.x, c.y + 104 + i * 23), v[i], 17, UI.DIM, "text", 1)


## With a capital where a sentence begins.
static func sentence(s: String) -> String:
	return s.left(1).to_upper() + s.substr(1)


## Cut into lines no wider than there is room for, in any typeface.
static func fold(s: String, f: Font, px: int, wide: float) -> PackedStringArray:
	var out := PackedStringArray()
	var line := ""
	for w in s.split(" "):
		var t := w if line == "" else line + " " + w
		if f.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x > wide and line != "":
			out.append(line)
			line = w
		else:
			line = t
	out.append(line)
	return out


## The world steps back. (Beside consoles that stay, the page sees to that itself.)
func dim(a := 0.55) -> void:
	if keeps != "":
		return
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.0, 0.035, 0.04, a * clampf(age / 0.2, 0.0, 1.0)))


## A shelf of player skins to put on somebody. Returns the height it took.
func skins(id: String, r: Rect2, who: int, done: Callable) -> float:
	var v: Array = _skins
	if v.is_empty():
		_skins = Skins.all()
		v = _skins
	var on: String = world.skin_of(who)
	var n := int(r.size.x / 46.0)
	var h := ceilf(v.size() / float(n)) * 78.0
	var long := r.size.y > 0.0 and h > r.size.y - 38.0
	if long:
		# more of them than there is room for: the shelf scrolls
		n = int((r.size.x - 16.0) / 46.0)
		h = r.size.y - 38.0
	var shelf := func(row: int, at: Rect2):
		for i in range(row * n, mini(row * n + n, v.size())):
			var b := Rect2(at.position + Vector2((i % n) * 46.0, 0.0), Vector2(42, 74))
			var k := "%s/%d" % [id, i]
			var worn: bool = on == v[i]["name"]
			UI.slot(self, b, worn, warm(k) > 0.3)
			var t := Skins.thumb(v[i]["path"])
			if t:
				draw_texture_rect(t, Rect2(b.position + Vector2(5, 5), Vector2(32, 64)), false)
			hot(k, b, func():
				if worn:
					world.drop_skin(who)
				else:
					var e := Skins.wear(world, who, v[i])
					if e != "":
						game.hud.toast(e, "warn")
				game.sound("leaves", 0.5)
				done.call(), "%s%s" % [UI.titled(v[i]["name"]), ": take it off" if worn else ""])
	var lines := ceili(v.size() / float(n))
	if long:
		rows(id + "/all", Rect2(r.position, Vector2(r.size.x, h)), lines, 78.0, shelf)
	else:
		for i in lines:
			shelf.call(i, Rect2(r.position + Vector2(0, i * 78.0), Vector2(r.size.x, 78.0)))
	button(id + "/dir", Rect2(r.position.x, r.position.y + h + 2, r.size.x - 44, 30), "Add your own", Skins.open_folder, {"size": 14, "icon": "plus", "tip": "Any 64 by 64 skin put in this folder can be worn, slim or classic"})
	button(id + "/re", Rect2(r.end.x - 38, r.position.y + h + 2, 38, 30), "", func(): _skins = Skins.all(), {"icon": "swap", "tip": "Look again"})
	return h + 38.0
