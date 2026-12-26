extends Screen
## Face to face. Everything that has ever been said between you is on the page; under it
## there is somewhere to say more; beside it, how they are and what your hands might do.

const W := 1162.0
const H := 288.0
const ROW := 19.0
const PX := 16

## What can be asked, by what it is called in `talk.rs`: a few words for the chip.
const ASK := {
	"Calm": "Easy, now", "Apologise": "Apologise", "Threaten": "Threaten", "Pay": "Pay them off", "Name": "Who are you?", "Work": "Your work", "Town": "This place", "News": "Any news?", "Rumour": "Secrets", "Machines": "The machines",
	"Feelings": "How are you?", "Heal": "Treat me", "Rest": "A bed", "Tithe": "What I owe", "Job": "Work for me?", "Date": "An evening out", "Marry": "Marry me", "Child": "A child?", "Part": "Break it off", "Joke": "A joke", "Bye": "Goodbye",
}
## The buttons: name, icon, its colour, hostile or not, and what is said when it cannot be done.
const DO := [
	["trade", "TRADE", "scales", Color("dcae5c"), false, "They have nothing to trade with."],
	["give", "GIVE HELD ITEM", "gift", Color("4fc3a8"), false, "Your hand is empty."],
	["hire", "HIRE...", "hand", Color("e9b48c"), false, "First you need a bench of your own, in four walls of your own, with nobody at it."],
	["compliment", "COMPLIMENT", "leaf", Color("7dbf62"), false, "Once is kind. Twice is odd."],
	["insult", "INSULT", "shield", Color("d08a4a"), true, "They heard you the first time."],
	["flirt", "FLIRT", "heart", Color("e4526c"), false, "Not with them, or not now."],
	["join", "ASK TO JOIN", "people", Color("e9a45c"), false, "They would not go anywhere with you just now."],
	["hug", "HUG", "heart", Color("f0748a"), false, "Only with somebody grown, who is free to step back."],
	["arm", "TOUCH ARM", "hand", Color("e9b48c"), false, "Only with somebody grown, who is free to step back."],
	["push", "PUSH", "hand", Color("f0c49c"), true, ""],
	["strike", "ATTACK", "swords", Color("d9dde2"), true, ""],
	["thoughts", "READ THOUGHTS", "cloud", Color("f2f2ee"), false, "One thought at a time."],
	["inspect", "INSPECT", "search", Color("8fc7e6"), false, ""],
	["favour", "FAVOURITE", "star", Color("f0c24c"), false, ""],
	["tend", "TEND WOUNDS", "bandage", Color("f0dcc0"), false, ""],
	["search", "SEARCH", "bag", Color("d6b072"), true, ""],
	["bind", "BIND", "cuffs", Color("c9ced6"), true, ""],
	["free", "SET FREE", "lock", Color("f0c24c"), false, ""],
]

var id := 0
var mode := ""  # "", trade, gift
var who := {}
var talk := {}
var goods := {}
var shown := {}  # eased meters
var words := ""
var phone := false
var asks := []  # what they have put to us
var hand := {}  # work of theirs we have finished
var log := []

var _rows := []  # what the page looks like, line by line
var _back := 0  # how many lines up from the end one has scrolled
var _telling := 0.0  # how much of the newest line has been said
var _new := 0  # letters in it
var _t := 0.0
var _musing := false
var _verbs := PackedStringArray()
var _moves := PackedStringArray()
var _first := 0  # which chip the row begins with
var _purse := 0.0
var _eager := true
var _off := ""


func begin(o: Dictionary) -> void:
	stops = true
	keeps_dials = true
	id = o["id"]
	phone = o.get("phone", false)
	who = world.person(id)
	if who.is_empty():
		close.call_deferred()
		return
	world.hold(id, true)
	_look()
	if phone or "Talk" in _verbs:
		talk = world.talk_open(id, phone)
	_fetch(true)
	if o.has("trade"):
		_counter_open("trade")


func finish() -> void:
	_counter_shut()
	if not talk.is_empty():
		world.talk_close()
	world.hold(id, false)


