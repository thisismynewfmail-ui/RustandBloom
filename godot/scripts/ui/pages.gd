extends Screen
## Anything made of words: books, letters, who one knows, what one is known for.

var page := ""
var title := ""
var text := ""
var leaf := 0
var data := []
var far := []
var _t := 0.0
var due := []  # a page still being written
var with := 0  # whose messages are open
var words := ""
var form := {"task": "fetch", "what": "", "n": 1, "pay": 10.0, "text": ""}
var writing := false


func begin(o: Dictionary) -> void:
	page = o.get("page", "book")
	title = o.get("title", "")
	text = o.get("text", "")
	stops = page == "book"
	with = o.get("with", 0)
	if o.get("kind", 0) > 0:
		due = [o["seed"], o["kind"]]
	_load()


func _load() -> void:
	match page:
		"people": data = world.acquaintances()
		"phone":
			data = world.acquaintances()
			far = world.thread(with) if with > 0 else world.letters()
		"board": data = [world.board()]
		"party": data = world.party()
		"standing":
			data = world.standing(true)
			far = world.standing(false)


func _process(dt: float) -> void:
	super(dt)
	_t += dt
	if _t > 1.0:
		_t = 0.0
		_load()
	if not due.is_empty():
		var d: Dictionary = world.page_of(due[0], due[1])
		if d.has("text"):
			title = d["title"]
			text = d["text"]
			due = []
			age = 0.0
			game.sound("leaves", 0.3)
		elif not d.get("due", false) or age > 45.0:
			due = []


func paint() -> void:
	dim(0.35)
	match page:
		"book": _book()
		"standing": _standing()
		"party": _party()
		"phone": _phone()
		"board": _board()
		_: _people()


## Two pages of paper, with a spine.
func _book() -> void:
	var r := Rect2((size - Vector2(980, 620)) * 0.5, Vector2(980, 620))
	modulate.a = clampf(age / 0.15, 0.0, 1.0)
	draw_style_box(UI.box(UI.RUST_DARK, UI.INK, 3, 14, 14), r.grow(14))
	hot("book", r, Callable())
	var lines := UI.wrap(text, 17, 400)
	if not due.is_empty():
		# the hand is still moving
		lines = UI.wrap(text.substr(0, int(age * 18.0) % 140), 17, 400)
	var per := 21
	var pages := ceili(lines.size() / float(per))
	for s in 2:
		var p := Rect2(r.position + Vector2(s * 490, 0), Vector2(490, 620))
		draw_style_box(UI.box(Color("efe3c6") if s == 0 else Color("f4e9cf"), Color("b99f70"), 1, 6), p)
		for i in 5:
			draw_line(p.position + Vector2((484 - i * 2) if s == 0 else i * 2.0 + 4, 6), p.position + Vector2((484 - i * 2) if s == 0 else i * 2.0 + 4, 614), Color(0.55, 0.42, 0.24, 0.16), 2.0)
		var ink := Color("3a2a20")
		if s == 0 and leaf == 0:
			var tv := UI.wrap(title, 34, 400, "title")
			for i in tv.size():
				draw_string(UI.font("title"), p.position + Vector2(44, 70 + i * 38), tv[i], HORIZONTAL_ALIGNMENT_CENTER, 400, 34, ink)
			UI.sprig(self, p.position + Vector2(210, 90 + tv.size() * 38), 1.0, 1.2)
			var top := 130 + tv.size() * 38
			for i in mini(lines.size(), 13):
				draw_string(UI.font(), p.position + Vector2(44, top + i * 25), lines[i], HORIZONTAL_ALIGNMENT_LEFT, 410, 17, ink)
		else:
			var from := 13 + (leaf * 2 + s - 1) * per
			for i in per:
				if from + i < lines.size():
					draw_string(UI.font(), p.position + Vector2(44, 52 + i * 25), lines[from + i], HORIZONTAL_ALIGNMENT_LEFT, 410, 17, ink)
		draw_string(UI.font("bold"), p.position + Vector2(0, 598), str(leaf * 2 + s + 1), HORIZONTAL_ALIGNMENT_CENTER, 490, 13, Color(ink, 0.6))
	if leaf > 0:
		knob("back", r.position + Vector2(-26, 310), 20, "back", func(): leaf -= 1; game.sound("leaves", 0.4))
	if 13 + (leaf * 2 + 1) * per < lines.size():
		knob("next", r.position + Vector2(1006, 310), 20, "arrow", func(): leaf += 1; game.sound("leaves", 0.4))
	knob("close", r.position + Vector2(985, -6), 15, "cross", close, false, "Close", UI.RUST)


