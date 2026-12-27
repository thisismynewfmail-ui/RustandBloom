extends Screen
## Face to face. Everything that has ever been said between you is on the page; under it
## there is somewhere to say more; beside it, how they are and what your hands might do.

const W := 1180.0
const H := 306.0
const ROW := 19.6
const PX := 16
const NEAR := 1.35  # no nearer than this, in metres
const SIDES := [0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5]  # ways to step back

## What can be asked, by what it is called in `talk.rs`: a few words for the chip.
const ASK := {
	"Calm": "Easy, now", "Apologise": "Apologise", "Threaten": "Threaten", "Pay": "Pay them off", "Name": "Who are you?", "Work": "Your work", "Town": "This place", "News": "Any news?", "Rumour": "Secrets", "Machines": "The machines",
	"Feelings": "How are you?", "Heal": "Treat me", "Rest": "A bed", "Tithe": "What I owe", "Job": "Work for me?", "Date": "An evening out", "Marry": "Marry me", "Child": "A child?", "Part": "Break it off", "Joke": "A joke", "Bye": "Goodbye",
	"Stow": "Put it away", "Deal": "Pay it", "Haggle": "Offer less", "PartWith": "Would you sell it?", "Best": "Your best one", "Carry": "Their weapon", "Show": "What is this?", "Advice": "About weapons", "Mark": "What happened?", "Sit": "Stay with them",
}
## The keys: name, pictogram, hostile or not, and what is said when it cannot be done.
const DO := [
	["trade", "TRADE", "scales", false, "They have nothing to trade with."],
	["give", "GIVE HELD ITEM", "gift", false, "Your hand is empty."],
	["hire", "HIRE...", "wrench", false, "First you need a bench of your own, in four walls of your own, with nobody at it."],
	["compliment", "COMPLIMENT", "bloom", false, "Once is kind. Twice is odd."],
	["insult", "INSULT", "angry", true, "They heard you the first time."],
	["flirt", "FLIRT", "heart", false, "Not with them, or not now."],
	["join", "ASK TO JOIN", "people", false, "They would not go anywhere with you just now."],
	["hug", "HUG", "joy", false, "Only with somebody grown, who is free to step back."],
	["arm", "TOUCH ARM", "hand", false, "Only with somebody grown, who is free to step back."],
	["push", "PUSH", "exit", true, ""],
	["strike", "ATTACK", "swords", true, ""],
	["thoughts", "READ THOUGHTS", "mind", false, "One thought at a time."],
	["inspect", "INSPECT", "search", false, ""],
	["favour", "FAVOURITE", "star", false, ""],
	["tend", "TEND WOUNDS", "bandage", false, ""],
	["search", "SEARCH", "bag", true, ""],
	["bind", "BIND", "cuffs", true, ""],
	["free", "SET FREE", "lock", false, ""],
]

var id := 0
var mode := ""  # "", trade, gift, yard
var yard := -1
var _lack := {}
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
var _side := 0
var _side_t := 0.0
var _side_far := 0.0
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
	game.player.nudge = Vector3.ZERO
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
	game.player.nudge = Vector3.ZERO
	if h != Vector3.ZERO and not phone:
		# give them one's whole attention, and keep their face where nothing covers it
		var cam: Camera3D = game.player.cam
		var d: Vector3 = h - cam.global_position
		if d.length() < 6.0:
			var far := Vector2(d.x, d.z).length()
			var k := 1.0 - exp(-dt * 7.0)
			var above := atan((H + 12.0) / size.y / cam.get_camera_projection().y.y)
			game.player.yaw = lerp_angle(game.player.yaw, atan2(-d.x, -d.z), k)
			game.player.pitch = lerpf(game.player.pitch, atan2(d.y, far) - above, k)
			if age < 3.0 and far < NEAR:
				_step_back(Vector3(-d.x, 0, -d.z).normalized(), far, dt)
	for f in ["like", "trust", "fear", "known"]:
		shown[f] = lerpf(shown.get(f, 0.0), _tie(f), 1.0 - exp(-dt * 4.0))