## Take another look at them, and at what could be done.
func _look() -> void:
	var w: Dictionary = world.person(id)
	if not w.is_empty():
		who = w
	_verbs = world.verbs_for(id) if not phone else PackedStringArray()
	_moves = world.gestures(id) if not phone else PackedStringArray()
	asks = world.offers(id)
	hand = {}
	for q in world.board().get("mine", []):
		if q["who"] == id and q["ready"]:
			hand = q


func key(e: InputEventKey) -> bool:
	if typing():
		return false
	var n := e.keycode - KEY_1
	if n >= 0 and n < 9 and mode == "":
		var v := _chips()
		if _first + n < v.size():
			_say(v[_first + n]["at"])
			return true
	if e.keycode in [KEY_ENTER, KEY_KP_ENTER, KEY_T]:
		write_in("say")
		return true
	return false


func _process(dt: float) -> void:
	super(dt)
	_telling += dt * 52.0
	_t -= dt
	if _t <= 0.0:
		_t = 0.4
		_look()
		if _musing:
			_musing = world.musing()
			_fetch()
	if talk.get("waiting", false):
		var d: Dictionary = world.talk_poll()
		if not d.is_empty():
			_answered(d)
	if _eager and age > 0.25 and not Input.is_action_pressed("use") and _fields.has("say"):
		_eager = false
		write_in("say")
	var h: Vector3 = world.face_of(id)
	if h != Vector3.ZERO and not phone:
		# give them one's whole attention, and keep their face where nothing covers it
		var d: Vector3 = h - game.player.cam.global_position
		if d.length() < 6.0:
			var k := 1.0 - exp(-dt * 7.0)
			game.player.yaw = lerp_angle(game.player.yaw, atan2(-d.x, -d.z), k)
			game.player.pitch = lerpf(game.player.pitch, atan2(d.y, Vector2(d.x, d.z).length()) - 0.17, k)
	for f in ["like", "trust", "fear", "known"]:
		shown[f] = lerpf(shown.get(f, 0.0), _tie(f), 1.0 - exp(-dt * 4.0))


func _tie(k: String) -> float:
	if talk.has(k):
		return talk[k]
	for t in who.get("ties", []):
		if t["id"] == 1:
			return t[k]
	return 0.0


# ------------------------------------------------------------- the page

## Read the log again. What is new is spelled out as it is spoken.
func _fetch(first := false) -> void:
	var v: Array = world.talk_log(id)
	var had := log.size()
	if not first and v.size() == had and (had == 0 or v[-1]["text"] == log[-1]["text"]):
		return
	log = v
	_rows.clear()
	var given: String = who["name"]
	var wide := _page().size.x - 26.0
	var last := -1.0
	for i in log.size():
		var e: Dictionary = log[i]
		var d: float = e["days"]
		if last >= 0.0 and last - d > 0.2 or last < 0.0 and d > 0.2:
			_rows.append({"text": "today" if d < 0.5 else ("yesterday" if d < 1.5 else "%d days ago" % roundi(d)), "when": true})
		last = d
		var s: String = e["text"]
		var look := ["body", Brass.CREAM]
		match e["by"]:
			"you": s = "You: %s" % s
			"them":
				s = "%s: %s" % [given, s]
				look[1] = Brass.CYAN
			"mind":
				s = "(%s is thinking: \"%s\")" % [given, s]
				look = ["slant", Brass.TAN]
			"deed": look = ["slant", Brass.LEAF]
		for l in Screen.fold(s, Brass.font(look[0]), PX, wide):
			_rows.append({"text": l, "font": look[0], "tone": look[1], "i": i})
	_new = 0
	_telling = 0.0
	if log.size() > 0 and log[-1]["by"] == "them" and not first:
		for r in _rows:
			if r.get("i", -1) == log.size() - 1:
				_new += String(r["text"]).length()
	_back = 0


func _box() -> Rect2:
	var w := minf(W, size.x - 24.0)
	var t := 1.0 - pow(1.0 - clampf(age / 0.24, 0.0, 1.0), 3.0)
	return Rect2((size.x - w) * 0.5, size.y - H - 14.0 + (1.0 - t) * 40.0, w, H)


func _page() -> Rect2:
	var r := _box()
	return Rect2(r.position + Vector2(20, 61), Vector2((r.size.x - 40.0) * 0.52, 139))


