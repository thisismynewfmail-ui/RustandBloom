extends Screen
## Anything made of words: books, letters, who one knows, what one is known for.

var page := ""
var title := ""
var text := ""
var paper := "Book"  # what it is written on (`leaf.gd`), and the pictogram for that
var mark := "book"
var under := ""  # what was open before: a letter goes back on the board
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
	paper = o.get("paper", "Book")
	mark = o.get("sign", "book")
	under = o.get("under", "")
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
		# (nobody looks at an empty page for long: after a few seconds it says what it would have said anyway)
		var d: Dictionary = world.page_of(due[0], due[1], age > 6.0)
		if d.has("text"):
			title = d["title"]
			text = d["text"]
			due = []
			age = maxf(age, 0.3)
			game.sound("leaves", 0.3)
		elif not d.get("due", false):
			due = []


func paint() -> void:
	dim(0.35)
	match page:
		"book":
			if Leaf.KINDS.has(paper): _sheet()
			else: _book()
		"standing": _standing()
		"party": _party()
		"phone": _phone()
		"board": _board()
		_: _people()


## Away with it: and back to where it was taken from.
func put_away() -> void:
	if under == "":
		close()
		return
	page = under
	under = ""
	stops = false
	age = 0.3
	_load()
	game.sound("leaves", 0.3)


func key(e: InputEventKey) -> bool:
	if page == "book" and e.pressed and not e.echo and e.keycode == KEY_ESCAPE and under != "":
		put_away()
		return true
	return false


## Something on one sheet: it lies there as it is, and under it stands what it is.
func _sheet() -> void:
	var words := text if due.is_empty() else text.substr(0, int(age * 26.0) % (mini(text.length(), 170) + 1)) + "_"
	var n := Leaf.sheets(paper, title, words)
	leaf = clampi(leaf, 0, n - 1)
	modulate.a = clampf(age / 0.12, 0.0, 1.0)
	var r := Leaf.show(self, paper, title, words, leaf)
	hot("sheet", r, Callable())
	var b := Rect2(size.x * 0.5 - 330, minf(r.end.y + 16.0, size.y - 58.0), 660, 44)
	UI.shadow(self, b, 10)
	UI.card(self, b, UI.CARD, UI.EDGE)
	UI.icon(self, b.position + Vector2(25, 22), mark, 25)
	var kind := UI.width(paper.to_upper(), 12, "label")
	UI.text(self, b.position + Vector2(48, 27), paper.to_upper(), 12, UI.DIM, "label")
	var turn := 134.0 if n > 1 else 0.0
	UI.lit(self, b.position + Vector2(60 + kind, 28), title, 17, UI.GLOW, "label", 0, b.size.x - 60 - kind - 142 - turn)
	if n > 1:
		button("turn", Rect2(b.end.x - 268, b.position.y + 6, 126, 32), "Turn over" if leaf < n - 1 else "Turn back", func(): leaf = (leaf + 1) % n; game.sound("leaves", 0.4), {"size": 14})
	button("done", Rect2(b.end.x - 134, b.position.y + 6, 126, 32), "Put away", put_away, {"size": 14, "tone": "metal"})


const PER := 20  # lines to a page of a book
## Whatever is written by hand, and by what sort of a hand.
const HANDS := {"Diary": "hand", "Notebook": "hand", "Ledger": "hand", "Ship's papers": "hand", "Slate": "mono"}