func _people() -> void:
	var r := Rect2((size - Vector2(940, 640)) * 0.5, Vector2(940, 640))
	var q := sheet(r, "People you know", "people")
	if data.is_empty():
		para(q.position, "Nobody yet. They will have noticed you before you notice them.", q.size.x, 18, UI.PALE)
	rows("p", q, data.size(), 58.0, _person_row)


func _person_row(i: int, b: Rect2) -> void:
	var p: Dictionary = data[i]
	var k := "p%d" % i
	draw_style_box(UI.box(UI.DEEP.lerp(UI.ENAMEL, snappedf(warm(k), 0.25)), UI.INK, 2, 10), b.grow_individual(0, 0, -6, -6))
	var col := UI.PAPER if p["alive"] else Color(UI.PALE, 0.5)
	UI.icon(self, b.position + Vector2(24, 26), "heart" if p["love"] > 0.4 else ("skull" if not p["alive"] else ("angry" if p["like"] < -0.3 else "person")), 30)
	UI.text(self, b.position + Vector2(50, 22), p["name"], 18, col, "round")
	UI.text(self, b.position + Vector2(50, 42), p["where"], 13, UI.PALE)
	UI.text(self, b.position + Vector2(400, 24), p["status"], 13, UI.PALE, "text", 0, 290)
	var x := b.position.x + 700
	UI.tube(self, Rect2(x, b.position.y + 10, 120, 12), (p["like"] + 1.0) * 0.5, UI.mood((p["like"] + 1.0) * 0.5))
	UI.tube(self, Rect2(x, b.position.y + 28, 120, 12), p["love"], UI.BLOOM)
	hot(k, b, func(): game.open("person", {"id": p["id"]}))
	knob("f%d" % i, Vector2(b.end.x - 30, b.position.y + 25), 13, "heart", func(): world.favourite(p["id"], not p["favourite"]); _keep(p), p["favourite"], "Keep them in your thoughts, and on the title page")


## The favourite waits beside the title when the game next opens.
func _keep(p: Dictionary) -> void:
	Prefs.put("favourite", world.likeness(p["id"]) if not p["favourite"] else {})
	_load()


func _party() -> void:
	var r := Rect2((size - Vector2(780, 560)) * 0.5, Vector2(780, 560))
	var q := sheet(r, "Those who walk with you", "people")
	if data.is_empty():
		para(q.position, "You walk alone. Someone who likes you, or owes you, or has nowhere better to be might come if asked.", q.size.x, 18, UI.PALE)
	rows("q", q, data.size(), 86.0, func(i: int, b: Rect2):
		var p: Dictionary = data[i]
		draw_style_box(UI.box(UI.DEEP, UI.INK, 2, 12), b.grow_individual(0, 0, -6, -8))
		UI.text(self, b.position + Vector2(16, 26), "%s, %s" % [p["name"], p["role"]], 18, UI.PAPER, "round")
		UI.text(self, b.position + Vector2(16, 46), p["status"], 13, UI.PALE, "text", 0, 330)
		for j in 3:
			UI.icon(self, b.position + Vector2(24 + j * 112, 63), ["blood", "food", "moon"][j], 18)
			UI.tube(self, Rect2(b.position + Vector2(36 + j * 112, 57), Vector2(80, 12)), p[["blood", "food", "sleep"][j]], UI.mood(p[["blood", "food", "sleep"][j]]))
		for j in 3:
			button("o%d%d" % [i, j], Rect2(b.end.x - 330 + j * 106, b.position.y + 20, 98, 34), ["Follow", "Wait", "Go home"][j], func(): world.order(p["id"], ["follow", "wait", "home"][j]); _load()))