## Nose to nose one sees nothing of anybody: half a step back; or, with a wall or a table behind
## one, to whichever side gets one furthest from them.
func _step_back(back: Vector3, far: float, dt: float) -> void:
	_side_t += dt
	if _side_t > 0.3:
		if far < _side_far + 0.05:
			_side += 1  # that way it does not get any further
		_side_far = far
		_side_t = 0.0
	var from: Vector3 = world.player_spot()
	var ways := []
	for a: float in SIDES:
		var way := back.rotated(Vector3.UP, a)
		var room := NEAR
		for y: float in [0.4, 1.0, 1.6]:
			room = minf(room, world.clear_to(from + Vector3(0, y, 0), way, NEAR + 0.32) - 0.32)
		var ground: float = world.clear_to(from + way * maxf(room, 0.0) + Vector3(0, 0.6, 0), Vector3.DOWN, 1.6)
		if room > 0.06 and ground > 0.05 and ground < 1.2:
			ways.append([(back * far + way * room).length() - absf(a) * 0.06, way])
	ways.sort_custom(func(p, q): return p[0] > q[0])
	if ways.size() > 0 and ways[_side % ways.size()][0] > far + 0.04:
		game.player.nudge = ways[_side % ways.size()][1] * clampf((NEAR - far) * 2.0, 0.2, 0.7)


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
		var look := ["text", Color("dcfff3")]
		match e["by"]:
			"you": s = "You: %s" % s
			"them":
				s = "%s: %s" % [given, s]
				look[1] = UI.GLOW
			"mind":
				s = "(%s is thinking: \"%s\")" % [given, s]
				look = ["text", UI.ICE]
			"deed": look = ["text", UI.AMBER]
		for l in Screen.fold(s, UI.font(look[0]), PX, wide):
			_rows.append({"text": l, "font": look[0], "tone": look[1], "i": i})
	_new = 0
	_telling = 0.0
	if log.size() > 0 and log[-1]["by"] == "them" and not first:
		for r in _rows:
			if r.get("i", -1) == log.size() - 1:
				_new += String(r["text"]).length()
	_back = 0


## Between the dial on the left and the body on the right.
func _box() -> Rect2:
	var room := size.x - 452.0
	var w := minf(W, room)
	var t := 1.0 - pow(1.0 - clampf(age / 0.24, 0.0, 1.0), 3.0)
	return Rect2(234.0 + (room - w) * 0.5, size.y - H - 12.0 + (1.0 - t) * 40.0, w, H)


## The glass inside the frame.
func _glass() -> Rect2:
	return UI.inside(_box())


func _page() -> Rect2:
	var q := _glass()
	return Rect2(q.position + Vector2(0, 37), Vector2(roundf(q.size.x * 0.52), 140))


func paint() -> void:
	if who.is_empty():
		return
	modulate.a = clampf(age / 0.14, 0.0, 1.0)
	var r := UI.snap(_box())
	hot("window", r, Callable())
	var angry: bool = talk.get("hostile", false)
	UI.window(self, r, "Call" if phone else "Talk", "phone" if phone else "speech", "lamp_red" if angry else ("lamp_ice" if talk.get("waiting", false) or _musing else "lamp_green"), 0.86 + 0.14 * sin(age * 2.1))
	shut_key("shut", r, close, "Leave it there")
	# who it is, and what they are about
	var p := _page()
	var top := Rect2(p.position - Vector2(0, 37), Vector2(p.size.x, 30))
	UI.card(self, top, UI.CARD if not angry else UI.WINE)
	UI.lit(self, top.position + Vector2(12, 21), who["name"], 18, UI.GLOW if not angry else UI.RED, "label", 0, top.size.x * 0.55)
	var s := sentence(who["status"])
	var x := UI.width(who["name"], 18, "label") + 28.0
	UI.text(self, Vector2(top.end.x - 10, top.position.y + 20), s, 15, UI.TEXT if not angry else Color("ffc2cc"), "text", 2, top.size.x - x - 12.0)
	_said(p)
	_talk_row(r)
	_beside(Rect2(p.end.x + 18, top.position.y, _glass().end.x - p.end.x - 18, _glass().size.y))
	if mode != "":
		_counter(Rect2(r.position.x, r.position.y - 372, r.size.x, 360))
	elif _tip == "" and _off != "":
		_tip = _off
	_off = ""