## A log: what it is called, and what it says, two pages at a time.
func _book() -> void:
	var r := Rect2((size - Vector2(1150, 690)) * 0.5, Vector2(1150, 690))
	var q := sheet(r, "Log" if paper == "Book" else paper, mark, "lamp_green")
	var side := 132.0
	var wide := (q.size.x - side - 24.0) * 0.5
	var hand: String = HANDS.get(paper, "text")
	var px := 23 if hand == "hand" else 17
	var lines := UI.flow(text, px, wide - 36.0, hand)
	if not due.is_empty():
		# the hand is still moving
		lines = UI.flow(text.substr(0, int(age * 26.0) % 170) + "_", px, wide - 36.0, hand)
	var top := UI.flow(title, 24, wide * 2.0 - 40.0, "label")
	var head := 26.0 + top.size() * 30.0
	# at the side: what sort of thing it is, and how far one has got
	var pic := Rect2(q.position, Vector2(side, 158))
	draw_rect(pic, Color("2b3d5c"))
	for i in 27:
		draw_rect(Rect2(pic.position.x, pic.position.y + i * 6.0, pic.size.x, 2.4), Color("3c5480"))
	UI.icon(self, pic.get_center() + Vector2(2, 3), mark, 84, Color("101a2c"))
	UI.icon(self, pic.get_center(), mark, 84, Color("c9d6ea"))
	UI.frame(self, pic, Color("0a1322"), 2.0)
	var pages := ceili(lines.size() / float(PER * 2))
	var c := Rect2(q.position + Vector2(0, 168), Vector2(side, 118))
	UI.card(self, c)
	UI.lit(self, Vector2(c.get_center().x, c.position.y + 62), "%d" % (leaf + 1), 46, UI.GLOW, "head", 1)
	UI.text(self, Vector2(c.get_center().x, c.position.y + 94), "OF %d" % maxi(pages, 1), 15, UI.TEXT, "label", 1)
	# the title, and the text under it
	var x := q.position.x + side + 12.0
	var t := Rect2(x, q.position.y, wide * 2.0 + 12.0, head)
	UI.card(self, t)
	for i in top.size():
		UI.lit(self, t.position + Vector2(18, 33 + i * 30), top[i], 24, UI.GLOW, "label")
	for s in 2:
		var p := Rect2(x + s * (wide + 12.0), t.end.y + 10.0, wide, q.size.y - head - 10.0)
		UI.card(self, p)
		var step := minf((p.size.y - 26.0) / PER, 25.0)
		for i in PER:
			var j := (leaf * 2 + s) * PER + i
			if j < lines.size():
				UI.text(self, p.position + Vector2(18, 28 + i * step), lines[j], px, UI.TEXT, hand)
	# the keys one turns it with
	var kx := r.end.x - UI.FRAME[4] - 27.0
	var y := r.end.y - UI.FRAME[3] - 190.0
	for k in [["first", "up2", 0], ["back", "up", leaf - 1], ["next", "down", leaf + 1], ["last", "down2", pages - 1]]:
		var b := Rect2(kx, y, 24, 30)
		var to: int = k[2]
		if to >= 0 and to < pages and to != leaf:
			button(k[0], b, "", func(): leaf = to; game.sound("leaves", 0.4), {"icon": k[1]})
		else:
			UI.plate(self, "gkey_off", b)
			UI.icon(self, b.get_center(), k[1], 14, UI.FAINT)
		y += 35.0
	button("done", Rect2(kx, y, 24, 48), "", put_away, {"icon": "enter", "tip": "Put it away"})


func _people() -> void:
	var r := Rect2((size - Vector2(1060, 690)) * 0.5, Vector2(1060, 690))
	var q := sheet(r, "People you know", "people")
	if data.is_empty():
		nothing(q, "people", "Nobody yet. They will have noticed you before you notice them.")
		return
	UI.text(self, q.position + Vector2(66, 14), "WHO, AND WHERE", 12, UI.DIM, "label")
	UI.text(self, q.position + Vector2(404, 14), "WHAT THEY ARE UP TO", 12, UI.DIM, "label")
	UI.text(self, q.position + Vector2(748, 14), "LIKING AND LOVE", 12, UI.DIM, "label")
	rows("p", Rect2(q.position + Vector2(0, 22), q.size - Vector2(26, 22)), data.size(), 58.0, _person_row)
	pager("p", r)