## A handset reaches anyone else who carries one.
func _phone() -> void:
	var r := Rect2(size.x * 0.5 - 190, 70, 380, 680)
	modulate.a = clampf(age / 0.15, 0.0, 1.0)
	draw_style_box(UI.box(UI.RUST_DARK, UI.INK, 4, 34, 14), r)
	var q := r.grow(-16)
	draw_style_box(UI.box(Color("0e2a33"), UI.INK, 3, 22), q)
	hot("sheet", r, Callable())
	var on := Color("7ff2e2")
	draw_string(UI.font("round"), q.position + Vector2(18, 34), game.hud.me.get("time", ""), HORIZONTAL_ALIGNMENT_LEFT, -1, 20, on)
	draw_string(UI.font(), q.position + Vector2(0, 34), game.hud.me.get("town", ""), HORIZONTAL_ALIGNMENT_RIGHT, q.size.x - 18, 14, Color(on, 0.7))
	if not world.carries("handset"):
		draw_string(UI.font(), q.position + Vector2(18, 90), "You have no handset.", HORIZONTAL_ALIGNMENT_LEFT, -1, 17, on)
		return
	if with > 0:
		_thread(q, on)
		return
	var v := data.filter(func(p): return p["phone"] and p["alive"])
	# letters first, then everyone who could be rung
	for l in far:
		v = v.filter(func(p): return p["id"] != l["id"])
	draw_string(UI.font("bold"), q.position + Vector2(18, 72), "Messages and numbers", HORIZONTAL_ALIGNMENT_LEFT, -1, 15, Color(on, 0.7))
	if v.is_empty() and far.is_empty():
		draw_string(UI.font(), q.position + Vector2(18, 104), "Nobody you know carries one.", HORIZONTAL_ALIGNMENT_LEFT, -1, 16, on)
	rows("ph", Rect2(q.position + Vector2(12, 84), q.size - Vector2(24, 110)), far.size() + v.size(), 54.0, func(i: int, b: Rect2):
		var k := "ph%d" % i
		var said: bool = i < far.size()
		var p: Dictionary = far[i] if said else v[i - far.size()]
		draw_style_box(UI.box(Color("16424f").lerp(Color("1f5a68"), snappedf(warm(k), 0.25)), Color.TRANSPARENT, 0, 12), b.grow_individual(0, 0, 0, -6))
		UI.icon(self, b.position + Vector2(24, 24), "chat" if said else "person", 28)
		draw_string(UI.font("round"), b.position + Vector2(48, 21), p["name"], HORIZONTAL_ALIGNMENT_LEFT, 200, 16, on)
		draw_string(UI.font(), b.position + Vector2(48, 40), p["last"] if said else p["where"], HORIZONTAL_ALIGNMENT_LEFT, 214, 12, Color(on, 0.65))
		if said and p["new"] > 0:
			draw_circle(Vector2(b.end.x - 58, b.get_center().y - 3), 10, UI.BLOOM, true, -1, true)
			draw_string(UI.font("bold"), Vector2(b.end.x - 68, b.get_center().y + 2), str(p["new"]), HORIZONTAL_ALIGNMENT_CENTER, 20, 13, UI.INK)
		hot(k, b.grow_individual(0, 0, -44, 0), func(): with = p["id"]; _load())
		knob("call%d" % i, Vector2(b.end.x - 24, b.position.y + 24), 15, "phone", _ring.bind(p["id"]), false, "Ring them", Color("1f8a5a")))


func _ring(id: int) -> void:
	game.sound("ding", 0.6)
	close()
	game.open("meet", {"id": id, "talk": true, "phone": true})


