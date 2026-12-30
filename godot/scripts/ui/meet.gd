extends Screen
## Face to face. Everything that has ever been said between you is on the page; under it
## there is somewhere to say more; beside it, how they are and what your hands might do.

const W := 1180.0
const H := 306.0
const ROW := 19.6
const PX := 16
const NEAR := 1.35  # no nearer than this, in metres
const SIDES := [0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5]  # ways to step back
const COUNTER := 360.0  # how high the counter is that stands on it while things change hands
const WHO := preload("res://scripts/ui/person.gd")  # the pictures of feelings, and a few brushes

# whose words they are, and the words themselves: as on the left edge of the page
const YOU := Color("ffb95e")
const THEM := Color("7fe3f7")
const INK := Color("d4efe8")

## What can be asked, by what it is called in `talk.rs`: a few words for the chip.
const ASK := {
	"Calm": "Easy, now", "Apologise": "Apologise", "Threaten": "Threaten", "Pay": "Pay them off", "Name": "Who are you?", "Work": "Your work", "Town": "This place", "News": "Any news?", "Rumour": "Secrets", "Machines": "The machines",
	"Feelings": "How are you?", "Heal": "Treat me", "Rest": "A bed", "Tithe": "What I owe", "Job": "Work for me?", "Date": "An evening out", "Marry": "Marry me", "Child": "A child?", "Part": "Break it off", "Joke": "A joke", "Bye": "Goodbye",
	"Stow": "Put it away", "Deal": "Pay it", "Haggle": "Offer less", "PartWith": "Would you sell it?", "Best": "Your best one", "Carry": "Their weapon", "Show": "What is this?", "Advice": "About weapons", "Mark": "What happened?", "Sit": "Stay with them",
	# to one of those who were made (`life/coax.rs`), and to those who have one
	"Make": "What are you?", "Whose": "Whose are you?", "Before": "Before this", "Hurts": "Does it hurt?", "Want": "What do you want?", "Set": "Set down", "Vouch": "I'll answer for it", "Danger": "It isn't safe here", "NoOrder": "It isn't an order", "Return": "I'll bring you back",
	"Mend": "I'll see to it", "Fit": "Put it on", "Off": "Switch off", "Wake": "Switch on", "Quiet": "Be quiet", "Free": "Tear up the papers", "Cost": "What do you cost?", "Buy": "Buy", "SellOne": "Would you sell?", "Theirs": "About theirs", "Defend": "There's somebody in there", "Decry": "They're only things", "Androids": "The androids", "Face": "Who is this?", "WhoseWas": "Whose was this?", "GiveBack": "Give it back",
}
## The keys, line by line as they stand together: name, word, picture (`world/emblem.rs`, or a flat
## one of `glyph.rs` where nothing painted fits), hostile or not, which line it belongs to, and what
## is said when it cannot be done.
const DO := [
	["trade", "TRADE", "coin", false, 0, "They have nothing to trade with."],
	["give", "GIVE HELD ITEM", "gift", false, 0, "Your hand is empty."],
	["hire", "HIRE...", "toolbox", false, 0, "First you need a bench of your own, in four walls of your own, with nobody at it."],
	["compliment", "COMPLIMENT", "spring", false, 1, "Once is kind. Twice is odd."],
	["insult", "INSULT", "storm", true, 1, "They heard you the first time."],
	["flirt", "FLIRT", "heart", false, 1, "Not with them, or not now."],
	["join", "ASK TO JOIN", "newcomer", false, 1, "They would not go anywhere with you just now."],
	["hug", "HUG", "fun", false, 2, "Only with somebody grown, who is free to step back."],
	["arm", "TOUCH ARM", "palm", false, 2, "Only with somebody grown, who is free to step back."],
	["push", "PUSH", "figure", true, 2, ""],
	["strike", "ATTACK", "foes", true, 2, ""],
	["tend", "TEND WOUNDS", "medkit", false, 3, ""],
	["lift", "PICK UP", "palm", false, 3, "Only a head can be carried, or a head on a trunk."],
	["mend", "MEND", "part", false, 3, "At an android factory. A machine there finds every part one has brought."],
	["search", "SEARCH", "box", true, 3, ""],
	["bind", "BIND", "cuffs", true, 3, ""],
	["free", "SET FREE", "wings", false, 3, ""],
	["thoughts", "READ THOUGHTS", "bulb", false, 4, "One thought at a time."],
	["parts", "PARTS", "droid", false, 4, ""],
	["inspect", "INSPECT", "lens", false, 4, ""],
	["favour", "FAVOURITE", "spark", false, 4, ""],
]

var id := 0
var mode := ""  # "", trade, gift, yard
var yard := -1
var _lack := {}
var who := {}
var _body := {}  # and of an android, all there is to know of what it is made of
var talk := {}
var goods := {}
var shown := {}  # eased meters
var words := ""
var phone := false
var within := ""  # what they have been made into: then there is nobody to be seen, and what one can do is talk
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