func paint() -> void:
	if who.is_empty():
		return
	modulate.a = clampf(age / 0.14, 0.0, 1.0)
	var r := _box()
	hot("window", r, Callable())
	Brass.window(self, r, "phone" if phone else "speech", who["name"])
	var q := r.position + Vector2(r.size.x - 33, 27)
	Brass.plate(self, "round", Rect2(q - Vector2(14, 14), Vector2(28, 28)), Color.WHITE.lerp(Color(1.4, 1.35, 1.2), warm("shut")))
	UI.icon(self, q, "cross", 13, Brass.CREAM)
	hot("shut", Rect2(q - Vector2(15, 15), Vector2(30, 30)), close, "Leave it there")
	_said(_page())
	_talk_row(r)
	_beside(Rect2(_page().end.x + 18, r.position.y + 61, r.end.x - _page().end.x - 40, 212))
	if mode != "":
		_counter(Rect2(r.position.x, r.position.y - 352, r.size.x, 340))
	elif _tip == "" and _off != "":
		_tip = _off
	_off = ""


func _said(r: Rect2) -> void:
	Brass.plate(self, "log", r)
	_hot.append([r, "page", Callable(), Callable(), ""])
	var fit := int((r.size.y - 12.0) / ROW)
	_back = clampi(_back, 0, maxi(_rows.size() - fit, 0))
	var from := maxi(_rows.size() - fit - _back, 0)
	var waiting: bool = talk.get("waiting", false) or _musing
	if waiting and _back == 0 and _rows.size() >= fit:
		from += 1
	var y := r.position.y + 21.0
	var left := int(_telling) if _new > 0 and _telling < _new else 1 << 30
	for i in range(from, mini(from + fit, _rows.size())):
		var e: Dictionary = _rows[i]
		if e.has("when"):
			var w := Brass.width(e["text"], 12, "caps")
			var c := r.get_center().x
			for s in [-1.0, 1.0]:
				draw_line(Vector2(c + s * (w * 0.5 + 8), y - 5), Vector2(c + s * (w * 0.5 + 90), y - 5), Color(Brass.DIM, 0.35), 1.0)
			Brass.text(self, Vector2(c, y - 1), e["text"], 12, Brass.DIM, "caps", 1)
		else:
			var s: String = e["text"]
			if e["i"] == log.size() - 1 and left < 1 << 30:
				var n := s.length()
				s = s.substr(0, maxi(left, 0))
				left -= n
			Brass.text(self, Vector2(r.position.x + 12, y), s, PX, e["tone"], e["font"])
		y += ROW
	if _rows.is_empty():
		Brass.text(self, r.position + Vector2(12, 22), "%s cannot answer you." % who["given"] if talk.is_empty() else "%s looks at you, and waits." % who["given"], PX, Brass.TAN, "slant")
		y += ROW
	if waiting:
		for i in 3:
			var k := maxf(sin(age * 6.0 - i * 0.9), 0.0)
			draw_circle(Vector2(r.position.x + 18 + i * 11, y - 5 - 3.0 * k), 2.6, Color(Brass.CYAN, 0.45 + 0.55 * k), true, -1, true)
	if _rows.size() > fit:
		var t := Rect2(r.end.x - 9, r.position.y + 10, 4, r.size.y - 20)
		draw_style_box(UI.box(Color(0, 0, 0, 0.5), Color.TRANSPARENT, 0, 2), t)
		var k := maxf(t.size.y * fit / _rows.size(), 14.0)
		draw_style_box(UI.box(Color("8d7a4e"), Color.TRANSPARENT, 0, 2), Rect2(t.position.x, t.position.y + (t.size.y - k) * (1.0 - float(_back) / (_rows.size() - fit)), 4, k))


func wheel(d: int) -> void:
	if _page().has_point(mouse):
		_back -= d * 2
	elif Rect2(_page().position.x, _page().end.y, _page().size.x, 32).has_point(mouse):
		_first = maxi(_first + d, 0)


# ------------------------------------------------------------- something to say

