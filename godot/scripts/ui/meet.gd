extends Screen
## Face to face: what can be done, what is said, and what passes between two people
## while it is.

const FEEL := [["Likes you", "like"], ["Trusts you", "trust"], ["Fears you", "fear"], ["Loves you", "love"], ["Knows you", "known"]]
const MENU := [["Talk", "chat"], ["Trade", "coin"], ["Give something", "gift"], ["Look into them", "eye"], ["Come with me", "people"], ["Tend wounds", "bandage"], ["Comfort", "heart"], ["Shove", "hand"], ["Bind", "rope"], ["Search", "search"], ["Set free", "cuffs"]]

var id := 0
var mode := "menu"  # menu, talk, trade, gift
var who := {}
var talk := {}
var goods := {}
var face: Mirror
var shown := {}  # eased meters
var count := 1
var _t := 0.0
var _said_at := 0.0
var _told := 0
var _gone := false
var words := ""
var phone := false
var asks := []  # what they have put to us
var hand := {}  # work of theirs we have finished


func begin(o: Dictionary) -> void:
	stops = true
	id = o["id"]
	phone = o.get("phone", false)
	face = Mirror.new(Vector2i(300, 300), false)
	add_child(face)
	who = world.person(id)
	if who.is_empty():
		close.call_deferred()
		return
	world.hold(id, true)
	world.sitter(id)
	if o.has("trade"):
		_trade()
	elif o.has("talk"):
		_talk()


func finish() -> void:
	if mode == "talk":
		world.talk_close()
	world.hold(id, false)
	world.sitter(0)


func key(e: InputEventKey) -> bool:
	if typing():
		return false
	var n := e.keycode - KEY_1
	if mode == "menu" and e.is_action("use"):
		_talk()
		return true
	if n >= 0 and n < 9:
		if mode == "menu":
			var v := _offers()
			if n < v.size():
				_do(v[n][0])
				return true
		elif mode == "talk":
			var c: Array = talk.get("choices", [])
			if n < c.size():
				_say(n)
				return true
	return false


func _process(dt: float) -> void:
	super(dt)
	_said_at += dt
	_t -= dt
	if _t <= 0.0:
		_t = 0.4
		var w: Dictionary = world.person(id)
		if not w.is_empty():
			who = w
		asks = world.offers(id)
		hand = {}
		for q in world.board().get("mine", []):
			if q["who"] == id and q["ready"]:
				hand = q
	if talk.get("waiting", false):
		var d: Dictionary = world.talk_poll()
		if not d.is_empty():
			_answered(d)
	var h: Vector3 = world.face_of(id)
	if h != Vector3.ZERO:
		face.face(h, world.yaw_of(id), 1.12, 0.0, 0.30, 34.0, dt)
		# give them one's whole attention
		var eye: Vector3 = game.player.cam.global_position
		var d := h - eye
		if d.length() < 6.0 and mode != "trade":
			var k := 1.0 - exp(-dt * 7.0)
			# leave their face where no panel covers it
			var off := Vector2(-0.14, -0.27) if mode == "talk" else Vector2(-0.30, -0.02)
			game.player.yaw = lerp_angle(game.player.yaw, atan2(-d.x, -d.z) + off.x, k)
			game.player.pitch = lerpf(game.player.pitch, atan2(d.y, Vector2(d.x, d.z).length()) + off.y, k)
	for f in FEEL:
		var v: float = _tie(f[1])
		shown[f[1]] = lerpf(shown.get(f[1], 0.0), v, 1.0 - exp(-dt * 3.0))


func _tie(k: String) -> float:
	if talk.has(k):
		return talk[k]
	for t in who.get("ties", []):
		if t["id"] == 1:
			return t[k]
	return 0.0


func paint() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.05, 0.03, 0.08, 0.22))
	if who.is_empty():
		return
	_card_of(Rect2(size.x - 372, 74, 336, 596))
	match mode:
		"menu": _menu()
		"talk": _speech()
		_: _counter()