func _thread(q: Rect2, on: Color) -> void:
	var name: String = ""
	for p in data:
		if p["id"] == with:
			name = p["name"]
	if name == "":
		name = world.person(with).get("name", "")
	knob("back", q.position + Vector2(30, 66), 14, "back", func(): with = 0; _load(), false, "Back", Color("16424f"))
	draw_string(UI.font("round"), q.position + Vector2(54, 72), name, HORIZONTAL_ALIGNMENT_LEFT, 220, 18, on)
	knob("ring", Vector2(q.end.x - 30, q.position.y + 66), 15, "phone", _ring.bind(with), false, "Ring them", Color("1f8a5a"))
	# newest at the bottom, as many as fit
	var y := q.end.y - 74
	for i in range(far.size() - 1, -1, -1):
		var m: Dictionary = far[i]
		var v := UI.wrap(m["text"], 15, 220)
		var h := v.size() * 20.0 + 14.0
		y -= h + 8.0
		if y < q.position.y + 92:
			break
		var w := 0.0
		for l in v:
			w = maxf(w, UI.font().get_string_size(l, HORIZONTAL_ALIGNMENT_LEFT, -1, 15).x)
		var b := Rect2(q.end.x - 16 - w - 22 if m["me"] else q.position.x + 16, y, w + 22, h)
		draw_style_box(UI.box(Color("1f8a5a") if m["me"] else Color("1b5160"), Color.TRANSPARENT, 0, 12), b)
		for j in v.size():
			draw_string(UI.font(), b.position + Vector2(11, 21 + j * 20), v[j], HORIZONTAL_ALIGNMENT_LEFT, -1, 15, Color.WHITE)
	field("msg", Rect2(q.position.x + 12, q.end.y - 52, q.size.x - 80, 36), words, func(t): words = t, "Write to them", false, _send)
	knob("send", Vector2(q.end.x - 34, q.end.y - 34), 18, "arrow", _send, false, "Send", Color("1f8a5a"))


func _send() -> void:
	if words.strip_edges() != "":
		world.text_to(with, words)
		words = ""
		game.sound("tick", 0.6)
		_load()


# ------------------------------------------------------------- work on the board

const JOBS := [["fetch", "Bring something", "an item"], ["letter", "Carry a letter", "to whom"], ["hunt", "Kill a beast", "wolf, fox, bear..."], ["rescue", "Bring somebody home", "whom they took"], ["scout", "Look at the country", ""], ["favour", "Anything else", "in a few words"]]
const PINS := {"fetch": "gift", "letter": "letter", "hunt": "skull", "rescue": "cuffs", "scout": "map", "work": "hammer", "favour": "hand"}


func _board() -> void:
	var d: Dictionary = data[0] if data.size() > 0 else {}
	var r := Rect2((size - Vector2(1060, 660)) * 0.5, Vector2(1060, 660))
	modulate.a = clampf(age / 0.15, 0.0, 1.0)
	# oak and iron
	draw_style_box(UI.box(Color("4a3020"), UI.INK, 4, 16, 14), r)
	for i in 7:
		draw_line(r.position + Vector2(10, 94 * i + 40), r.position + Vector2(r.size.x - 10, 94 * i + 44), Color(0, 0, 0, 0.18), 3.0)
	hot("sheet", r, Callable())
	knob("close", r.position + Vector2(r.size.x - 6, 6), 15, "cross", close, false, "Close", UI.RUST)
	UI.pill(self, Rect2(r.position + Vector2(24, -18), Vector2(430, 42)), UI.DEEP)
	UI.text(self, r.position + Vector2(44, 12), "Wanted in %s" % d.get("town", "these parts"), 28, UI.PAPER, "title")
	button("own", Rect2(r.end.x - 300, r.position.y + 14, 260, 34), "Pin up something of your own" if not writing else "Back to the board", func(): writing = not writing, {"icon": "pen" if not writing else "back"})
	if writing:
		_pin(Rect2(r.position + Vector2(40, 80), Vector2(620, 520)))
	else:
		var v: Array = d.get("open", [])
		if v.is_empty():
			para(r.position + Vector2(40, 70), "Nothing but old nails. New work goes up overnight.", 560, 18, UI.PALE)
		for i in mini(v.size(), 6):
			_paper(v[i], Rect2(r.position + Vector2(34 + (i % 3) * 218, 66 + (i / 3) * 290), Vector2(204, 272)), i)
	# what one has already said one would do
	var m := Rect2(r.position + Vector2(704, 66), Vector2(326, 560))
	draw_style_box(UI.box(UI.DEEP, UI.INK, 3, 14), m)
	UI.text(self, m.position + Vector2(16, 28), "What you have taken on", 18, UI.SUN, "round")
	var mine: Array = d.get("mine", [])
	var y := m.position.y + 42
	if mine.is_empty():
		y += para(Vector2(m.position.x + 16, y), "Nothing yet.", 290, 15, UI.PALE) + 8
	for q in mine.slice(0, 4):
		UI.icon(self, Vector2(m.position.x + 28, y + 18), PINS.get(q["kind"], "hand"), 26)
		var h := para(Vector2(m.position.x + 48, y), q["terms"], 262, 15, UI.PAPER, 3)
		UI.text(self, Vector2(m.position.x + 48, y + h + 16), "%.0f coins, for %s, %d days left" % [q["pay"], q["by"], maxi(int(q["days"]), 0)], 12, UI.PALE, "text", 0, 262)
		if q["ready"]:
			button("in%d" % q["id"], Rect2(m.end.x - 116, y + h + 22, 100, 26), "Hand in", _hand.bind(q["id"]), {"icon": "check"})
		button("off%d" % q["id"], Rect2(m.position.x + 48, y + h + 22, 88, 26), "Give up", func(): world.drop_notice(q["id"]); _load(), {"tone": UI.RUST})
		y += h + 58
	var asked: Array = d.get("asked", [])
	if asked.size() > 0:
		UI.text(self, Vector2(m.position.x + 16, y + 18), "What you have asked for", 16, UI.SUN, "round")
		y += 24
		for q in asked.slice(0, 3):
			y += para(Vector2(m.position.x + 16, y), "%s (%s)" % [q["terms"], "somebody is on it" if q["taken"] else "no takers yet"], 294, 13, UI.PALE, 2) + 4
	UI.text(self, Vector2(m.position.x + 16, m.end.y - 138), "News", 16, UI.SUN, "round")
	var ny := m.end.y - 134
	for n in Array(d.get("news", [])).slice(0, 4):
		if ny < m.end.y - 30:
			ny += para(Vector2(m.position.x + 16, ny), n, 294, 12, UI.PALE, 2) + 3