## The things one might bring up, that have no button of their own.
func _chips() -> Array:
	var v := []
	var c: Array = talk.get("choices", [])
	for i in c.size():
		if ASK.has(c[i]["ask"]):
			var s: String = ASK[c[i]["ask"]]
			if c[i]["odds"] >= 0.0:
				s += "  %d%%" % int(c[i]["odds"] * 100)
			v.append({"text": s, "tip": c[i]["text"], "at": i, "hard": c[i]["ask"] in ["Calm", "Apologise", "Threaten", "Pay"]})
	return v


func _talk_row(r: Rect2) -> void:
	var p := _page()
	var y := p.end.y + 6.0
	var over_: bool = talk.get("over", false)
	var v := _chips() if not over_ else []
	_first = clampi(_first, 0, maxi(v.size() - 1, 0))
	var x := p.position.x
	var shut_at := v.size()
	for i in range(_first, v.size()):
		var w := Brass.width(v[i]["text"], 13, "strong") + 22.0
		if x + w > p.end.x - (26.0 if i < v.size() - 1 else 0.0):
			shut_at = i
			break
		var k := "c%d" % v[i]["at"]
		var b := Rect2(x, y, w, 22)
		Brass.plate(self, "chip_hot" if warm(k) > 0.3 else ("chip_warm" if v[i]["hard"] else "chip"), b)
		Brass.text(self, Vector2(b.get_center().x, y + 15.5), v[i]["text"], 13, Color("dff0e2"), "strong", 1)
		hot(k, b, _say.bind(v[i]["at"]), v[i]["tip"])
		x += w + 5.0
	if shut_at < v.size() or _first > 0:
		var b := Rect2(p.end.x - 22, y, 22, 22)
		Brass.plate(self, "chip_hot" if warm("more") > 0.3 else "chip", b)
		UI.icon(self, b.get_center(), "arrow" if shut_at < v.size() else "back", 13, Color("dff0e2"))
		hot("more", b, func(): _first = shut_at if shut_at < v.size() else 0, "More to ask" if shut_at < v.size() else "Back to the first of them")
	var f := Rect2(p.position.x, y + 28, p.size.x - 86, 29)
	if talk.is_empty() or over_:
		Brass.plate(self, "line", f)
		Brass.text(self, f.position + Vector2(12, 19), "That is all there is to say, for now." if over_ else "They cannot hear you.", 13, Brass.DIM, "type")
	else:
		var on := typing()
		Brass.plate(self, "line_on" if on else "line", f)
		field("say", Rect2(f.position + Vector2(2, 1), f.size - Vector2(4, 2)), words, func(t): words = t, "Say something to %s..." % who["name"], false, _type, {"bare": true, "font": Brass.font("type"), "size": 13, "tone": Brass.CREAM, "faint": Brass.DIM})
	var say := Rect2(f.end.x + 9, f.position.y, 77, 29)
	if over_:
		_press("say_it", say, "LEAVE", "door", Color("fbffee"), close, "green")
	else:
		_press("say_it", say, "SAY", "speech", Color("fbffee"), _type, "green", talk.is_empty() or talk.get("waiting", false))


## A pill to press on.
func _press(k: String, r: Rect2, label: String, icon: String, tone: Color, fn: Callable, plate := "pill", off := false, tip := "") -> void:
	var w := warm(k)
	var kind := "pill_off" if off else (plate + "_hot" if w > 0.3 else plate)
	var q := r
	if _down == k and not off:
		q.position.y += 1.0
	draw_style_box(UI.box(Color(0, 0, 0, 0.35), Color.TRANSPARENT, 0, 12, 3), q.grow(-1))
	Brass.plate(self, kind, q)
	var a := 0.38 if off else 1.0
	var px := q.size.y * 0.66
	if icon != "":
		UI.icon(self, q.position + Vector2(9 + px * 0.5, q.size.y * 0.5), icon, px, Color(tone, a))
	Brass.text(self, q.position + Vector2(13.0 + px, q.size.y * 0.5 + 4.7), label, 13 if q.size.y < 26 else 15, Color(Brass.CREAM, a), "caps")
	if off:
		hot(k, r, Callable(), tip)
	else:
		hot(k, r, fn, tip)


func _say(n: int) -> void:
	if talk.get("over", false):
		close()
	elif not talk.get("waiting", false):
		_answered(world.talk_say(n))