# ------------------------------------------------------------- the animated card

func _card_of(r: Rect2) -> void:
	r.position.x += (1.0 - clampf(age / 0.2, 0.0, 1.0)) * 60.0
	UI.panel(self, r, 20)
	hot("card", r, Callable())
	var known := _tie("known") > 0.05
	UI.pill(self, Rect2(r.position + Vector2(18, -16), Vector2(r.size.x - 36, 36)), UI.DEEP)
	UI.text(self, Vector2(r.get_center().x, r.position.y + 10), who["name"] if known else String(who["role"]).capitalize(), 24, UI.PAPER, "title", 1)
	var p := Rect2(r.position + Vector2(18, 32), Vector2(150, 150))
	draw_style_box(UI.box(UI.DEEP, UI.INK, 3, 14), p.grow(4))
	draw_texture_rect(face.get_texture(), p, false)
	draw_style_box(UI.box(Color.TRANSPARENT, UI.BRASS, 3, 10), p.grow(2))
	# how they are, as thermometer and words
	var x := p.end.x + 14
	var w: float = who["wellbeing"]
	var tube := Rect2(x, p.position.y, 22, 150)
	draw_style_box(UI.box(UI.NIGHT, UI.INK, 2, 11), tube)
	var hh := 142.0 * clampf(w, 0.02, 1.0) * clampf(age / 0.5, 0.0, 1.0)
	draw_style_box(UI.box(UI.mood(w), Color.TRANSPARENT, 0, 8), Rect2(x + 4, tube.end.y - 4 - hh, 14, hh))
	UI.icon(self, Vector2(x + 11, tube.position.y - 2), "joy" if w > 0.6 else ("sad" if w < 0.38 else "mind"), 26)
	var tx := x + 32
	UI.text(self, Vector2(tx, p.position.y + 16), String(who["role"]).capitalize(), 15, UI.PALE, "bold", 0, r.end.x - tx - 8)
	UI.text(self, Vector2(tx, p.position.y + 38), "%d years" % int(who["age"]), 15)
	UI.text(self, Vector2(tx, p.position.y + 60), String(who["mood"]), 17, UI.BLOOM if who["mood"] in ["love", "joy"] else UI.SUN, "round")
	para(Vector2(tx, p.position.y + 66), ", ".join(who["tags"].slice(0, 4)), r.end.x - tx - 12, 13, UI.PALE, 4)
	para(Vector2(r.position.x + 20, p.end.y + 4), who["status"], r.size.x - 40, 14, UI.PALE, 2)
	# what they feel about you
	var y := p.end.y + 60
	for f in FEEL:
		var v: float = shown.get(f[1], 0.0)
		UI.text(self, Vector2(r.position.x + 20, y + 13), f[0], 14, UI.PAPER, "bold")
		var b := Rect2(r.position.x + 122, y, r.size.x - 144, 16)
		draw_style_box(UI.box(UI.NIGHT, UI.INK, 2, 8), b)
		if f[1] in ["like", "trust"]:
			# these can be less than nothing
			var mid := b.get_center().x
			var k := v * (b.size.x * 0.5 - 4)
			draw_rect(Rect2(minf(mid, mid + k), b.position.y + 4, absf(k), 8), UI.LEAF if v >= 0 else UI.BLOOD)
			draw_line(Vector2(mid, b.position.y + 2), Vector2(mid, b.end.y - 2), UI.PALE, 1.5)
		else:
			UI.tube(self, b, v, {"fear": UI.SUN, "love": UI.BLOOM, "known": UI.SKY}[f[1]])
		y += 24
	y += 4
	for i in 6:
		var n: Dictionary = who["needs"][i]
		var q := Vector2(r.position.x + 20 + (i % 3) * 102, y + (i / 3) * 30)
		UI.icon(self, q + Vector2(10, 9), Hud.NEEDS[i][1], 20)
		UI.tube(self, Rect2(q + Vector2(24, 3), Vector2(66, 12)), n["v"], UI.mood(n["v"]))
	y += 66
	var hurts: PackedStringArray = who["hurts"]
	para(Vector2(r.position.x + 20, y), ", ".join(hurts) if hurts.size() > 0 else "In good health.", r.size.x - 40, 14, UI.SUN if hurts.size() > 0 else UI.PALE, 2)