func _paper(q: Dictionary, r: Rect2, i: int) -> void:
	var k := "n%d" % q["id"]
	var a := sin(q["id"] * 2.7) * 0.03 * (1.0 - warm(k))
	draw_set_transform(r.get_center() + Vector2(0, -6.0 * warm(k)), a, Vector2.ONE * (1.0 + 0.03 * warm(k)))
	var b := Rect2(-r.size * 0.5, r.size)
	draw_style_box(UI.box(Color("efe2c4") if i % 2 == 0 else Color("e8d6b0"), Color("a88a58"), 1, 3, 6), b)
	draw_circle(Vector2(0, b.position.y + 8), 6, Color("7a2a20"), true, -1, true)
	draw_circle(Vector2(-2, b.position.y + 6), 2, Color(1, 1, 1, 0.5), true, -1, true)
	var ink := Color("3a2618")
	UI.icon(self, b.position + Vector2(24, 34), PINS.get(q["kind"], "hand"), 30)
	var t := UI.wrap(q["terms"], 15, 146, "round")
	for j in mini(t.size(), 3):
		draw_string(UI.font("round"), b.position + Vector2(44, 32 + j * 18), t[j], HORIZONTAL_ALIGNMENT_LEFT, 152, 15, ink)
	var w := UI.wrap(q["text"], 13, 180)
	for j in mini(w.size(), 7):
		draw_string(UI.font(), b.position + Vector2(12, 96 + j * 17), w[j], HORIZONTAL_ALIGNMENT_LEFT, 184, 13, Color(ink, 0.85))
	draw_string(UI.font("bold"), b.position + Vector2(12, b.size.y - 34), "%.0f coins" % q["pay"], HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Color("8a3a18"))
	draw_string(UI.font(), b.position + Vector2(12, b.size.y - 14), q["by"], HORIZONTAL_ALIGNMENT_LEFT, 180, 12, Color(ink, 0.7))
	draw_set_transform(Vector2.ZERO)
	hot(k, r, _take.bind(q["id"]), "Take it down and say you will")


func _take(id: int) -> void:
	var e: String = world.take_notice(id)
	game.hud.toast(e if e != "" else "You put the notice in your pocket.", "letter")
	game.sound("leaves", 0.6)
	_load()


func _hand(id: int) -> void:
	var n: float = world.hand_in(id)
	if n > 0.0:
		game.hud.toast("%.0f coins, as agreed." % n, "coin")
		game.sound("coin", 0.8)
	_load()