func begin(o: Dictionary) -> void:
	stops = true
	id = o["id"]
	phone = o.get("phone", false)
	who = world.person(id)
	if who.is_empty():
		close.call_deferred()
		return
	within = who.get("within", "")
	world.hold(id, true)
	var wire := phone
	phone = phone or within != ""
	_look()
	if phone or "Talk" in _verbs:
		talk = world.talk_open(id, wire)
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
	_body = world.droid(id) if who["droid"] else {}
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
	if h != Vector3.ZERO and not phone and id != game.player.bears():
		# give them one's whole attention, and keep their face where nothing covers it. (Whoever is between one's hands is held up to one's
		# own face, and goes where that goes)
		var cam: Camera3D = game.player.cam
		var d: Vector3 = h - cam.global_position
		if d.length() < 6.0:
			var far := Vector2(d.x, d.z).length()
			var k := 1.0 - exp(-dt * 7.0)
			var cover := H + 12.0 + (COUNTER + 12.0 if mode != "" else 0.0)
			var above := atan(cover / size.y / cam.get_camera_projection().y.y)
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
		var lead := ""
		var tone := INK
		match e["by"]:
			"you": lead = "You:"
			"them": lead = "%s:" % given
			"mind":
				s = "(%s is thinking: \"%s\")" % [given, s]
				tone = UI.ICE
			"deed": tone = UI.AMBER
		for l in Screen.fold(s if lead == "" else "%s %s" % [lead, s], UI.font("text"), PX, wide):
			_rows.append({"text": l, "tone": tone, "i": i, "lead": lead, "mine": e["by"] == "you"})
			lead = ""  # (only where they begin to speak)
	_new = 0
	_telling = 0.0
	if log.size() > 0 and log[-1]["by"] == "them" and not first:
		for r in _rows:
			if r.get("i", -1) == log.size() - 1:
				_new += String(r["text"]).length()
	_back = 0


## Along the foot of the page: the consoles have gone, for there is somebody to look at.
func _box() -> Rect2:
	var w := minf(W, size.x - 40.0)
	var t := 1.0 - pow(1.0 - clampf(age / 0.24, 0.0, 1.0), 3.0)
	return Rect2((size.x - w) * 0.5, size.y - H - 12.0 + (1.0 - t) * 40.0, w, H)


## The glass inside the frame.
func _glass() -> Rect2:
	return UI.inside(_box())


func _page() -> Rect2:
	var q := _glass()
	return Rect2(q.position + Vector2(0, 46), Vector2(roundf(q.size.x * 0.52), 140))


func paint() -> void:
	if who.is_empty():
		return
	modulate.a = clampf(age / 0.14, 0.0, 1.0)
	var r := UI.snap(_box())
	hot("window", r, Callable())
	var angry: bool = talk.get("hostile", false) or not who["alive"]
	UI.window(self, r, "Call" if phone and within == "" else "Talk", "handset" if phone and within == "" else "talk", "lamp_red" if angry else ("lamp_ice" if talk.get("waiting", false) or _musing else "lamp_green"), 0.86 + 0.14 * sin(age * 2.1))
	shut_key("shut", r, close, "Leave it there")
	var p := _page()
	_name(Rect2(p.position - Vector2(0, 46), Vector2(p.size.x, 40)), angry)
	_said(p)
	_talk_row(r)
	_beside(Rect2(p.end.x + 18, _glass().position.y, _glass().end.x - p.end.x - 18, _glass().size.y))
	if mode != "":
		_counter(Rect2(r.position.x, r.position.y - COUNTER - 12.0, r.size.x, COUNTER))