# ------------------------------------------------------------- what can be done

func _offers() -> Array:
	var v := []
	var verbs: PackedStringArray = world.verbs_for(id)
	for m in MENU:
		var ok: bool = {"Talk": "Talk" in verbs, "Trade": "Trade" in verbs, "Give something": "Talk" in verbs, "Look into them": true, "Come with me": "Talk" in verbs and who["adult"] and not who["follows"], "Tend wounds": "Tend wounds" in verbs,
			"Comfort": "Put a hand on their shoulder" in verbs, "Shove": "Shove" in verbs, "Bind": "Bind" in verbs, "Search": "Search" in verbs, "Set free": "Set free" in verbs}[m[0]]
		if ok:
			v.append(m)
	return v


func _menu() -> void:
	var v := _offers()
	var c := Vector2(size.x * 0.5 - 60, size.y * 0.5 - v.size() * 23.0)
	for i in v.size():
		var t := clampf((age - i * 0.025) / 0.16, 0.0, 1.0)
		var r := Rect2(c + Vector2(-40.0 * (1.0 - t) + 10, i * 46), Vector2(250, 38))
		button("m%d" % i, r, v[i][0], _do.bind(v[i][0]), {"icon": v[i][1]})
		UI.text(self, r.position + Vector2(-16, 25), str(i + 1), 14, UI.PALE, "bold", 1)


func _do(what: String) -> void:
	match what:
		"Talk": _talk()
		"Trade": _trade()
		"Give something": _gift()
		"Look into them":
			var i := id
			close()
			game.open("person", {"id": i})
		"Come with me":
			_talk()
			var ch: Array = talk.get("choices", [])
			for k in ch.size():
				if ch[k]["text"] == "Come with me.":
					_say(k)
					break
		_:
			var verb: String = {"Comfort": "Put a hand on their shoulder"}.get(what, what)
			var g := game
			var i := id
			close()
			g.outcome(world.do_to(i, verb))


# ------------------------------------------------------------- talk

func _talk() -> void:
	mode = "talk"
	talk = world.talk_open(id, phone)
	_told = 0
	_said_at = 0.0


func _say(n: int) -> void:
	if talk.get("over", false):
		close()
		return
	if not talk.get("waiting", false):
		_answered(world.talk_say(n))


func _type() -> void:
	if words.strip_edges() == "" or talk.get("waiting", false) or talk.get("over", false):
		return
	var w := words
	words = ""
	_answered(world.talk_type(w))


## Something has been said, by us or by them.
func _answered(d: Dictionary) -> void:
	talk = d
	_told = maxi(talk["said"].size() - 1, 0)
	_said_at = 0.0
	if talk["said"].size() > 0 and not talk["said"][-1]["me"]:
		game.ears.speak({"who": id, "text": talk["said"][-1]["text"], "at": world.head_of(id) if not phone else game.player.cam.global_position, "loud": 1.0})
	if talk.has("trade"):
		_trade()
	elif talk.has("rent"):
		game.shut(self)
		game.open("sleep", {"rent": true})
	if talk.has("say"):
		game.hud.toast(talk["say"], "hammer")
	if talk.has("paid"):
		game.hud.toast("%.0f coins change hands." % talk["paid"], "coin")
	asks = world.offers(id)