func _person_row(i: int, b: Rect2) -> void:
	var p: Dictionary = data[i]
	var k := "p%d" % i
	UI.row(self, b, i, false, warm(k) > 0.3)
	var sign_name: String = "heart" if p["love"] > 0.4 else ("skull" if not p["alive"] else ("angry" if p["like"] < -0.3 else "person"))
	var pic := Rect2(b.position + Vector2(10, 7), Vector2(44, 44))
	UI.card(self, pic, UI.CARD if p["alive"] else UI.ROW_LOW)
	UI.icon(self, pic.get_center(), sign_name, 30, UI.ROSE if sign_name == "heart" else (UI.RED if sign_name == "angry" else (UI.GLOW if p["alive"] else UI.DIM)))
	UI.text(self, b.position + Vector2(66, 26), p["name"], 18, UI.GLOW if p["alive"] else UI.DIM, "label", 0, 320)
	UI.text(self, b.position + Vector2(66, 46), p["where"], 14, UI.DIM, "text", 0, 320)
	UI.text(self, b.position + Vector2(404, 35), sentence(p["status"]), 15, UI.TEXT if p["alive"] else UI.DIM, "text", 0, 330)
	var x := b.position.x + 748
	var like: float = (p["like"] + 1.0) * 0.5
	UI.bar(self, Rect2(x, b.position.y + 11, 130, 15), like, UI.tone(like))
	UI.bar(self, Rect2(x, b.position.y + 32, 130, 15), p["love"], "red", "heart")
	hot(k, b, func(): game.open("person", {"id": p["id"]}))
	knob("f%d" % i, Vector2(b.end.x - 28, b.get_center().y), 16, "heart", func(): world.favourite(p["id"], not p["favourite"]); _keep(p), p["favourite"], "Keep them in your thoughts, and on the title page", UI.ROSE)


## The favourite waits beside the title when the game next opens.
func _keep(p: Dictionary) -> void:
	Prefs.put("favourite", world.likeness(p["id"]) if not p["favourite"] else {})
	_load()


func _party() -> void:
	var r := Rect2((size - Vector2(900, 610)) * 0.5, Vector2(900, 610))
	var q := sheet(r, "Those who walk with you", "people")
	if data.is_empty():
		nothing(q, "person", "You walk alone. Someone who likes you, or owes you, or has nowhere better to be might come if asked.")
	rows("q", q, data.size(), 96.0, func(i: int, b: Rect2):
		var p: Dictionary = data[i]
		var c := b.grow_individual(0, 0, 0, -8)
		UI.card(self, c)
		UI.lit(self, c.position + Vector2(16, 28), "%s, %s" % [p["name"], p["role"]], 18, UI.GLOW, "label", 0, 420)
		UI.text(self, c.position + Vector2(16, 49), sentence(p["status"]), 15, UI.TEXT, "text", 0, 420)
		for j in 3:
			var v: float = p[["blood", "food", "sleep"][j]]
			UI.bar(self, Rect2(c.position + Vector2(16 + j * 140, 60), Vector2(130, 17)), v, UI.tone(v), ["blood", "food", "moon"][j])
		for j in 3:
			button("o%d%d" % [i, j], Rect2(c.end.x - 342 + j * 112, c.position.y + 24, 106, 40), ["Follow", "Wait", "Go home"][j], func(): world.order(p["id"], ["follow", "wait", "home"][j]); _load(), {"tone": "green" if j < 2 else "metal"}))


## A handset reaches anyone else who carries one.
func _phone() -> void:
	var r := Rect2(size.x * 0.5 - 225, size.y * 0.5 - 370, 450, 740)
	# an aerial, and the grille one listens at
	UI.plate(self, "slab", Rect2(r.position + Vector2(46, -46), Vector2(16, 58)))
	UI.plate(self, "slab", Rect2(r.position + Vector2(40, -8), Vector2(28, 16)))
	var q := sheet(r, "Handset", "phone", "lamp_ice")
	UI.prompt(self, Rect2(q.position, Vector2(q.size.x, 38)), "%s  %s" % [game.hud.me.get("time", ""), game.hud.me.get("town", "")])
	q = q.grow_individual(0, -48, 0, 0)
	if not world.carries("handset"):
		nothing(q, "phone", "You have no handset.")
		return
	if with > 0:
		_thread(q)
		return
	var v := data.filter(func(p): return p["phone"] and p["alive"])
	# letters first, then everyone who could be rung
	for l in far:
		v = v.filter(func(p): return p["id"] != l["id"])
	var h := UI.heading(self, q.position, "Messages and numbers", q.size.x)
	if v.is_empty() and far.is_empty():
		para(q.position + Vector2(4, h), "Nobody you know carries one.", q.size.x, 16, UI.DIM)
	rows("ph", Rect2(q.position + Vector2(0, h), q.size - Vector2(0, h)), far.size() + v.size(), 58.0, func(i: int, b: Rect2):
		var k := "ph%d" % i
		var said: bool = i < far.size()
		var p: Dictionary = far[i] if said else v[i - far.size()]
		UI.row(self, b, i, false, warm(k) > 0.3)
		UI.icon(self, b.position + Vector2(28, 29), "chat" if said else "person", 27)
		UI.text(self, b.position + Vector2(54, 25), p["name"], 17, UI.GLOW, "label", 0, b.size.x - 130)
		UI.text(self, b.position + Vector2(54, 45), p["last"] if said else p["where"], 14, UI.DIM, "text", 0, b.size.x - 130)
		if said and p["new"] > 0:
			var c := Rect2(b.end.x - 78, b.get_center().y - 10, 22, 20)
			draw_rect(c, UI.AMBER)
			UI.text(self, Vector2(c.get_center().x, c.end.y - 5), str(p["new"]), 14, Color("2a1400"), "label", 1)
		hot(k, b.grow_individual(0, 0, -48, 0), func(): with = p["id"]; _load())
		knob("call%d" % i, Vector2(b.end.x - 26, b.get_center().y), 17, "phone", _ring.bind(p["id"]), false, "Ring them"))