func _said(r: Rect2) -> void:
	UI.card(self, r, UI.CARD_LOW, UI.EDGE)
	UI.scan(self, r)
	_hot.append([r, "page", Callable(), Callable(), "", Transform2D.IDENTITY])
	var fit := int((r.size.y - 8.0) / ROW)
	_back = clampi(_back, 0, maxi(_rows.size() - fit, 0))
	var from := maxi(_rows.size() - fit - _back, 0)
	var waiting: bool = talk.get("waiting", false) or _musing
	if waiting and _back == 0 and _rows.size() >= fit:
		from += 1
	var y := r.position.y + 20.0
	var left := int(_telling) if _new > 0 and _telling < _new else 1 << 30
	for i in range(from, mini(from + fit, _rows.size())):
		var e: Dictionary = _rows[i]
		if e.has("when"):
			var s: String = String(e["text"]).to_upper()
			var w := UI.width(s, 12, "label")
			var c := r.get_center().x
			for m in [-1.0, 1.0]:
				UI.hair(self, Rect2(c + m * (w * 0.5 + 8) - (90.0 if m < 0.0 else 0.0), y - 5, 90, 1), UI.FAINT)
			UI.text(self, Vector2(c, y - 1), s, 12, UI.DIM, "label", 1)
		else:
			var s: String = e["text"]
			var newest: bool = e["i"] == log.size() - 1 and left < 1 << 30
			if newest:
				var n := s.length()
				s = s.substr(0, maxi(left, 0))
				left -= n
			UI.text(self, Vector2(r.position.x + 12, y), s, PX, e["tone"], e["font"])
			if newest and left < 0 and left > -String(e["text"]).length():
				draw_rect(Rect2(r.position.x + 13 + UI.width(s, PX, e["font"]), y - 11, 7, 13), Color(e["tone"], 0.7))
		y += ROW
	if _rows.is_empty():
		UI.text(self, r.position + Vector2(12, 21), "%s cannot answer you." % who["given"] if talk.is_empty() else "%s looks at you, and waits." % who["given"], PX, UI.DIM)
		y += ROW
	if waiting:
		for i in 3:
			var k := maxf(sin(age * 6.0 - i * 0.9), 0.0)
			draw_rect(Rect2(r.position.x + 13 + i * 12, y - 9, 7, 7), Color(UI.GLOW, 0.20 + 0.75 * k))
	if _rows.size() > fit:
		var t := Rect2(r.end.x - 9, r.position.y + 5, 6, r.size.y - 10)
		draw_rect(t, Color(0, 0, 0, 0.6))
		var k := maxf(t.size.y * fit / _rows.size(), 16.0)
		UI.plate(self, "cap", Rect2(t.position.x, t.position.y + (t.size.y - k) * (1.0 - float(_back) / (_rows.size() - fit)), 6, k))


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


## A few words on a small key: lit from behind, or amber when it is a hard thing to say.
func _chip(b: Rect2, s: String, on: bool, hard: bool) -> void:
	draw_rect(b, UI.CARD_HIGH if on else (Color("3a2006") if hard else UI.CARD))
	UI.frame(self, b, UI.ICE if on else (UI.AMBER.darkened(0.45) if hard else UI.EDGE), 1.0)
	UI.text(self, Vector2(b.get_center().x, b.get_center().y + 5), s, 14, Color("dffaff") if on else (Color("ffd08a") if hard else UI.TEXT), "bold", 1)