## Who it is, how they feel, and what they are about.
func _name(r: Rect2, angry: bool) -> void:
	r = UI.snap(r)
	draw_rect(r, UI.WINE if angry else WHO.LINE)
	UI.hair(self, Rect2(r.position.x, r.end.y - 1.0, r.size.x, 1.0), Color(UI.RED if angry else UI.GLOW, 0.16))
	var q := UI.snap(Rect2(r.position + Vector2(5, 5), Vector2(30, 30)))
	draw_rect(q, UI.BLACK)
	UI.frame(self, q, Color("6a1026") if angry else Color("0a4a3a"), 1.0)
	var feels: String = WHO.FEELS.get(who["mood"], "fair") if who["alive"] else "bounty"
	UI.sign_at(self, q.get_center(), feels, 22.0, WHO.tone_of(feels))
	# (nobody asks an android how old it is. What is asked is what it is)
	var s := "%s, %d" % [sentence(who["role"]), int(who["age"])] if not who["droid"] else "%s, %s" % [sentence(who["what"]), who["model"]]
	var w := UI.width(s, 13)
	UI.text(self, Vector2(r.end.x - 10, r.position.y + 17), s, 13, WHO.SUB if not angry else Color("ff9db2"), "text", 2)
	UI.lit(self, r.position + Vector2(44, 18), who["name"], 17, UI.GLOW if not angry else UI.RED.lightened(0.15), "label", 0, r.size.x - w - 70.0)
	UI.text(self, r.position + Vector2(44, 34), sentence(who["status"]), 13, WHO.SUB if not angry else Color("ffc2cc"), "text", 0, r.size.x - 54.0)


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
			var lead := String(e["lead"]).left(s.length())
			var x := r.position.x + 12.0
			if lead != "":
				UI.text(self, Vector2(x, y), lead, PX, YOU if e["mine"] else THEM)
				x += UI.width(lead, PX)
			UI.text(self, Vector2(x, y), s.substr(lead.length()), PX, e["tone"])
			if newest and left < 0 and left > -String(e["text"]).length():
				draw_rect(Rect2(r.position.x + 13 + UI.width(s, PX), y - 11, 7, 13), Color(e["tone"], 0.7))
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
	var last := []  # what there is to ask people about androids: behind all the rest, which keeps the keys it had
	var c: Array = talk.get("choices", [])
	for i in c.size():
		if c[i].get("chip", "") != "":
			# (what somebody can be had to do who is in a till or a lamp, and what there is to say in a scrap works: the words for the chip come along with it)
			v.append({"text": c[i]["chip"], "tip": c[i]["text"], "at": i, "hard": false})
		elif ASK.has(c[i]["ask"]):
			var s: String = ASK[c[i]["ask"]]
			if c[i]["odds"] >= 0.0:
				s += "  %d%%" % int(c[i]["odds"] * 100)
			var to: Array = last if c[i]["ask"] in ["Theirs", "SellOne", "Androids", "Defend", "Decry", "Face", "WhoseWas", "GiveBack"] else v
			to.append({"text": s, "tip": c[i]["text"], "at": i, "hard": c[i]["ask"] in ["Calm", "Apologise", "Threaten", "Pay", "Stow"]})
	return v + last


## A few words on a small key: lit from behind, or amber when it is a hard thing to say.
func _chip(b: Rect2, s: String, on: bool, hard: bool) -> void:
	b = UI.snap(b)
	draw_rect(b.grow(1.0), Color("04110d"))
	if hard:
		UI.ramp(self, b, Color("6a3c0a") if on else Color("4a2a08"), Color("4a2806") if on else Color("2c1804"))
	else:
		UI.ramp(self, b, Color("006850") if on else Color("004a39"), Color("004b39") if on else Color("003327"))
	UI.frame(self, b, Color("8fd8f2") if on else (Color("8a5516") if hard else Color("0c7a5c")), 1.0)
	UI.text(self, Vector2(b.get_center().x, b.get_center().y + 5), s, 14, Color("dffaff") if on else (Color("ffd08a") if hard else Color("6fe0bc")), "bold", 1)


func _talk_row(_r: Rect2) -> void:
	var p := _page()
	var y := p.end.y + 7.0
	var over_: bool = talk.get("over", false)
	var v := _chips() if not over_ else []
	_first = clampi(_first, 0, maxi(v.size() - 1, 0))
	var x := p.position.x + 1.0
	var shut_at := v.size()
	for i in range(_first, v.size()):
		var w := UI.width(v[i]["text"], 14, "bold") + 20.0
		if x + w > p.end.x - (30.0 if i < v.size() - 1 or _first > 0 else 0.0):
			shut_at = i
			break
		var k := "c%d" % v[i]["at"]
		var b := Rect2(x, y, w, 23)
		_chip(b, v[i]["text"], warm(k) > 0.3, v[i]["hard"])
		hot(k, b, _say.bind(v[i]["at"]), v[i]["tip"])
		x += w + 5.0
	if shut_at < v.size() or _first > 0:
		var b := Rect2(p.end.x - 25, y, 25, 23)
		UI.plate(self, "gkey_hot" if warm("more") > 0.3 else "gkey", b)
		UI.icon(self, b.get_center(), "arrow" if shut_at < v.size() else "back", 12)
		hot("more", b, func(): _first = shut_at if shut_at < v.size() else 0, "More to ask" if shut_at < v.size() else "Back to the first of them")
	var f := UI.snap(Rect2(p.position.x, y + 31, p.size.x - 104, 36))
	draw_rect(f, UI.BLACK)
	if talk.is_empty() or over_:
		UI.frame(self, f, Color("2a3335"), 1.0)
		UI.text(self, f.position + Vector2(12, 24), "That is all there is to say, for now." if over_ else "They cannot hear you.", 15, UI.DIM, "mono", 0, f.size.x - 24)
	else:
		var on := typing()
		UI.frame(self, f, UI.EDGE if on else Color("3f4a4c"), 1.0)
		UI.lit(self, f.position + Vector2(9, 24), ">", 16, UI.GLOW if on else UI.DIM, "mono")
		field("say", Rect2(f.position + Vector2(14, 1), f.size - Vector2(16, 2)), words, func(t): words = t, "Say something to %s..." % who["given"], false, _type, {"bare": true, "font": UI.font("mono"), "size": 16, "tone": Color("dcfff3"), "faint": UI.DIM})
	var say := Rect2(f.end.x + 8, f.position.y, 96, 36)
	if over_:
		_press("say_it", say, "LEAVE", "leave", close, "akey")
	else:
		_press("say_it", say, "SAY", "talk", _type, "akey", talk.is_empty() or talk.get("waiting", false))