func _speech() -> void:
	var w := minf(size.x - 460.0, 1000.0)
	var r := Rect2(36, size.y - 430, w, 400)
	UI.panel(self, r, 20, UI.ENAMEL.darkened(0.12))
	hot("talk", r, Callable())
	var said: Array = talk.get("said", [])
	# the last few things said
	var y := r.position.y + 14
	var from := maxi(said.size() - 3, 0)
	for i in range(from, said.size()):
		var s: Dictionary = said[i]
		var txt: String = s["text"]
		if i == said.size() - 1 and not s["me"]:
			txt = txt.substr(0, int(_said_at * 52.0))
		var last := i >= said.size() - 2
		var name: String = "You" if s["me"] else String(talk["name"]).split(" ")[0].capitalize()
		UI.text(self, Vector2(r.position.x + 24, y + 22), name, 16, UI.SUN if s["me"] else UI.BLOOM, "round")
		y += para(Vector2(r.position.x + 130, y + 0), txt, w - 160, 18, Color(UI.PAPER, 1.0 if last else 0.55), 3) + 8
	if said.is_empty():
		UI.text(self, Vector2(r.position.x + 24, y + 24), "%s looks at you, and waits." % String(talk.get("name", "")).capitalize(), 18, UI.PALE)
	if talk.get("waiting", false):
		# they are thinking about it
		for i in 3:
			draw_circle(Vector2(r.position.x + 138 + i * 16, y + 16 - 4.0 * maxf(sin(age * 6.0 - i * 0.9), 0.0)), 4.0, Color(UI.BLOOM, 0.5 + 0.5 * maxf(sin(age * 6.0 - i * 0.9), 0.0)), true, -1, true)
	var top := r.position.y + 150
	draw_line(Vector2(r.position.x + 20, top - 6), Vector2(r.end.x - 20, top - 6), Color(UI.INK, 0.5), 2.0)
	var ch: Array = talk.get("choices", [])
	if talk.get("over", false):
		button("done", Rect2(r.position.x + 24, top + 8, 220, 40), "Leave it there", close, {"icon": "door"})
		return
	# anything at all may be said
	field("say", Rect2(r.position.x + 22, r.end.y - 48, w - 176, 34), words, func(t): words = t, "Say something of your own...", false, _type)
	button("speak", Rect2(r.end.x - 144, r.end.y - 48, 122, 34), "Say it", _type, {"icon": "chat", "off": talk.get("waiting", false)})
	for o in asks:
		UI.pill(self, Rect2(r.position.x + 20, top, w - 40, 30), UI.LEAF.darkened(0.45))
		UI.text(self, Vector2(r.position.x + 34, top + 21), o["text"], 15, UI.PAPER, "bold", 0, w - 260)
		button("yes%d" % o["id"], Rect2(r.end.x - 214, top + 1, 92, 28), "Agree", _settle.bind(o["id"], true), {"icon": "check"})
		button("no%d" % o["id"], Rect2(r.end.x - 116, top + 1, 92, 28), "Refuse", _settle.bind(o["id"], false), {"tone": UI.RUST})
		top += 36
	if not hand.is_empty():
		button("hand", Rect2(r.position.x + 20, top, w - 40, 30), "%s. That's done. (%.0f coins)" % [hand["terms"], hand["pay"]], _hand_over, {"icon": "gift", "left": true})
		top += 36
	rows("choices", Rect2(r.position.x + 20, top, w - 40, r.end.y - top - 58), ch.size(), 33.0, func(i: int, b: Rect2):
		var c: Dictionary = ch[i]
		var k := "c%d" % i
		var hotness := snappedf(warm(k), 0.25)
		draw_style_box(UI.box(UI.DEEP.lerp(UI.ENAMEL, hotness), UI.BRASS if hotness > 0.0 else UI.INK, 2, 9), b.grow_individual(0, 0, -6, -4))
		if i < 9:
			UI.text(self, b.position + Vector2(18, 21), str(i + 1), 13, UI.PALE, "bold", 1)
		UI.text(self, b.position + Vector2(36, 21), c["text"], 16)
		if c["odds"] >= 0.0:
			var t := "%s %d%%" % [c["skill"], int(c["odds"] * 100)]
			UI.text(self, Vector2(b.end.x - 18, b.position.y + 21), t, 14, UI.mood(c["odds"] * 1.2), "bold", 2)
		hot(k, b, _say.bind(i)))