func _ring(id: int) -> void:
	game.sound("ding", 0.6)
	close()
	game.open("meet", {"id": id, "talk": true, "phone": true})


func _thread(q: Rect2) -> void:
	var name: String = ""
	for p in data:
		if p["id"] == with:
			name = p["name"]
	if name == "":
		name = world.person(with).get("name", "")
	knob("back", q.position + Vector2(17, 17), 17, "back", func(): with = 0; _load(), false, "Back")
	UI.lit(self, q.position + Vector2(46, 24), name, 18, UI.GLOW, "label", 0, q.size.x - 96)
	knob("ring", Vector2(q.end.x - 17, q.position.y + 17), 17, "phone", _ring.bind(with), false, "Ring them")
	UI.hair(self, Rect2(q.position.x, q.position.y + 42, q.size.x, 1), UI.EDGE)
	# newest at the bottom, as many as fit
	var y := q.end.y - 54
	for i in range(far.size() - 1, -1, -1):
		var m: Dictionary = far[i]
		var v := UI.flow(m["text"], 16, 250)
		var h := v.size() * 21.0 + 14.0
		y -= h + 8.0
		if y < q.position.y + 48:
			break
		var w := 0.0
		for l in v:
			w = maxf(w, UI.width(l, 16))
		var b := Rect2(q.end.x - w - 24 if m["me"] else q.position.x, y, w + 24, h)
		UI.card(self, b, UI.CARD_HIGH if m["me"] else UI.ROW, UI.EDGE if m["me"] else Color("343750"))
		draw_rect(Rect2(b.end.x - 3 if m["me"] else b.position.x, b.position.y, 3, h), UI.GLOW if m["me"] else UI.ICE)
		for j in v.size():
			UI.text(self, b.position + Vector2(12, 21 + j * 21), v[j], 16, Color("c8ffee") if m["me"] else UI.TEXT)
	field("msg", Rect2(q.position.x, q.end.y - 38, q.size.x - 46, 38), words, func(t): words = t, "Write to them", false, _send)
	button("send", Rect2(q.end.x - 40, q.end.y - 38, 40, 38), "", _send, {"icon": "enter", "tip": "Send"})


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
	var r := Rect2((size - Vector2(1210, 730)) * 0.5, Vector2(1210, 730))
	var q := sheet(r, "Wanted", "news")
	var side := 344.0
	var wide := q.size.x - side - 16.0
	UI.prompt(self, Rect2(q.position, Vector2(wide - 292, 40)), "Work in %s" % d.get("town", "these parts"))
	button("own", Rect2(q.position.x + wide - 284, q.position.y, 284, 40), "Pin up something of your own" if not writing else "Back to the board", func(): writing = not writing, {"icon": "pen" if not writing else "back", "size": 15, "tone": "metal" if writing else "green"})
	var z := Rect2(q.position + Vector2(0, 52), Vector2(wide, q.size.y - 52))
	# letters for whoever is standing here, and whatever else people have pinned up
	var also: Array = d.get("letters", []).map(func(l): return [l, true]) + d.get("pinned", []).map(func(l): return [l, false])
	if not writing and also.size() > 0:
		var tall := 104.0
		z.size.y -= tall + 10.0
		var wide4 := (wide - 30.0) / 4.0
		var first := clampi(_from, 0, maxi(also.size() - 4, 0))
		for i in mini(also.size() - first, 4):
			_leaflet(also[first + i][0], also[first + i][1], Rect2(z.position.x + i * (wide4 + 10.0), z.end.y + 10.0, wide4, tall))
		if also.size() > 4:
			for k in [["pback", "back", -1, 0], ["pnext", "arrow", 1, 1]]:
				var kb := Rect2(z.position.x + (wide - 26.0 if k[3] == 1 else 0.0), z.end.y + 48.0, 26, 30)
				button(k[0], kb, "", func(): _from = clampi(first + k[2], 0, also.size() - 4), {"icon": k[1]})
	if writing:
		_pin(z)
	else:
		var v: Array = d.get("open", [])
		if v.is_empty():
			nothing(z, "news", "Nothing on it. New work goes up overnight.")
		var each := Vector2((wide - 20.0) / 3.0, (z.size.y - 10.0) * 0.5)
		for i in mini(v.size(), 6):
			_paper(v[i], Rect2(z.position + Vector2((i % 3) * (each.x + 10.0), (i / 3) * (each.y + 10.0)), each))
	# what one has already said one would do
	var m := Rect2(q.end.x - side, q.position.y, side, q.size.y)
	var y := m.position.y
	y += UI.heading(self, Vector2(m.position.x, y), "Taken on", side)
	var mine: Array = d.get("mine", [])
	if mine.is_empty():
		y += para(Vector2(m.position.x + 2, y - 4), "Nothing yet.", side, 16, UI.DIM) + 8
	for n in mine.slice(0, 4):
		var t := UI.flow(n["terms"], 15, side - 56.0)
		var lines := mini(t.size(), 3)
		var c := Rect2(m.position.x, y, side, 62.0 + lines * 20.0)
		UI.card(self, c, UI.CARD if n["ready"] else UI.CARD_LOW, UI.EDGE)
		UI.icon(self, c.position + Vector2(23, 25), PINS.get(n["kind"], "hand"), 25)
		for j in lines:
			UI.text(self, c.position + Vector2(46, 20 + j * 20), t[j], 15, UI.TEXT)
		UI.text(self, c.position + Vector2(46, 20 + lines * 20), "%.0f coins, for %s, %d days left" % [n["pay"], n["by"], maxi(int(n["days"]), 0)], 13, UI.AMBER, "text", 0, side - 56)
		button("off%d" % n["id"], Rect2(c.position.x + 46, c.end.y - 33, 96, 27), "Give up", func(): world.drop_notice(n["id"]); _load(), {"tone": "red", "size": 13})
		if n["ready"]:
			button("in%d" % n["id"], Rect2(c.end.x - 122, c.end.y - 33, 114, 27), "Hand in", _hand.bind(n["id"]), {"icon": "check", "size": 13, "tone": "amber"})
		y += c.size.y + 7
	var asked: Array = d.get("asked", [])
	if asked.size() > 0:
		y += 4 + UI.heading(self, Vector2(m.position.x, y + 4), "What you have asked for", side)
		for n in asked.slice(0, 3):
			y += para(Vector2(m.position.x + 2, y - 4), "%s (%s)" % [n["terms"], "somebody is on it" if n["taken"] else "no takers yet"], side - 4, 15, UI.TEXT, 2) + 4
	var news: Array = Array(d.get("news", [])).slice(0, 5)
	var ny := maxf(y + 10.0, m.end.y - 176.0)
	if news.size() > 0 and ny < m.end.y - 50.0:
		ny += UI.heading(self, Vector2(m.position.x, ny), "News", side)
		for n in news:
			if ny < m.end.y - 38:
				draw_rect(Rect2(m.position.x + 2, ny + 6, 3, 3), UI.DIM)
				ny += para(Vector2(m.position.x + 12, ny - 4), n, side - 14, 14, UI.DIM, 2) + 4