func _type() -> void:
	if words.strip_edges() == "" or talk.is_empty() or talk.get("waiting", false) or talk.get("over", false):
		return
	var w := words
	words = ""
	_answered(world.talk_type(w))


## Say the first thing there is of a sort.
func _put(asks_: Array) -> bool:
	var c: Array = talk.get("choices", [])
	for i in c.size():
		if c[i]["ask"] in asks_:
			_say(i)
			return true
	return false


func _can(asks_: Array) -> bool:
	return talk.get("choices", []).any(func(c): return c["ask"] in asks_) and not talk.get("waiting", false) and not talk.get("over", false)


## Something has been said, by us or by them.
func _answered(d: Dictionary) -> void:
	talk = d
	_fetch()
	_voice()
	if talk.has("trade"):
		_counter_open("gift" if log.size() > 1 and log[-2]["text"] == "I brought you something." else "trade")
	elif talk.has("rent"):
		game.shut(self)
		game.open("sleep", {"rent": true})
		return
	if talk.has("say"):
		game.hud.toast(talk["say"], "hammer")
	if talk.has("paid"):
		game.hud.toast("%.0f coins change hands." % talk["paid"], "coin")
	_look()


## Hear the last of it, if it was they who spoke.
func _voice() -> void:
	if log.size() > 0 and log[-1]["by"] == "them":
		game.ears.speak({"who": id, "text": log[-1]["text"], "at": world.head_of(id) if not phone else game.player.cam.global_position, "loud": 1.0})


# ------------------------------------------------------------- how they are, and what one can do

func _beside(r: Rect2) -> void:
	var s: String = who["status"]
	s = s.capitalize() if s.length() < 34 else s.substr(0, 1).to_upper() + s.substr(1)
	Brass.text(self, r.position + Vector2(0, 13), s, 15, Brass.TAN, "body", 0, r.size.x)
	var half := (r.size.x - 18.0) * 0.5
	var i := 0
	for f in [["LIKING", "like", true, Color("8fc46a") if shown.get("like", 0.0) >= 0.0 else Color("d2583a")], ["TRUST", "trust", true, Brass.TEAL if shown.get("trust", 0.0) >= 0.0 else Color("d2583a")], ["FAMILIAR", "known", false, Color("d6a24c")], ["FEAR", "fear", false, Color("b58ad8")]]:
		var at := r.position + Vector2((i % 2) * (half + 18.0), 24 + (i / 2) * 18)
		Brass.text(self, at + Vector2(0, 10), f[0], 12, Brass.TAN, "caps")
		Brass.bar(self, Rect2(at + Vector2(64, 1), Vector2(half - 98, 10)), shown.get(f[1], 0.0), f[3], f[2])
		Brass.text(self, at + Vector2(half, 10), str(roundi(shown.get(f[1], 0.0) * 100.0)), 13, Brass.CREAM, "strong", 2)
		i += 1
	# whatever is uppermost in them
	var x := r.position.x
	var y := r.position.y + 63.0
	for c in _uppermost():
		var w := Brass.width(c[0], 13, "strong") + 20.0
		if x + w > r.end.x:
			break
		Brass.plate(self, "chip_warm" if c[1] else "chip", Rect2(x, y, w, 20))
		Brass.text(self, Vector2(x + w * 0.5, y + 14.5), c[0], 13, Color("eaf3ea"), "strong", 1)
		x += w + 4.0
	_note(Rect2(r.position.x, r.position.y + 90, r.size.x, 27))
	_buttons(Rect2(r.position.x, r.position.y + 126, r.size.x, 86))


## Feelings with their strength, the three strongest; then anything else one would notice.
func _uppermost() -> Array:
	var v := []
	var m: Array = who["moods"].duplicate()
	m.append({"name": "affection", "v": _tie("love")})
	m.sort_custom(func(a, b): return a["v"] > b["v"])
	for q in m.slice(0, 3):
		if q["v"] > 0.045:
			v.append(["%s %d" % [q["name"], roundi(q["v"] * 100.0)], q["name"] in ["anger", "fear", "grief", "pain", "disgust"]])
	if v.is_empty():
		v.append(["calm", false])
	var held: Dictionary = who.get("plight", {})
	if held.get("sure", 0.0) > 0.4:
		v.append(["knows they are being held" if held["sure"] > 0.7 else "suspects something", true])
	if who["crowded"] > 0.65:
		v.append(["wants to be left alone", true])
	elif who["needs"][5]["v"] < 0.25:
		v.append(["lonely", true])
	if who["collared"]:
		v.append(["on your chain", true])
	if who["hurts"].size() > 0:
		v.append(["hurt", true])
	return v