## A key to press on, with its picture before the word.
func _press(k: String, r: Rect2, label: String, icon: String, fn: Callable, plate := "gkey", off := false, tip := "") -> void:
	var w := warm(k) > 0.3
	var on := plate == "gkey_on"
	var q := r
	if _down == k and not off:
		q.position.y += 1.0
	UI.plate(self, "gkey_off" if off else (plate if on else plate + ("_hot" if w else "")), q)
	var ink: Color = Color("2c7a64") if off else (Color("00221a") if on else ({"akey": Color("fff0d0"), "rkey": Color("ffd4da")}.get(plate, Color("d6f4ff") if w else UI.GLOW)))
	var fs := 13 if q.size.y < 34 else 16
	var px := clampf(q.size.y * 0.58, 12.0, 20.0)
	var tw := UI.width(label, fs, "label")
	var x := q.get_center().x - (tw + (px + 6.0 if icon != "" else 0.0)) * 0.5
	if icon != "":
		UI.sign_at(self, Vector2(x + px * 0.5, q.get_center().y), icon, px, WHO.tone_of(icon), 0.35 if off else 1.0)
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
	if talk.has("does"):
		# (whatever they are in is about it as soon as the world goes on: one wants to see that)
		if talk.has("say"):
			game.hud.toast(talk["say"], "word", "droid")
		close()
		return
	_fetch()
	_voice()
	if talk.has("trade"):
		_counter_open("gift" if talk.get("gift", false) else "trade")
	elif talk.has("yard"):
		yard = int(talk["yard"])
		_lack = world.council()
		_counter_open("yard")
	elif talk.has("mill"):
		# (over the counter of a scrap works: the form lies there, or the shelves begin)
		var to := {"lot": talk["lot"]}
		game.shut(self)
		game.open(talk["mill"], to)
		return
	elif talk.has("rent"):
		game.shut(self)
		game.open("sleep", {"rent": true})
		return
	if talk.has("say"):
		game.hud.toast(talk["say"], "word", "toolbox")
	if talk.has("paid"):
		game.hud.toast("%.0f coins change hands." % talk["paid"], "word", "coin")
	if talk.has("stow"):
		# what frightened them goes back to where it hangs
		game.player.put_away(talk["stow"])
	_look()


## Hear the last of it, if it was they who spoke.
func _voice() -> void:
	if log.size() > 0 and log[-1]["by"] == "them":
		game.ears.speak({"who": id, "text": log[-1]["text"], "at": world.head_of(id) if not phone else game.player.cam.global_position, "loud": 1.0})


# ------------------------------------------------------------- how they are, and what one can do

func _beside(r: Rect2) -> void:
	var w := (r.size.x - 15.0) / 4.0
	for i in 4:
		var f: Array = [["LIKING", "like"], ["TRUST", "trust"], ["FAMILIAR", "known"], ["FEAR", "fear"]][i]
		var v: float = shown.get(f[1], 0.0)
		var icon: String = ["fun" if v > 0.12 else ("storm" if v < -0.12 else "bored"), "safety", "company", "uneasy"][i]
		var bad := 0
		if i < 2:
			bad = 2 if v < -0.35 else (1 if v < -0.1 else 0)
		elif i == 3:
			bad = 2 if v > 0.5 else (1 if v > 0.2 else 0)
		_tile(Rect2(r.position.x + i * (w + 5.0), r.position.y, w, 40), icon, f[0], v, bad, "", i < 2)
	# whatever is uppermost in them
	var x := r.position.x
	for c: Array in _uppermost():
		var long := UI.width(c[0], 13, "label") + 38.0
		if x + long > r.end.x:
			break
		var b := UI.snap(Rect2(x, r.position.y + 47.0, long, 23))
		draw_rect(b, Color("241606") if c[1] else WHO.LINE_LOW)
		UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.AMBER if c[1] else UI.GLOW)
		UI.sign_at(self, b.position + Vector2(16, 11.5), c[2], 16.0, WHO.tone_of(c[2]))
		UI.text(self, b.position + Vector2(29, 16), c[0], 13, Color("ffd9a0") if c[1] else UI.TEXT, "label")
		x += long + 4.0
	_note(Rect2(r.position.x, r.position.y + 77, r.size.x, 31))
	_buttons(Rect2(r.position.x, r.position.y + 115, r.size.x, r.size.y - 115))