var _from := 0


## Something pinned up that is not work: a letter for you, a complaint, somebody who is missed.
func _leaflet(l: Dictionary, mine: bool, r: Rect2) -> void:
	var k := "l%d" % l["id"]
	var on := warm(k) > 0.3
	UI.card(self, r, UI.CARD_HIGH if on else UI.CARD, UI.AMBER if mine else (UI.ICE if on else Color.TRANSPARENT))
	UI.icon(self, r.position + Vector2(22, 22), l["sign"], 25, UI.AMBER if mine else UI.GLOW)
	UI.text(self, r.position + Vector2(42, 20), "FOR YOU" if mine else String(l["paper"]).to_upper(), 11, UI.AMBER if mine else UI.DIM, "label", 0, r.size.x - 50)
	UI.text(self, r.position + Vector2(42, 37), l["title"], 15, UI.GLOW, "label", 0, r.size.x - 50)
	var body := String(l["text"]).split("\n\n")
	# (the date and the greeting are not what one reads from across the square)
	var shown: String = " ".join(body.slice(1 if body.size() > 2 else 0))
	var t := UI.flow("Sealed, and it has your name on it." if mine else shown, 14, r.size.x - 22.0)
	for i in mini(t.size(), 3):
		UI.text(self, r.position + Vector2(12, 58 + i * 17), t[i], 14, UI.TEXT if not l["read"] else UI.DIM)
	hot(k, r, _open_letter.bind(l["id"]), "Take it, and read it" if mine else "Read it")