## One line of what matters most just now: an offer, work done, a warning, or only that the
## world is waiting.
func _note(r: Rect2) -> void:
	Brass.plate(self, "note", r)
	var icon := "watch"
	var s := "Everything stands still while you talk."
	var tone := Color("d9ceb2")
	var room := r.size.x - 44.0
	if asks.size() > 0:
		var o: Dictionary = asks[0]
		icon = "coin"
		s = o["text"]
		room -= 150.0
		_press("yes", Rect2(r.end.x - 146, r.position.y + 3, 70, 21), "AGREE", "", Brass.CREAM, _settle.bind(o["id"], true), "green")
		_press("no", Rect2(r.end.x - 73, r.position.y + 3, 70, 21), "REFUSE", "", Brass.CREAM, _settle.bind(o["id"], false), "red")
	elif not hand.is_empty():
		icon = "check"
		s = hand["terms"]
		room -= 120.0
		_press("done", Rect2(r.end.x - 113, r.position.y + 3, 110, 21), "DONE (%.0f)" % hand["pay"], "coin", Color("f0c24c"), _hand_over, "green")
	elif talk.get("hostile", false):
		icon = "warn"
		tone = Color("f0a080")
		s = "They mean to hurt you. Talk them round, or get ready."
	elif talk.is_empty():
		icon = "skull" if not who["alive"] else "moon"
		s = "%s is dead: %s." % [who["given"], who["cause"]] if not who["alive"] else "%s does not know you are there." % who["given"]
	UI.icon(self, r.position + Vector2(18, r.size.y * 0.5), icon, 16, Color("e9dcc0") if tone == Color("d9ceb2") else tone)
	Brass.text(self, r.position + Vector2(34, r.size.y * 0.5 + 5), s, 15, tone, "body", 0, room)


func _buttons(r: Rect2) -> void:
	var v := []
	for d in DO:
		var st := _state(d[0])
		if st >= 0:
			v.append([d, st == 1])
	# how many rows would they make? Fit them in whatever room there is
	var x := r.position.x
	var n := 1
	var wide := func(d: Array) -> float: return Brass.width(_label(d), 13, "caps") + 37.0
	for q in v:
		var w: float = wide.call(q[0])
		if x + w > r.end.x:
			x = r.position.x
			n += 1
		x += w + 4.0
	var pitch := minf(r.size.y / n, 29.0)
	var h := minf(pitch - 4.0, 23.0)
	x = r.position.x
	var y := r.position.y
	for q in v:
		var d: Array = q[0]
		var w: float = wide.call(d)
		if x + w > r.end.x:
			x = r.position.x
			y += pitch
		var on: bool = d[0] == "favour" and who["favourite"]
		_press("do_" + d[0], Rect2(x, y, w, h), _label(d), d[2], d[3], _do.bind(d[0]), "red" if d[4] else ("pill_on" if on else "pill"), not q[1], d[5] if not q[1] else "")
		x += w + 4.0


func _label(d: Array) -> String:
	match d[0]:
		"give": return "GIVE HELD ITEM" if _held() is Dictionary else "GIVE..."
		"join": return "PART WAYS" if who["follows"] else "ASK TO JOIN"
	return d[1]


func _held() -> Variant:
	var b: Array = game.hud.me.get("belt", [])
	return b[int(game.hud.me.get("slot", 0))] if b.size() == 9 else null