## A small card, like those for one's own needs: a picture, a word, a number and a thread of light.
## `bad`: 0 all is well, 1 so so, 2 trouble. `mid`: it can go below nothing, so it starts in the
## middle.
func _tile(r: Rect2, icon: String, word: String, v: float, bad: int, unit := "", mid := false) -> void:
	r = UI.snap(r)
	UI.plate(self, ["card", "card_amber", "card_red"][bad], r)
	var ink: Color = [UI.GLOW, Color("ffd9a0"), Color("ffb6c4")][bad]
	var tone: Color = [UI.GLOW, UI.AMBER, UI.RED][bad]
	UI.sign_at(self, r.position + Vector2(18, r.size.y * 0.5 - 2.0), icon, 21.0, WHO.tone_of(icon))
	UI.text(self, r.position + Vector2(35, 14), word, 11, [Color("4fcfa8"), Color("f0b46a"), Color("ff9db2")][bad], "label", 0, r.size.x - 40.0)
	var s := str(roundi(v * 100.0))
	UI.lit(self, r.position + Vector2(35, 29), s, 15, ink, "head")
	if unit != "":
		UI.text(self, r.position + Vector2(37.5 + UI.width(s, 15, "head"), 29), unit, 11, Color(ink, 0.75), "label")
	UI.thread(self, Rect2(r.position + Vector2(7, r.size.y - 7.5), Vector2(r.size.x - 14, 3.6)), v, tone, [Color("00251c"), Color("241404"), Color("2a020c")][bad], mid)


## Feelings with their strength, the three strongest; then anything else one would notice: what,
## whether it bodes ill, and its picture.
func _uppermost() -> Array:
	var v := []
	if not who["alive"]:
		return v
	var m: Array = who["moods"].duplicate()
	m.append({"name": "affection", "v": _tie("love")})
	m.sort_custom(func(a, b): return a["v"] > b["v"])
	for q in m.slice(0, 3):
		if q["v"] > 0.045:
			v.append(["%s %d" % [q["name"], roundi(q["v"] * 100.0)], q["name"] in ["anger", "fear", "grief", "pain", "disgust"], WHO.FEELS.get(q["name"], "fair")])
	if v.is_empty():
		v.append(["calm", false, "fair"])
	var held_: Dictionary = who.get("plight", {})
	if held_.get("sure", 0.0) > 0.4:
		v.append(["knows they are being held" if held_["sure"] > 0.7 else "suspects something", true, "cuffs"])
	if who["crowded"] > 0.65:
		v.append(["wants to be left alone", true, "leave"])
	elif who["needs"][5]["v"] < 0.25:
		v.append(["lonely", true, "lonely"])
	if who["collared"]:
		v.append(["on your chain", true, "chained"])
	if who["droid"]:
		# (nothing in it bleeds. It runs down, and there are things that are not there)
		if who["charge"] < 0.16:
			v.append(["running down", true, "energy0"])
		if _body.get("lacks", []).size() > 0:
			v.append(["not all there", true, "part"])
	elif who["hurts"].size() > 0:
		v.append(["hurt", true, "bleeding"])
	return v


## One line of what matters most just now: an offer, work done, a warning, or only that the
## world is waiting.
func _note(r: Rect2) -> void:
	var kind := "word"
	var icon := "hourglass"
	var s := "Everything stands still while you talk."
	var room := r.size.x - 48.0
	if asks.size() > 0:
		kind = "gift"
		icon = "coin"
		s = asks[0]["text"]
		room -= 166.0
	elif not hand.is_empty():
		kind = "gift"
		icon = "tick"
		s = hand["terms"]
		room -= 146.0
	elif talk.get("hostile", false):
		kind = "harm"
		icon = "foes"
		s = "They mean to hurt you. Talk them round, or get ready."
	elif talk.is_empty():
		kind = "news" if who["alive"] else "harm"
		icon = "night" if who["alive"] else "bounty"
		s = "%s does not know you are there." % who["given"] if who["alive"] else "%s is dead: %s." % [who["given"], who["cause"]]
	var k: Array = Notes.KINDS[kind]
	r = UI.snap(r)
	Notes.strip(self, r, k[1], k[2], k[3])
	var it = asks[0].get("item") if asks.size() > 0 else null
	if it is Dictionary and it.has("id"):
		# what is being talked about, and all there is to know of it for whoever points at it
		UI.stack(self, UI.snap(Rect2(r.position + Vector2(3, 1), Vector2(27, 29))), it, world)
		if Rect2(r.position, Vector2(room + 37.0, r.size.y)).has_point(mouse):
			_card = [it, ""]
	else:
		UI.emblem(self, Vector2(r.position.x + 15.5, r.get_center().y), icon, 18.0)
	UI.saying(self, r.position.x + 37.0, r.get_center().y, s, 15 if UI.width(s, 15) <= room else 13, 14.0, room, k[4])
	if asks.size() > 0:
		_press("yes", Rect2(r.end.x - 168, r.position.y + 3, 78, 25), "AGREE", "", _settle.bind(asks[0]["id"], true), "akey")
		_press("no", Rect2(r.end.x - 87, r.position.y + 3, 79, 25), "REFUSE", "", _settle.bind(asks[0]["id"], false), "rkey")
	elif not hand.is_empty():
		_press("done", Rect2(r.end.x - 144, r.position.y + 3, 136, 25), "DONE, ¤%.0f" % hand["pay"], "coin", _hand_over, "akey")