func _pin(r: Rect2) -> void:
	draw_style_box(UI.box(Color("efe2c4"), Color("a88a58"), 1, 4, 8), r)
	var ink := Color("3a2618")
	for i in JOBS.size():
		button("j%d" % i, Rect2(r.position + Vector2(20 + (i % 3) * 196, 20 + (i / 3) * 44), Vector2(186, 36)), JOBS[i][1], func(): form["task"] = JOBS[i][0], {"on": form["task"] == JOBS[i][0], "icon": PINS[JOBS[i][0]]})
	var hint := ""
	for j in JOBS:
		if j[0] == form["task"]:
			hint = j[2]
	var y := r.position.y + 124
	if hint != "":
		draw_string(UI.font("bold"), Vector2(r.position.x + 20, y + 23), "What or whom", HORIZONTAL_ALIGNMENT_LEFT, -1, 15, ink)
		field("what", Rect2(r.position.x + 150, y, 300, 34), form["what"], func(t): form["what"] = t, hint)
		if form["task"] in ["fetch", "hunt"]:
			slider("count", Rect2(r.position.x + 470, y + 4, 90, 26), form["n"], 1, 20, func(v): form["n"] = int(v), "", 1.0)
			draw_string(UI.font("round"), Vector2(r.position.x + 574, y + 23), str(form["n"]), HORIZONTAL_ALIGNMENT_LEFT, -1, 16, ink)
	y += 50
	draw_string(UI.font("bold"), Vector2(r.position.x + 20, y + 20), "What you will pay", HORIZONTAL_ALIGNMENT_LEFT, -1, 15, ink)
	slider("pay", Rect2(r.position.x + 150, y, 300, 26), form["pay"], 0, 200, func(v): form["pay"] = v, "", 1.0)
	draw_string(UI.font("round"), Vector2(r.position.x + 470, y + 20), "%.0f coins, put by now" % form["pay"], HORIZONTAL_ALIGNMENT_LEFT, -1, 15, ink)
	y += 44
	draw_string(UI.font("bold"), Vector2(r.position.x + 20, y + 20), "In your own words", HORIZONTAL_ALIGNMENT_LEFT, -1, 15, ink)
	field("text", Rect2(r.position.x + 20, y + 30, 580, 36), form["text"], func(t): form["text"] = t, "why it matters")
	button("pin", Rect2(r.position.x + 20, y + 90, 200, 40), "Pin it up", func():
		var e: String = world.pin_notice(form["task"], form["what"], form["n"], form["pay"], form["text"])
		game.hud.toast(e if e != "" else "It is up. Somebody will want the money.", "letter")
		if e == "":
			writing = false
			game.sound("thud", 0.4)
		_load(), {"icon": "check"})


func _standing() -> void:
	var r := Rect2((size - Vector2(820, 560)) * 0.5, Vector2(820, 560))
	var q := sheet(r, "What they say of you", "star")
	for s in 2:
		var x := q.position.x + s * (q.size.x * 0.5 + 10)
		UI.text(self, Vector2(x, q.position.y + 16), ["In %s" % game.hud.me.get("town", "these parts"), "In the wide world"][s], 19, UI.SUN, "round")
		var v: Array = [data, far][s]
		if v.is_empty():
			UI.text(self, Vector2(x, q.position.y + 50), "Nothing. You could be anybody.", 16, UI.PALE)
		for i in v.size():
			var y := q.position.y + 34 + i * 34
			var bad: bool = v[i]["name"] in ["murderer", "thief", "thug", "despised", "heartbreaker"]
			UI.text(self, Vector2(x, y + 17), String(v[i]["name"]).capitalize(), 17)
			UI.tube(self, Rect2(x + 150, y + 4, q.size.x * 0.5 - 180, 15), v[i]["v"] * clampf((age - i * 0.03) / 0.4, 0.0, 1.0), UI.BLOOD if bad else UI.LEAF)
	var b: Dictionary = world.bounty()
	if b["wanted"] > 0.5:
		para(Vector2(q.position.x, q.end.y - 44), "There is a price of %.0f coins on your head. The watch will take it in money or in time." % b["wanted"], q.size.x, 16, UI.SUN)
	elif b.get("owed", 0.0) > 0.0:
		para(Vector2(q.position.x, q.end.y - 44), "%s expects a tithe of %.0f coins from you." % [b["lord"], b["owed"]], q.size.x, 16, UI.SUN)