## Can this be done? 1 yes, 0 not now, -1 it is not even a question.
func _state(k: String) -> int:
	var up: bool = not talk.is_empty() and not talk.get("hostile", false)
	var grown: bool = who["adult"]
	match k:
		"trade": return -1 if phone or not up else (1 if _can(["Trade", "Wares"]) or "Trade" in _verbs else 0)
		"give": return -1 if phone or talk.is_empty() else 1
		"hire": return -1 if not grown or talk.is_empty() else (1 if _can(["Hire"]) else 0)
		"compliment": return -1 if talk.is_empty() else (1 if _can(["Compliment"]) else 0)
		"insult": return -1 if not grown or talk.is_empty() else (1 if _can(["Insult"]) else 0)
		"flirt": return -1 if not grown or talk.is_empty() else (1 if _can(["Flirt"]) else 0)
		"join": return -1 if not grown or talk.is_empty() else (1 if _can(["Join", "Leave"]) else 0)
		"hug", "arm": return -1 if phone or not grown or talk.is_empty() else (1 if k in _moves else 0)
		"push", "strike": return 1 if k in _moves and not phone else -1
		"thoughts": return -1 if talk.is_empty() else (0 if _musing else 1)
		"inspect", "favour": return 1
		"tend": return 1 if "Tend wounds" in _verbs else -1
		"search": return 1 if "Search" in _verbs else -1
		"bind": return 1 if "Bind" in _verbs else -1
		"free": return 1 if "Set free" in _verbs else -1
	return -1


func _do(k: String) -> void:
	match k:
		"trade":
			if not _put(["Trade", "Wares"]):
				_counter_open("trade")
		"give":
			if _held() is Dictionary:
				_give(int(game.hud.me.get("slot", 0)))
			else:
				_counter_open("gift")
		"hire": _put(["Hire"])
		"compliment": _put(["Compliment"])
		"insult": _put(["Insult"])
		"flirt": _put(["Flirt"])
		"join": _put(["Join", "Leave"])
		"hug", "arm":
			var d: Dictionary = world.reach_out(id, k)
			if d.has("said"):
				game.sound("leaves_step" if d["well"] else "swish", 0.5)
				talk = world.talk_now()
				_fetch()
				_voice()
				_look()
		"push":
			world.note_deed(id, "You push %s." % who["given"])
			_leave_to(func(g, i): g.outcome(g.world.do_to(i, "Shove")))
		"strike":
			world.note_deed(id, "You go for %s." % who["given"])
			_leave_to(func(g, i): g.world.lunge(i))
		"thoughts":
			world.read_thoughts(id)
			_musing = world.musing()
			_fetch()
		"inspect":
			game.open("person", {"id": id})
		"favour":
			who["favourite"] = world.favour(id)
			game.sound("pop", 0.5)
		"tend": _leave_to(func(g, i): g.outcome(g.world.do_to(i, "Tend wounds")))
		"search": _leave_to(func(g, i): g.outcome(g.world.do_to(i, "Search")))
		"bind": _leave_to(func(g, i): g.outcome(g.world.do_to(i, "Bind")))
		"free": _leave_to(func(g, i): g.outcome(g.world.do_to(i, "Set free")))


## Some things are answered by the world and not across a table: let it go on, then do them.
func _leave_to(f: Callable) -> void:
	var g := game
	var i := id
	close()
	f.call(g, i)


func _settle(o: int, yes: bool) -> void:
	var t: String = world.answer_offer(o, yes)
	world.note_deed(id, "You agree." if yes else "You turn it down.")
	if t != "":
		game.hud.toast(t, "coin")
	game.sound("coin" if yes else "click", 0.6)
	_look()
	_fetch()


func _hand_over() -> void:
	var n: float = world.hand_in(hand["id"])
	if n > 0.0:
		world.note_deed(id, "Work done, and %.0f coins for it." % n)
		game.hud.toast("%.0f coins, as agreed." % n, "coin")
		game.sound("coin", 0.8)
	hand = {}
	_fetch()


# ------------------------------------------------------------- trade and gifts

func _counter_open(m: String) -> void:
	if mode == m:
		return
	mode = m
	goods = world.wares(id)
	_purse = goods.get("coins", 0.0)


func _counter_shut() -> void:
	if mode == "trade":
		var d: float = world.wares(id).get("coins", _purse) - _purse
		if absf(d) > 0.05:
			world.note_deed(id, "You did business, and %s %.1f coins." % ["made" if d > 0.0 else "spent", absf(d)])
	mode = ""