func _open_letter(id: int) -> void:
	var g: Dictionary = world.read_letter(id)
	if g.is_empty():
		game.hud.toast("It has gone.", "letter")
		_load()
		return
	page = "book"
	under = "board"
	title = g["title"]
	text = g["text"]
	paper = g["paper"]
	mark = g["sign"]
	leaf = 0
	age = 0.0
	game.sound("leaves", 0.4)


## One notice: what is wanted, in whose words, and what it pays.
func _paper(n: Dictionary, r: Rect2) -> void:
	var k := "n%d" % n["id"]
	var on := warm(k) > 0.3
	UI.card(self, r, UI.CARD_HIGH if on else UI.CARD, UI.ICE if on else Color.TRANSPARENT)
	var pic := Rect2(r.position + Vector2(10, 10), Vector2(52, 52))
	draw_rect(pic, Color("2b3d5c"))
	for i in 9:
		draw_rect(Rect2(pic.position.x, pic.position.y + i * 6.0, pic.size.x, 2.4), Color("3c5480"))
	UI.icon(self, pic.get_center(), PINS.get(n["kind"], "hand"), 34, Color("c9d6ea"))
	var t := UI.flow(n["terms"], 16, r.size.x - 82.0, "label")
	for j in mini(t.size(), 3):
		UI.text(self, r.position + Vector2(72, 25 + j * 19), t[j], 16, UI.GLOW, "label")
	var w := UI.flow(n["text"], 15, r.size.x - 24.0)
	var room := int((r.size.y - 138.0) / 20.0)
	for j in mini(w.size(), room):
		UI.text(self, r.position + Vector2(12, 90 + j * 20), w[j], 15, UI.TEXT)
	var foot := Rect2(r.position.x, r.end.y - 44, r.size.x, 44)
	draw_rect(foot, Color(0, 0, 0, 0.28))
	UI.icon(self, foot.position + Vector2(22, 22), "coin", 20, UI.AMBER)
	UI.lit(self, foot.position + Vector2(40, 28), "%.0f" % n["pay"], 18, UI.AMBER, "label")
	UI.text(self, Vector2(foot.end.x - 10, foot.position.y + 27), n["by"], 14, UI.TEXT, "text", 2, r.size.x - 110)
	hot(k, r, _take.bind(n["id"]), "Take it down and say you will")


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
	UI.card(self, r, UI.CARD_LOW, UI.EDGE)
	r = r.grow(-18)
	var y := r.position.y
	y += UI.heading(self, Vector2(r.position.x, y), "What kind of work it is", r.size.x)
	var w := (r.size.x - 16.0) / 3.0
	for i in JOBS.size():
		button("j%d" % i, Rect2(r.position.x + (i % 3) * (w + 8), y + (i / 3) * 48, w, 42), JOBS[i][1], func(): form["task"] = JOBS[i][0], {"on": form["task"] == JOBS[i][0], "icon": PINS[JOBS[i][0]], "left": true, "size": 15})
	y += 108
	var hint := ""
	for j in JOBS:
		if j[0] == form["task"]:
			hint = j[2]
	if hint != "":
		y += UI.heading(self, Vector2(r.position.x, y), "What or whom", r.size.x)
		field("what", Rect2(r.position.x, y, 320, 38), form["what"], func(t): form["what"] = t, hint)
		if form["task"] in ["fetch", "hunt"]:
			slider("count", Rect2(r.position.x + 344, y + 4, 200, 30), form["n"], 1, 20, func(v): form["n"] = int(v), str(form["n"]), 1.0)
		y += 54
	y += UI.heading(self, Vector2(r.position.x, y), "What you will pay", r.size.x)
	slider("pay", Rect2(r.position.x, y, 544, 30), form["pay"], 0, 200, func(v): form["pay"] = v, "%.0f coins" % form["pay"], 1.0)
	y += 36
	UI.text(self, Vector2(r.position.x + 2, y + 14), "It is put by now, and paid when the work is done.", 15, UI.DIM)
	y += 32
	y += UI.heading(self, Vector2(r.position.x, y), "In your own words", r.size.x)
	field("text", Rect2(r.position.x, y, r.size.x, 40), form["text"], func(t): form["text"] = t, "why it matters")
	button("pin", Rect2(r.end.x - 240, r.end.y - 52, 240, 52), "Pin it up", func():
		var e: String = world.pin_notice(form["task"], form["what"], form["n"], form["pay"], form["text"])
		game.hud.toast(e if e != "" else "It is up. Somebody will want the money.", "letter")
		if e == "":
			writing = false
			game.sound("thud", 0.4)
		_load(), {"icon": "check", "tone": "amber", "size": 19})