func _settle(o: int, yes: bool) -> void:
	var t: String = world.answer_offer(o, yes)
	if t != "":
		game.hud.toast(t, "coin")
	game.sound("coin" if yes else "click", 0.6)
	asks = world.offers(id)


func _hand_over() -> void:
	var n: float = world.hand_in(hand["id"])
	if n > 0.0:
		game.hud.toast("%.0f coins, as agreed." % n, "coin")
		game.sound("coin", 0.8)
	hand = {}


# ------------------------------------------------------------- trade and gifts

func _trade() -> void:
	if mode == "talk":
		world.talk_close()
		world.hold(id, true)
	mode = "trade"
	goods = world.wares(id)


func _gift() -> void:
	mode = "gift"
	goods = world.wares(id)


func _counter() -> void:
	var r := Rect2(36, 90, size.x - 460, 620)
	var q := sheet(r, goods.get("name", "Trade") if mode == "trade" else "A present for %s" % who["given"], "coin" if mode == "trade" else "gift")
	var half := (q.size.x - 30) * 0.5
	if mode == "trade":
		UI.text(self, q.position + Vector2(0, 14), "%s has %.0f coins" % [goods.get("who", ""), goods.get("purse", 0.0)], 16, UI.PALE, "bold")
		_shelf(Rect2(q.position + Vector2(0, 26), Vector2(half, q.size.y - 76)), goods.get("theirs", []), false)
		UI.text(self, q.position + Vector2(half + 30, 14), "You have %.1f coins" % goods.get("coins", 0.0), 16, UI.SUN, "bold")
		_shelf(Rect2(q.position + Vector2(half + 30, 26), Vector2(half, q.size.y - 76)), goods.get("mine", []), true)
		UI.text(self, Vector2(q.position.x, q.end.y - 8), "Click to buy or sell one. Right-click for the lot. Everything second-hand loses a grade.", 14, UI.PALE)
	else:
		_shelf(Rect2(q.position + Vector2(0, 10), Vector2(q.size.x, q.size.y - 60)), goods.get("mine", []), true)
		UI.text(self, Vector2(q.position.x, q.end.y - 8), "Choose what to give. They will remember what it was worth, and whether they needed it.", 14, UI.PALE)


func _shelf(r: Rect2, v: Array, mine: bool) -> void:
	var px := 62.0
	var cols := int(r.size.x / (px + 6))
	var n := 0
	for i in v.size():
		if not v[i] is Dictionary:
			continue
		var b := Rect2(r.position + Vector2((n % cols) * (px + 6), (n / cols) * (px + 22)), Vector2(px, px))
		n += 1
		if b.end.y > r.end.y:
			break
		var k := "%s/%d" % ["mine" if mine else "theirs", i]
		UI.slot(self, b, false, warm(k) > 0.3)
		UI.stack(self, b, v[i], world)
		if mode == "trade":
			var ok: bool = v[i]["price"] <= (goods["purse"] if mine else goods["coins"])
			UI.text(self, Vector2(b.get_center().x, b.end.y + 14), "%.1f" % v[i]["price"], 13, UI.SUN if ok else UI.BLOOD.lightened(0.2), "bold", 1)
		if over == k:
			_card = [v[i], ""]
		hot(k, b, _swap.bind(i, mine, 1), "", _swap.bind(i, mine, 999))
	if n == 0:
		UI.text(self, r.position + Vector2(4, 40), "Nothing at all.", 16, UI.PALE)


func _swap(i: int, mine: bool, n: int) -> void:
	if mode == "gift":
		var g: String = world.gift(id, i)
		if g != "":
			game.hud.toast("You give %s the %s." % [who["given"], g], "gift")
			game.sound("pop", 0.6)
		goods = world.wares(id)
		return
	var e: String = world.deal(id, i, n, mine)
	if e != "":
		game.hud.toast(e, "coin")
		game.sound("click", 0.5)
	else:
		game.sound("coin", 0.6)
	goods = world.wares(id)