## The keys, line by line, each line as long as the one above it.
func _buttons(r: Rect2) -> void:
	var wide := func(d: Array) -> float: return UI.width(_label(d), 13, "label") + 40.0
	var lines := []
	var long := []
	for n in 5:
		var v := []
		var sum := -5.0
		for d: Array in DO:
			var st := _state(d[0]) if d[4] == n else -1
			if st >= 0:
				v.append([d, st == 1])
				sum += float(wide.call(d)) + 5.0
		if v.is_empty():
			continue
		if lines.size() > 0 and long[-1] + sum + 5.0 <= r.size.x:
			# there is room for them beside the others
			lines[-1].append_array(v)
			long[-1] += sum + 5.0
		else:
			lines.append(v)
			long.append(sum)
	var pitch := minf((r.size.y + 5.0) / maxi(lines.size(), 1), 37.0)
	for j in lines.size():
		var more: float = minf((r.size.x - long[j]) / lines[j].size(), 150.0 if lines[j].size() > 1 else 60.0)
		var x := r.position.x
		for q: Array in lines[j]:
			var d: Array = q[0]
			var w: float = float(wide.call(d)) + more
			var on: bool = d[0] == "favour" and who["favourite"]
			_press("do_" + d[0], Rect2(x, r.position.y + j * pitch, w, pitch - 5.0), _label(d), "leave" if d[0] == "join" and who["follows"] else d[2], _do.bind(d[0]), "rkey" if d[3] else ("gkey_on" if on else "gkey"), not q[1], d[5] if not q[1] else "")
			x += w + 5.0


func _label(d: Array) -> String:
	match d[0]:
		"give": return "GIVE HELD ITEM" if _held() is Dictionary else "GIVE..."
		"join": return "PART WAYS" if who["follows"] else "ASK TO JOIN"
		"tend": return "STOP THE LEAKS" if who["droid"] else d[1]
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
		"flirt": return -1 if not grown or talk.is_empty() or who["droid"] else (1 if _can(["Flirt"]) else 0)
		"join": return -1 if not grown or talk.is_empty() else (1 if _can(["Join", "Leave"]) else 0)
		"hug", "arm": return -1 if phone or not grown or talk.is_empty() else (1 if k in _moves else 0)
		"push", "strike": return 1 if k in _moves and not phone else -1
		"thoughts": return -1 if talk.is_empty() else (0 if _musing else 1)
		"inspect", "favour": return 1
		"parts": return 1 if who["droid"] else -1
		"lift": return -1 if phone or not who["droid"] or not who["portable"] else (1 if _body.get("near", "") == "" and _body.get("berth", "") != "held" else 0)
		"mend": return -1 if phone or not who["droid"] else (1 if _body.get("house", {}).get("makes", false) else 0)
		"tend": return 1 if ("Stop the leaks" if who["droid"] else "Tend wounds") in _verbs else -1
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
		"parts":
			game.open("droid", {"id": id})
		"lift":
			var no: String = world.droid_lift(id)
			if no != "":
				game.hud.toast(no, "warn", "droid")
			else:
				world.note_deed(id, "You pick %s up." % who["given"])
				game.sound("pop", 0.6)
				close()
		"mend": game.open("works", {"lot": _body["house"]["lot"], "id": id})
		"favour":
			who["favourite"] = world.favour(id)
			game.sound("pop", 0.5)
		"tend":
			var verb := "Stop the leaks" if who["droid"] else "Tend wounds"
			_leave_to(func(g, i): g.outcome(g.world.do_to(i, verb)))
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
		game.hud.toast(t, "word", "coin")
	game.sound("coin" if yes else "click", 0.6)
	_look()
	_fetch()