func _talk_row(_r: Rect2) -> void:
	var p := _page()
	var y := p.end.y + 7.0
	var over_: bool = talk.get("over", false)
	var v := _chips() if not over_ else []
	_first = clampi(_first, 0, maxi(v.size() - 1, 0))
	var x := p.position.x
	var shut_at := v.size()
	for i in range(_first, v.size()):
		var w := UI.width(v[i]["text"], 14, "bold") + 20.0
		if x + w > p.end.x - (28.0 if i < v.size() - 1 else 0.0):
			shut_at = i
			break
		var k := "c%d" % v[i]["at"]
		var b := Rect2(x, y, w, 23)
		_chip(b, v[i]["text"], warm(k) > 0.3, v[i]["hard"])
		hot(k, b, _say.bind(v[i]["at"]), v[i]["tip"])
		x += w + 5.0
	if shut_at < v.size() or _first > 0:
		var b := Rect2(p.end.x - 24, y, 24, 23)
		UI.plate(self, "gkey_hot" if warm("more") > 0.3 else "gkey", b)
		UI.icon(self, b.get_center(), "arrow" if shut_at < v.size() else "back", 12)
		hot("more", b, func(): _first = shut_at if shut_at < v.size() else 0, "More to ask" if shut_at < v.size() else "Back to the first of them")
	var f := Rect2(p.position.x, y + 31, p.size.x - 104, 36)
	if talk.is_empty() or over_:
		UI.card(self, f, UI.CARD_LOW, UI.FAINT)
		UI.text(self, f.position + Vector2(12, 24), "That is all there is to say, for now." if over_ else "They cannot hear you.", 15, UI.DIM, "mono")
	else:
		var on := typing()
		UI.card(self, f, UI.BLACK, UI.GLOW if on else UI.EDGE)
		UI.lit(self, f.position + Vector2(9, 24), ">", 16, UI.GLOW if on else UI.DIM, "mono")
		field("say", Rect2(f.position + Vector2(14, 1), f.size - Vector2(16, 2)), words, func(t): words = t, "Say something to %s..." % who["name"], false, _type, {"bare": true, "font": UI.font("mono"), "size": 16, "tone": Color("dcfff3"), "faint": UI.DIM})
	var say := Rect2(f.end.x + 8, f.position.y, 96, 36)
	if over_:
		_press("say_it", say, "LEAVE", "exit", close, "akey")
	else:
		_press("say_it", say, "SAY", "speech", _type, "akey", talk.is_empty() or talk.get("waiting", false))


## A key to press on.
func _press(k: String, r: Rect2, label: String, icon: String, fn: Callable, plate := "gkey", off := false, tip := "") -> void:
	var w := warm(k) > 0.3
	var on := plate == "gkey_on"
	var q := r
	if _down == k and not off:
		q.position.y += 1.0
	UI.plate(self, "gkey_off" if off else (plate if on else plate + ("_hot" if w else "")), q)
	var ink: Color = Color("2c7a64") if off else (Color("00221a") if on else ({"akey": Color("fff0d0"), "rkey": Color("ffd4da")}.get(plate, Color("d6f4ff") if w else UI.GLOW)))
	var fs := 13 if q.size.y < 30 else 16
	var px := minf(q.size.y * 0.56, 19.0)
	var tw := UI.width(label, fs, "label")
	var x := q.get_center().x - (tw + (px + 6.0 if icon != "" else 0.0)) * 0.5
	if icon != "":
		UI.icon(self, Vector2(x + px * 0.5, q.get_center().y), icon, px, ink)
		x += px + 6.0
	UI.text(self, Vector2(x, q.get_center().y + fs * 0.36), label, fs, ink, "label")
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
	elif talk.has("yard"):
		yard = int(talk["yard"])
		_lack = world.council()
		_counter_open("yard")
	elif talk.has("rent"):
		game.shut(self)
		game.open("sleep", {"rent": true})
		return
	if talk.has("say"):
		game.hud.toast(talk["say"], "hammer")
	if talk.has("paid"):
		game.hud.toast("%.0f coins change hands." % talk["paid"], "coin")
	if talk.has("stow"):
		# what frightened them goes back where it hangs
		world.belt(talk["stow"])
		game.hud.me["slot"] = talk["stow"]
	_look()


## Hear the last of it, if it was they who spoke.
func _voice() -> void:
	if log.size() > 0 and log[-1]["by"] == "them":
		game.ears.speak({"who": id, "text": log[-1]["text"], "at": world.head_of(id) if not phone else game.player.cam.global_position, "loud": 1.0})


# ------------------------------------------------------------- how they are, and what one can do