func _standing() -> void:
	var r := Rect2((size - Vector2(940, 600)) * 0.5, Vector2(940, 600))
	var q := sheet(r, "What they say of you", "star")
	var half := (q.size.x - 24.0) * 0.5
	for s in 2:
		var x := q.position.x + s * (half + 24)
		var y := q.position.y + UI.heading(self, Vector2(x, q.position.y), ["In %s" % game.hud.me.get("town", "these parts"), "In the wide world"][s], half)
		var v: Array = [data, far][s]
		if v.is_empty():
			UI.text(self, Vector2(x + 2, y + 16), "Nothing. You could be anybody.", 16, UI.DIM)
		for i in v.size():
			var bad: bool = v[i]["name"] in ["murderer", "thief", "thug", "despised", "heartbreaker"]
			var b := Rect2(x, y + i * 36, half, 36)
			UI.row(self, b, i)
			UI.text(self, b.position + Vector2(12, 24), String(v[i]["name"]).capitalize(), 17, UI.RED if bad else UI.TEXT)
			UI.bar(self, Rect2(b.position.x + 160, b.position.y + 9, half - 174, 18), v[i]["v"] * clampf((age - i * 0.03) / 0.4, 0.0, 1.0), "red" if bad else "green")
	var b: Dictionary = world.bounty()
	var word := ""
	if b["wanted"] > 0.5:
		word = "There is a price of %.0f coins on your head. The watch will take it in money or in time." % b["wanted"]
	elif b.get("owed", 0.0) > 0.0:
		word = "%s expects a tithe of %.0f coins from you." % [b["lord"], b["owed"]]
	if word != "":
		var c := Rect2(q.position.x, q.end.y - 48, q.size.x, 48)
		UI.card(self, c, UI.EMBER.darkened(0.4), UI.AMBER.darkened(0.3))
		UI.beacon(self, c.position + Vector2(26, 24), "warn", 24, UI.AMBER)
		UI.text(self, c.position + Vector2(52, 30), word, 16, Color("ffe2b0"), "text", 0, c.size.x - 64)