func _hand_over() -> void:
	var n: float = world.hand_in(hand["id"])
	if n > 0.0:
		world.note_deed(id, "Work done, and %.0f coins for it." % n)
		game.hud.toast("%.0f coins, as agreed." % n, "gift", "coin")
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
		game.hud.toast(world.not_for(id, slot), "warn")
		return
	game.sound("pop", 0.6)
	goods = world.wares(id)
	_fetch()
	_voice()
	_look()


func _counter(r: Rect2) -> void:
	r = UI.snap(r)
	hot("counter", r, Callable())
	var trading := mode == "trade"
	UI.window(self, r, {"trade": "Trade", "yard": "The yard"}.get(mode, "Present"), {"trade": "coin", "yard": "bricks"}.get(mode, "gift"))
	shut_key("back", r, func(): _counter_shut(); _fetch(), "Put it all away")
	var p := r.position + Vector2(22, 22)
	var half := (r.size.x - 92.0 - 12.0) * 0.5
	var a := Rect2(p, Vector2(half, r.size.y - 46.0 - 23.0))
	var b := Rect2(p + Vector2(half + 12.0, 0), a.size)
	var mine: Array = goods.get("mine", [])
	var tips := [["Click", "for one of them"], ["Right-click", "for the lot"], ["Second-hand", "loses a grade"]]
	if trading:
		var theirs: Array = goods.get("theirs", [])
		_shelf(a, String(goods.get("name", "Trade")), "To sell: " + UI.load_of(theirs), goods.get("purse", 0.0), theirs, false)
		_shelf(b, "Your pack", "You carry " + UI.load_of(mine), goods.get("coins", 0.0), mine, true)
	elif mode == "yard":
		tips = [["Click", "to hand over one"], ["Right-click", "for all of it"], ["Food", "goes round; the rest is built with"]]
		_shelf(a, "Your pack", "You carry " + UI.load_of(mine), goods.get("coins", 0.0), mine, true)
		_sites(b)
	else:
		tips = [["Click", "to give one of them"], ["They will remember", "what it was worth, and whether they needed it"]]
		_shelf(a, "Your pack", "You carry " + UI.load_of(mine), goods.get("coins", 0.0), mine, true)
		_wants(b)
	var x := p.x + 1.0
	for t: Array in tips:
		UI.text(self, Vector2(x, r.end.y - 27.0), t[0], 13, Color("3fd0a4"), "bold")
		x += UI.width(t[0], 13, "bold") + 5.0
		UI.text(self, Vector2(x, r.end.y - 27.0), t[1], 13, Color("5f9f8d"))
		x += UI.width(t[1], 13) + 26.0


## A rack with a price under each thing, nine across like one's own pack. Things stand side by side
## in it, and the places after them are empty.
func _shelf(r: Rect2, title: String, about: String, coins: float, v: Array, mine: bool) -> void:
	UI.rack(self, r, title, about, "¤%.2f" % coins)
	var full := range(v.size()).filter(func(i): return v[i] is Dictionary)
	var cols := 9
	var most := 4
	var lines := maxi(ceili(v.size() / float(cols)), most)
	var q := Rect2(r.position + Vector2(7, 27), r.size - Vector2(12, 33))
	# (with more than four lines of them there is a slide beside it)
	var step := Vector2((q.size.x - (15.0 if lines > most else 0.0)) / cols, q.size.y / most)
	var side := "mine" if mine else "theirs"
	rows(side, q, lines, step.y, func(row: int, b: Rect2):
		for j in cols:
			var n := row * cols + j
			var c := UI.snap(Rect2(b.position + Vector2(j * step.x, 0), step - Vector2(UI.GAP, UI.GAP)))
			if n >= v.size():
				UI.stud(self, c)
			elif n >= full.size():
				UI.slot(self, c)
			else:
				var i: int = full[n]
				var k := "%s/%d" % [side, i]
				UI.slot(self, c, false, warm(k) > 0.3)
				_ware(c, v[i], k, mine)
				hot(k, c, _swap.bind(i, mine, 1), "", _swap.bind(i, mine, 999)))
	if full.is_empty():
		var c := Rect2(q.get_center() - Vector2(130, 15), Vector2(260, 28))
		draw_rect(c, Color(0, 0, 0, 0.85))
		UI.text(self, Vector2(c.get_center().x, c.get_center().y + 5), "You carry nothing at all" if mine else "Nothing to sell", 15, UI.DIM, "text", 1)