func _beside(r: Rect2) -> void:
	var half := (r.size.x - 18.0) * 0.5
	var i := 0
	for f in [["LIKING", "like", true], ["TRUST", "trust", true], ["FAMILIAR", "known", false], ["FEAR", "fear", false]]:
		var at := r.position + Vector2((i % 2) * (half + 18.0), (i / 2) * 20)
		var v: float = shown.get(f[1], 0.0)
		UI.text(self, at + Vector2(0, 13), f[0], 12, UI.TEXT, "label")
		_scale(Rect2(at + Vector2(70, 2), Vector2(half - 106, 13)), v, f[1], f[2])
		UI.lit(self, at + Vector2(half, 13), str(roundi(v * 100.0)), 14, UI.GLOW if v >= 0.0 and f[1] != "fear" else UI.RED, "label", 2)
		i += 1
	# whatever is uppermost in them
	var x := r.position.x
	var y := r.position.y + 45.0
	for c in _uppermost():
		var w := UI.width(c[0], 14, "bold") + 18.0
		if x + w > r.end.x:
			break
		_chip(Rect2(x, y, w, 22), c[0], false, c[1])
		x += w + 5.0
	_note(Rect2(r.position.x, r.position.y + 74, r.size.x, 32))
	_buttons(Rect2(r.position.x, r.position.y + 114, r.size.x, r.size.y - 114))


## A gauge that can go below nothing: then it starts in the middle.
func _scale(r: Rect2, v: float, what: String, mid: bool) -> void:
	if not mid:
		UI.bar(self, r, v, "red" if what == "fear" else "ice")
		return
	UI.inset(self, r)
	var c := r.get_center().x
	var w := v * r.size.x * 0.5
	if absf(w) > 0.8:
		var col := UI.GLOW if v >= 0.0 else UI.RED
		var q := Rect2(minf(c, c + w), r.position.y + 1.5, absf(w), r.size.y - 3.0)
		draw_rect(q, col.darkened(0.45))
		draw_rect(q.grow_individual(0, -3.0, 0, -3.0), col.darkened(0.12))
		UI.hair(self, Rect2(q.position.x, r.get_center().y - 0.6, q.size.x, 1.2), col.lightened(0.6))
	UI.hair(self, Rect2(c - 0.6, r.position.y - 2.0, 1.2, r.size.y + 4.0), UI.SILVER)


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
	var icon := "watch"
	var s := "Everything stands still while you talk."
	var tone := UI.TEXT
	var room := r.size.x - 46.0
	var back := UI.ROW
	if asks.size() > 0:
		var o: Dictionary = asks[0]
		icon = "coin"
		s = o["text"]
		tone = UI.AMBER
		room -= 168.0
	elif not hand.is_empty():
		icon = "check"
		s = hand["terms"]
		tone = UI.AMBER
		room -= 142.0
	elif talk.get("hostile", false):
		icon = "warn"
		tone = Color("ffb0bc")
		back = UI.WINE
		s = "They mean to hurt you. Talk them round, or get ready."
	elif talk.is_empty():
		icon = "skull" if not who["alive"] else "moon"
		s = "%s is dead: %s." % [who["given"], who["cause"]] if not who["alive"] else "%s does not know you are there." % who["given"]
	draw_rect(r, back)
	draw_rect(Rect2(r.position, Vector2(3, r.size.y)), tone)
	var it: Dictionary = asks[0].get("item", {}) if asks.size() > 0 else {}
	if it.has("id"):
		# what is being talked about, and all there is to know of it for whoever points at it
		var b := Rect2(r.position + Vector2(6, 2), Vector2(28, 28))
		UI.slot(self, b, false, false)
		UI.stack(self, b, it, world)
		if Rect2(r.position, Vector2(room + 36.0, r.size.y)).has_point(mouse):
			_card = [it, ""]
	else:
		UI.icon(self, r.position + Vector2(20, r.size.y * 0.5), icon, 17, tone)
	UI.text(self, r.position + Vector2(40 if it.has("id") else 36, r.size.y * 0.5 + 5.5), s, 15, tone, "text", 0, room)
	if asks.size() > 0:
		_press("yes", Rect2(r.end.x - 164, r.position.y + 3, 78, 26), "AGREE", "", _settle.bind(asks[0]["id"], true), "akey")
		_press("no", Rect2(r.end.x - 82, r.position.y + 3, 79, 26), "REFUSE", "", _settle.bind(asks[0]["id"], false), "rkey")
	elif not hand.is_empty():
		_press("done", Rect2(r.end.x - 136, r.position.y + 3, 133, 26), "DONE (%.0f)" % hand["pay"], "coin", _hand_over, "akey")