func _give(slot: int) -> void:
	var g: String = world.gift(id, slot)
	if g == "":
		game.hud.toast("You cannot give that away.", "gift")
		return
	game.sound("pop", 0.6)
	goods = world.wares(id)
	_fetch()
	_voice()
	_look()


func _counter(r: Rect2) -> void:
	hot("counter", r, Callable())
	Brass.window(self, r, "scales" if mode == "trade" else "gift", goods.get("name", "Trade") if mode == "trade" else "A present for %s" % who["given"])
	var q := r.position + Vector2(r.size.x - 33, 27)
	Brass.plate(self, "round", Rect2(q - Vector2(14, 14), Vector2(28, 28)), Color.WHITE.lerp(Color(1.4, 1.35, 1.2), warm("back")))
	UI.icon(self, q, "cross", 13, Brass.CREAM)
	hot("back", Rect2(q - Vector2(15, 15), Vector2(30, 30)), func(): _counter_shut(); _fetch(), "Put it all away")
	var half := (r.size.x - 58.0) * 0.5
	var y := r.position.y + 62.0
	if mode == "trade":
		Brass.text(self, Vector2(r.position.x + 22, y + 12), "%s HAS %.0f COINS" % [String(goods.get("who", "")).to_upper(), goods.get("purse", 0.0)], 12, Brass.TAN, "caps")
		_shelf(Rect2(r.position.x + 20, y + 20, half, r.end.y - y - 48), goods.get("theirs", []), false)
		Brass.text(self, Vector2(r.position.x + 40 + half, y + 12), "YOU HAVE %.1f COINS" % goods.get("coins", 0.0), 12, Brass.GOLD, "caps")
		_shelf(Rect2(r.position.x + 38 + half, y + 20, half, r.end.y - y - 48), goods.get("mine", []), true)
		Brass.text(self, Vector2(r.position.x + 22, r.end.y - 14), "Click to buy or sell one, right-click for the lot. Second-hand loses a grade.", 13, Brass.DIM)
	else:
		_shelf(Rect2(r.position.x + 20, y, r.size.x - 40, r.end.y - y - 28), goods.get("mine", []), true)
		Brass.text(self, Vector2(r.position.x + 22, r.end.y - 14), "They will remember what it was worth, and whether they needed it.", 13, Brass.DIM)


func _shelf(r: Rect2, v: Array, mine: bool) -> void:
	Brass.plate(self, "log", r)
	var px := 48.0
	var cols := int((r.size.x - 16) / (px + 6))
	var full := []
	for i in v.size():
		if v[i] is Dictionary:
			full.append(i)
	rows("mine" if mine else "theirs", r.grow_individual(-9, -8, -4, -4), ceili(full.size() / float(cols)), px + 20.0, func(row: int, b: Rect2):
		for j in cols:
			var n := row * cols + j
			if n >= full.size():
				break
			var i: int = full[n]
			var q := Rect2(b.position + Vector2(j * (px + 6), 0), Vector2(px, px))
			var k := "%s/%d" % ["mine" if mine else "theirs", i]
			Brass.plate(self, "line_on" if warm(k) > 0.3 else "line", q)
			UI.stack(self, q, v[i], world)
			if mode == "trade":
				var ok: bool = v[i]["price"] <= (goods["purse"] if mine else goods["coins"])
				Brass.text(self, Vector2(q.get_center().x, q.end.y + 13), "%.1f" % v[i]["price"], 13, Brass.GOLD if ok else Brass.RED, "strong", 1)
			if over == k:
				_card = [v[i], ""]
			hot(k, q, _swap.bind(i, mine, 1), "", _swap.bind(i, mine, 999)))
	if full.is_empty():
		Brass.text(self, r.position + Vector2(14, 24), "Nothing at all.", PX, Brass.DIM, "slant")


func _swap(i: int, mine: bool, n: int) -> void:
	if mode == "gift":
		_give(i)
		return
	var e: String = world.deal(id, i, n, mine)
	if e != "":
		game.hud.toast(e, "coin")
		game.sound("click", 0.5)
	else:
		game.sound("coin", 0.6)
	goods = world.wares(id)