## One thing in a rack, and what it costs or is worth: red when that is more than there is to pay
## it with.
func _ware(c: Rect2, s: Dictionary, k: String, mine: bool) -> void:
	var foot := 14.0
	UI.stack(self, Rect2(c.position, c.size - Vector2(0, foot)), s, world)
	var trading := mode == "trade"
	var one: float = s["price"] if trading else s["value"]
	var ok: bool = one <= float(goods["purse"] if mine else goods["coins"]) if trading else not s["locked"]
	var b := Rect2(c.position.x, c.end.y - foot, c.size.x, foot)
	draw_rect(b, WHO.LINE if ok else Color("3a0616"))
	UI.text(self, Vector2(b.get_center().x, b.end.y - 3.0), ("¤%.2f" if one < 100.0 else "¤%.0f") % one, 11, WHO.MONEY if ok else WHO.LACK, "label", 1, c.size.x)
	if over != k:
		return
	var word := "To them it is worth ¤%.2f." % one if ok else "It is round somebody's neck."
	if trading:
		word = "%s ¤%.2f%s." % ["They give" if mine else "They want", one, " each, ¤%.2f for the lot" % (one * s["n"]) if s["n"] > 1 else ""]
		if not ok:
			word += " They have not got it." if mine else " You have not got it."
		# (whoever has an eye on their wrist hears it click: `Stage::clicks`)
		word += ["", " It clicks once on your wrist: let it go." if mine else " It clicks once on your wrist: take it.", " It clicks twice on your wrist: %s it." % ("keep" if mine else "leave"), " It clicks three times on your wrist: that is not what they say it is."][int(s.get("click", 0))]
	_card = [s, word]


## Beside one's own things, when one is thinking of a present: how they are, and what is wanting.
func _wants(r: Rect2) -> void:
	var q := UI.panel(self, r, UI.cut("What they could do with"))
	draw_rect(q, UI.BLACK)
	q = q.grow(-3.0)
	var needs: Array = who["needs"]
	var step := Vector2((q.size.x + 4.0) / 2.0, (q.size.y + 4.0) / ceilf(needs.size() / 2.0))
	for i in needs.size():
		var v: float = needs[i]["v"]
		_tile(Rect2(q.position + Vector2((i % 2) * step.x, (i / 2) * step.y), step - Vector2(4, 4)), Hud.NEEDS[i][1], String(needs[i]["name"]).to_upper(), v, 2 if v < 0.15 else (1 if v < 0.45 else 0), "%")


## Beside one's own things, at the common yard: what the place is building, and what it still wants
## for that.
func _sites(r: Rect2) -> void:
	var q := UI.panel(self, r, UI.cut("What %s is building" % _lack.get("name", "the town")))
	draw_rect(q, UI.BLACK)
	q = q.grow(-3.0)
	var v: Array = _lack.get("sites", [])
	if v.is_empty():
		nothing(q, "hammer", "Nothing is being built. Something would be, if there were anything to build it with.")
		return
	var y := q.position.y
	for s: Dictionary in v:
		var wants := UI.flow("Still wants %s." % s["need"] if s["need"] != "" else "Has everything it needs.", 13, q.size.x - 24.0).slice(0, 3)
		var short := UI.flow("There is none left of: %s." % s["short"], 13, q.size.x - 24.0).slice(0, 2) if s["short"] != "" else PackedStringArray()
		var c := UI.snap(Rect2(q.position.x, y, q.size.x, 40.0 + (wants.size() + short.size()) * 16.0))
		if c.end.y > q.end.y:
			break
		draw_rect(c, Color("002e24"))
		UI.text(self, c.position + Vector2(12, 20), UI.titled(s["name"]), 15, Color("2fe0ae"), "label", 0, c.size.x - 84.0)
		UI.text(self, Vector2(c.end.x - 11.0, c.position.y + 20), "%d%%" % roundi(s["done"] * 100.0), 15, UI.AMBER, "label", 2)
		UI.thread(self, Rect2(c.position + Vector2(12, 27), Vector2(c.size.x - 24.0, 3)), s["done"], UI.GLOW)
		var x := c.position.y + 46.0
		for l in wants:
			UI.text(self, Vector2(c.position.x + 12, x), l, 13, UI.TEXT)
			x += 16.0
		for l in short:
			UI.text(self, Vector2(c.position.x + 12, x), l, 13, UI.ROSE)
			x += 16.0
		y += c.size.y + 4.0


func _swap(i: int, mine: bool, n: int) -> void:
	if mode == "gift":
		_give(i)
		return
	if mode == "yard":
		var v: Dictionary = goods["mine"][i]
		var said: String = world.donate(yard, int(v["id"]), mini(n, int(v["n"])))
		if said == "":
			game.hud.toast("They have no use for that here.", "warn")
			game.sound("click", 0.5)
		else:
			game.hud.toast("%s." % sentence(said), "gift", "bricks")
			game.sound("pop", 0.6)
			_lack = world.council()
		goods = world.wares(id)
		return
	var e: String = world.deal(id, i, n, mine)
	if e != "":
		game.hud.toast(e, "warn")
		game.sound("click", 0.5)
	else:
		game.sound("coin", 0.6)
	goods = world.wares(id)