func _buttons(r: Rect2) -> void:
	var v := []
	for d in DO:
		var st := _state(d[0])
		if st >= 0:
			v.append([d, st == 1])
	# how many rows would they make? Fit them in whatever room there is
	var wide := func(d: Array) -> float: return UI.width(_label(d), 13, "label") + 42.0
	var lines := [[]]
	var x := 0.0
	for q in v:
		var w: float = wide.call(q[0])
		if x + w > r.size.x and lines[-1].size() > 0:
			lines.append([])
			x = 0.0
		lines[-1].append(q)
		x += w + 5.0
	var pitch := minf((r.size.y + 4.0) / lines.size(), 34.0)
	var h := pitch - 5.0
	for j in lines.size():
		# each row is as long as the one above it
		var sum := -5.0
		for q in lines[j]:
			sum += float(wide.call(q[0])) + 5.0
		var more: float = minf((r.size.x - sum) / lines[j].size(), 26.0)
		x = r.position.x
		for q in lines[j]:
			var d: Array = q[0]
			var w: float = float(wide.call(d)) + more
			var on: bool = d[0] == "favour" and who["favourite"]
			_press("do_" + d[0], Rect2(x, r.position.y + j * pitch, w, h), _label(d), d[2], _do.bind(d[0]), "rkey" if d[3] else ("gkey_on" if on else "gkey"), not q[1], d[4] if not q[1] else "")
			x += w + 5.0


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
	r = UI.snap(r)
	hot("counter", r, Callable())
	var q := UI.window(self, r, {"trade": "Trade", "yard": "The common yard"}.get(mode, "Present"), {"trade": "scales", "yard": "hammer"}.get(mode, "gift"))
	shut_key("back", r, func(): _counter_shut(); _fetch(), "Put it all away")
	var half := (q.size.x - 18.0) * 0.5
	if mode == "trade":
		for m in 2:
			var c := Rect2(q.position.x + m * (half + 18.0), q.position.y, half, 32)
			UI.card(self, c)
			UI.lit(self, c.position + Vector2(12, 22), String(goods.get("name", "Trade")) if m == 0 else "What you carry", 16, UI.GLOW, "label", 0, half - 150)
			UI.icon(self, Vector2(c.end.x - 20, c.get_center().y), "coin", 19, UI.AMBER)
			UI.lit(self, Vector2(c.end.x - 36, c.position.y + 22), "%.1f" % goods.get("purse" if m == 0 else "coins", 0.0), 17, UI.AMBER, "label", 2)
			_shelf(Rect2(c.position.x, c.end.y + 8, half, q.end.y - c.end.y - 34), goods.get("theirs" if m == 0 else "mine", []), m == 1)
		UI.text(self, Vector2(q.position.x + 2, q.end.y - 4), "Click to buy or sell one, right-click for the lot. Second-hand loses a grade.", 15, UI.DIM)
	elif mode == "yard":
		UI.prompt(self, Rect2(q.position, Vector2(q.size.x, 32)), "For the yard at %s" % _lack.get("name", "the town"))
		_shelf(Rect2(q.position.x, q.position.y + 40, half, q.size.y - 66), goods.get("mine", []), true)
		var c := Rect2(q.position.x + half + 18.0, q.position.y + 40, half, q.size.y - 66)
		UI.card(self, c, UI.ROW_LOW, Color("2c2f42"))
		var y := c.position.y + 22
		var none := true
		for s in _lack.get("sites", []):
			none = false
			UI.lit(self, Vector2(c.position.x + 12, y), String(s["name"]).capitalize(), 16, UI.GLOW, "label", 0, half - 90)
			UI.text(self, Vector2(c.end.x - 12, y), "%d%%" % int(s["done"] * 100.0), 15, UI.AMBER, "label", 2)
			y += 18
			for l in UI.flow("Still wants " + s["need"] if s["need"] != "" else "Has everything it needs", 15, half - 24).slice(0, 4):
				UI.text(self, Vector2(c.position.x + 12, y), l, 15, UI.TEXT)
				y += 16
			if s["short"] != "":
				for l in UI.flow("There is none left of: " + s["short"], 15, half - 24).slice(0, 2):
					UI.text(self, Vector2(c.position.x + 12, y), l, 15, UI.ROSE)
					y += 16
			y += 8
			if y > c.end.y - 60:
				break
		if none:
			UI.text(self, Vector2(c.position.x + 12, y), "Nothing is being built. Something would be,", 15, UI.DIM)
			UI.text(self, Vector2(c.position.x + 12, y + 17), "if there were anything to build it with.", 15, UI.DIM)
		UI.text(self, Vector2(q.position.x + 2, q.end.y - 4), "Click to hand over one, right-click for all of it. Timber, stone, brick, glass and metal go into what is being built; food goes round.", 15, UI.DIM)
	else:
		UI.prompt(self, Rect2(q.position, Vector2(q.size.x, 32)), "A present for %s" % who["given"])
		_shelf(Rect2(q.position.x, q.position.y + 40, q.size.x, q.size.y - 66), goods.get("mine", []), true)
		UI.text(self, Vector2(q.position.x + 2, q.end.y - 4), "They will remember what it was worth, and whether they needed it.", 15, UI.DIM)


func _shelf(r: Rect2, v: Array, mine: bool) -> void:
	UI.card(self, r, UI.ROW_LOW, Color("2c2f42"))
	var px := 50.0
	var cols := int((r.size.x - 22) / (px + UI.GAP))
	var full := []
	for i in v.size():
		if v[i] is Dictionary:
			full.append(i)
	var foot := 20.0 if mode == "trade" else UI.GAP
	rows("mine" if mine else "theirs", r.grow_individual(-10, -10, -6, -4), ceili(full.size() / float(cols)), px + foot + 2.0, func(row: int, b: Rect2):
		for j in cols:
			var n := row * cols + j
			if n >= full.size():
				break
			var i: int = full[n]
			var q := Rect2(b.position + Vector2(j * (px + UI.GAP), 0), Vector2(px, px))
			var k := "%s/%d" % ["mine" if mine else "theirs", i]
			UI.slot(self, q, false, warm(k) > 0.3)
			UI.stack(self, q, v[i], world)
			if mode == "trade":
				var ok: bool = v[i]["price"] <= (goods["purse"] if mine else goods["coins"])
				UI.text(self, Vector2(q.get_center().x, q.end.y + 16), ("%.1f" if v[i]["price"] < 999.5 else "%.0f") % v[i]["price"], 13, UI.AMBER if ok else UI.RED, "label", 1)
			if over == k:
				_card = [v[i], ""]
			hot(k, q, _swap.bind(i, mine, 1), "", _swap.bind(i, mine, 999)))
	if full.is_empty():
		UI.text(self, r.position + Vector2(14, 26), "Nothing at all.", PX, UI.DIM)


func _swap(i: int, mine: bool, n: int) -> void:
	if mode == "gift":
		_give(i)
		return
	if mode == "yard":
		var v: Dictionary = goods["mine"][i]
		var said: String = world.donate(yard, int(v["id"]), mini(n, int(v["n"])))
		if said == "":
			game.hud.toast("They have no use for that here.", "hammer")
			game.sound("click", 0.5)
		else:
			game.hud.toast("%s%s." % [said.left(1).to_upper(), said.substr(1)], "hammer")
			game.sound("pop", 0.6)
			_lack = world.council()
		goods = world.wares(id)
		return
	var e: String = world.deal(id, i, n, mine)
	if e != "":
		game.hud.toast(e, "coin")
		game.sound("click", 0.5)
	else:
		game.sound("coin", 0.6)
	goods = world.wares(id)
