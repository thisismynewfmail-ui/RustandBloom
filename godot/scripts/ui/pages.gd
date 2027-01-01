extends Screen
## Anything made of words: books, letters, who one knows, what one is known for.

## Three of the pages are about people, and lie in the same window: which, what its tab says and
## shows, and what the window is called then.
const FOLK := [["people", "Who you know", "company", "People you know"], ["party", "Who walks with you", "suit", "Those who walk with you"], ["standing", "What they say", "medal", "What they say of you"]]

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
var _folded := {}  # what is on the page of a book, cut into lines, by how wide they are


func begin(o: Dictionary) -> void:
	page = o.get("page", "book")
	title = o.get("title", "")
	text = o.get("text", "")
	paper = o.get("paper", "Book")
	mark = o.get("sign", "book")
	under = o.get("under", "")
	stops = page == "book"
	_aside_with()
	with = o.get("with", 0)
	if o.get("kind", 0) > 0:
		due = [o["seed"], o["kind"]]
	_load()


## What lies there as it is, a letter or a stone, has the whole table to itself; whatever is shown on glass leaves the consoles be.
func _aside_with() -> void:
	keeps = "" if page == "book" and Leaf.KINDS.has(paper) else "desk"


func _load() -> void:
	match page:
		"people": data = world.acquaintances()
		"phone":
			data = world.acquaintances()
			far = world.thread(with) if with > 0 else world.letters()
		"board": data = [world.board()]
		# (and after those who walk along, those one has the papers for who are somewhere else)
		"party": data = world.party() + world.droids_mine()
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


## The key of another of the three pages about people turns to it. And what was taken off a board goes back on it.
func key(e: InputEventKey) -> bool:
	if page == "book" and under != "" and e.pressed and not e.echo and e.keycode == KEY_ESCAPE:
		put_away()
		return true
	for f: Array in FOLK:
		if e.is_action(f[0]) and page != f[0] and FOLK.any(func(g: Array): return g[0] == page):
			_turn(f[0])
			return true
	return false


func _turn(to: String) -> void:
	page = to
	roll_to("p", 0)
	_load()


func paint() -> void:
	dim(0.35)
	match page:
		"book":
			if Leaf.KINDS.has(paper): _sheet()
			else: _book()
		"phone": _phone()
		"board": _board()
		_: _folk()


## Away with it: and back to where it was taken from.
func put_away() -> void:
	if under == "":
		close()
		return
	page = under
	under = ""
	stops = false
	_aside_with()
	age = 0.3
	_load()
	game.sound("leaves", 0.3)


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


# ------------------------------------------------------------- glass

## A line of green glass, as the recipes in the pack are: bright when something can be done with
## it, dark when not. Returns where it lies.
func _glass(id: String, b: Rect2, live := true, on := false) -> Rect2:
	var hover := id != "" and warm(id) > 0.3
	b = UI.snap(Rect2(b.position, b.size - Vector2(0, 4.0)))
	draw_rect(b, (Color("005c46") if on or hover else Color("002e24")) if live else (Color("00281f") if on or hover else Color("001711")))
	if on:
		UI.frame(self, b, UI.GLOW if live else UI.DIM, 1.0)
	return b


## The black square at the left of such a line, and the picture in it: a painted one, or a flat
## one in some colour where nobody has painted it.
func _shown(q: Rect2, name: String, live := true, tint := UI.GLOW) -> void:
	q = UI.snap(q)
	draw_rect(q, UI.BLACK)
	UI.frame(self, q, Color("0a4a3a") if live else Color("05281f"), 1.0)
	var px := minf(q.size.x, q.size.y) * 0.68
	if BloomArt.has_emblem(name):
		UI.emblem(self, q.get_center(), name, px, 1.0 if live else 0.5)
	else:
		UI.icon(self, q.get_center(), name, px * 0.94, Color(tint, 1.0 if live else 0.6))


## A piece of metal with its name in it, and black glass let into that. Returns the glass.
## `room`: how much of its edge the name may take, where something else is let into it as well.
func _panel(r: Rect2, s: String, room := 0.0) -> Rect2:
	var g := UI.panel(self, r, UI.fit(UI.cut(s), 13, "title", room))
	draw_rect(g, UI.BLACK)
	return g


## What stands in a column, over it.
func _head(p: Vector2, s: String, sign_name: String) -> void:
	UI.emblem(self, p + Vector2(7, -4), sign_name, 14.0, 0.85)
	UI.text(self, p + Vector2(20, 0), s.to_upper(), 12, UI.DIM, "label")


## A key of glass with a painted picture on it.
func _glass_key(id: String, r: Rect2, name: String, fn: Callable, tip := "") -> void:
	UI.pane_key(self, r, name, 1 if warm(id) > 0.4 else 0)
	hot(id, r, fn, tip)


## A key in the upper edge of a panel, as the one that sorts the pack.
func _edge_key(id: String, r: Rect2, s: String, sign_name: String, fn: Callable, tip := "") -> void:
	UI.plate(self, "gkey_hot" if warm(id) > 0.4 else "gkey", r)
	UI.icon(self, r.position + Vector2(17, r.size.y * 0.5), sign_name, 13.0)
	UI.text(self, r.position + Vector2(30, r.size.y * 0.5 + 5.2), s.to_upper(), 13, UI.TEXT, "label", 0, r.size.x - 38)
	hot(id, r, fn, tip)


# ------------------------------------------------------------- people

## The window the three pages about people share, with a tab for each.
func _folk() -> void:
	var at := 0
	for i in FOLK.size():
		if FOLK[i][0] == page:
			at = i
	var r := middle(1140, 640)
	var q := sheet(r, FOLK[at][3], FOLK[at][2])
	r.position = q.position - Vector2(23, 24)
	q = Rect2(r.position + Vector2(22, 22), Vector2(r.size.x - 92, r.size.y - 46))
	tabs("t", Rect2(q.position + Vector2(0, 5), Vector2(q.size.x, 34)), FOLK.map(func(f: Array): return [f[1], f[2]]), at, func(i: int): _turn(FOLK[i][0]))
	var z := Rect2(q.position + Vector2(0, 50), q.size - Vector2(0, 50))
	match page:
		"party": _party(z, r)
		"standing": _standing(z)
		_: _people(z, r)


func _tally(z: Rect2, s: String) -> void:
	UI.text(self, Vector2(z.end.x - 2, z.position.y - 22), s, 14, UI.DIM, "label", 2)


func _people(z: Rect2, whole: Rect2) -> void:
	if data.is_empty():
		nothing(z, "people", "Nobody yet. They will have noticed you before you notice them.")
		return
	_tally(z, "one person" if data.size() == 1 else "%d people" % data.size())
	var x := z.position.x
	_head(Vector2(x + 54, z.position.y + 13), "Who, and where", "pin")
	_head(Vector2(x + 382, z.position.y + 13), "What they are up to", "hourglass")
	_head(Vector2(x + 752, z.position.y + 13), "Liking, and love", "fun")
	rows("p", Rect2(z.position + Vector2(0, 21), z.size - Vector2(0, 21)), data.size(), 52.0, _person_row, false)
	pager("p", whole, 9)


## What somebody thinks of one, as a face; the colour of those nobody has painted; and in words.
static func _face(p: Dictionary) -> Array:
	if not p["alive"]:
		return ["skull", UI.STEEL, "Dead"]
	if p["love"] > 0.4:
		return ["heart", UI.ROSE, "Loves you"]
	if p["like"] < -0.3:
		return ["angry", UI.RED, "Cannot stand you"]
	return ["fun", UI.GLOW, "Likes you"] if p["like"] > 0.35 else ["bored", UI.GLOW, "Has no great opinion of you"]


func _person_row(i: int, b: Rect2) -> void:
	var p: Dictionary = data[i]
	var k := "p%d" % i
	var alive: bool = p["alive"]
	b = _glass(k, b, alive)
	var face := _face(p)
	var q := Rect2(b.position + Vector2(5, 5), Vector2(38, 38))
	_shown(q, face[0], alive, face[1])
	var tip: String = face[2] if q.has_point(mouse) else ""
	# the name, and small signs for what one has to do with them
	var signs := []
	if p["partner"]:
		signs.append(["heart", UI.ROSE, "Married to you"])
	if p["follows"]:
		signs.append(["suit", UI.GLOW, "Walks with you"])
	if p["phone"]:
		signs.append(["handset", UI.GLOW, "Carries a handset"])
	var room := 312.0 - signs.size() * 19.0
	UI.text(self, b.position + Vector2(54, 20), p["name"], 16, Color("2fe0ae") if alive else Color("4b8674"), "label", 0, room)
	var x := b.position.x + 54.0 + minf(UI.width(p["name"], 16, "label"), room) + 14.0
	for s: Array in signs:
		if BloomArt.has_emblem(s[0]):
			UI.emblem(self, Vector2(x, b.position.y + 14.5), s[0], 15.0, 1.0 if alive else 0.5)
		else:
			UI.icon(self, Vector2(x, b.position.y + 14.5), s[0], 13.0, s[1])
		if Rect2(x - 9.0, b.position.y + 5.0, 18.0, 19.0).has_point(mouse):
			tip = s[2]
		x += 19.0
	UI.text(self, b.position + Vector2(54, 38), sentence(p["where"]), 13, Color("5fa892") if alive else Color("35705f"), "text", 0, 312)
	# what they are doing may need a second line
	var v := UI.flow(sentence(p["status"]), 14, 350.0)
	var tone := Color("8fcdb8") if alive else Color("e8687e")
	for j in mini(v.size(), 2):
		var s: String = v[j] if j == 0 or v.size() < 3 else v[j] + "..."
		UI.text(self, Vector2(b.position.x + 382, b.position.y + (29.0 if v.size() == 1 else 20.0 + j * 17.0)), s, 14, tone, "text", 0, 354)
	x = b.position.x + 752.0
	var like: float = (p["like"] + 1.0) * 0.5
	for g: Array in [["fun", like, UI.tone(like), 9.0], ["heart", p["love"], "red", 27.0]]:
		if g[0] == "heart":
			UI.icon(self, Vector2(x + 7, b.position.y + g[3] + 7), "heart", 11.0, Color(UI.ROSE, 0.9 if g[1] > 0.02 else 0.35))
		else:
			UI.emblem(self, Vector2(x + 7, b.position.y + g[3] + 7), g[0], 12.0, 0.9 if alive else 0.4)
		UI.bar(self, Rect2(x + 20, b.position.y + g[3], 208, 13), g[1] if alive else 0.0, g[2])
	hot(k, b, func(): game.open("person", {"id": p["id"]}), tip)
	knob("f%d" % i, Vector2(b.end.x - 25, b.get_center().y), 16, "heart", func(): world.favourite(p["id"], not p["favourite"]); _keep(p), p["favourite"], "Keep them in your thoughts, and on the title page", UI.ROSE)


## The favourite waits beside the title when the game next opens.
func _keep(p: Dictionary) -> void:
	Prefs.put("favourite", world.likeness(p["id"]) if not p["favourite"] else {})
	_load()


func _party(z: Rect2, whole: Rect2) -> void:
	if data.is_empty():
		nothing(z, "person", "You walk alone. Someone who likes you, or owes you, or has nowhere better to be might come if asked.")
		return
	var away := data.filter(func(p): return p.get("elsewhere", false)).size()
	var along := data.size() - away
	_tally(z, ("nobody" if along == 0 else ("one of them" if along == 1 else "%d of them" % along)) + ("" if away == 0 else ", and %s elsewhere who %s yours" % ["one" if away == 1 else str(away), "is" if away == 1 else "are"]))
	rows("q", z, data.size(), 104.0, _companion, false)
	pager("q", whole, 4)


## One who walks along: how they are, and what one can tell them to do.
func _companion(i: int, b: Rect2) -> void:
	var p: Dictionary = data[i]
	var g := _panel(b.grow_individual(0, 0, 0, -8), "%s, %s" % [p["name"], p["role"]])
	var face := _face({"alive": true, "love": 0.0, "like": p["like"]})
	var sq := UI.snap(Rect2(g.position + Vector2(8, 8), Vector2(g.size.y - 16, g.size.y - 16)))
	if p["droid"]:
		# (whoever was made has a face of their own there, whatever has become of the rest of them)
		draw_rect(sq, UI.BLACK)
		DroidCard.picture(self, sq.grow(-3.0), p["face"], world, 1.0 if p["on"] else 0.5)
		UI.frame(self, sq, Color("0a4a3a"), 1.0)
	else:
		_shown(sq, face[0], true, face[1])
	var x := g.position.x + g.size.y + 4.0
	UI.text(self, Vector2(x, g.position.y + 23), sentence(p["status"]), 14, Color("8fcdb8"), "text", 0, 320.0 if p.get("elsewhere", false) else (580.0 if p["near"] else 480.0))
	var away: bool = p.get("elsewhere", false)
	if away:
		UI.text(self, Vector2(x + 580, g.position.y + 23), UI.fit(p["where"] if p["where"] != "" else ("not with you" if p["near"] else "out of sight"), 13, "text", 250.0), 13, UI.AMBER if p["charge"] < 0.2 else UI.DIM, "text", 2)
	elif not p["near"]:
		UI.text(self, Vector2(x + 580, g.position.y + 23), "out of sight", 13, UI.DIM, "text", 2)
	var made: bool = p["droid"]
	for j in 3:
		# (whoever was made wants for other things: how full it is, how whole, and how it bears that)
		var v: float = p[["blood", "food", "sleep"][j]] if not made else [p["charge"], p["health"], 1.0 - p["dread"]][j]
		var y := g.position.y + 34.0
		UI.emblem(self, Vector2(x + 8 + j * 196, y + 9), ["bleeding", "food", "energy3"][j] if not made else ["cell", "part", "comfort"][j], 17.0)
		UI.bar(self, Rect2(x + 22 + j * 196, y + 1, 126, 15), v, UI.tone(v))
		UI.text(self, Vector2(x + 154 + j * 196, y + 14), str(roundi(v * 100.0)), 13, UI.mood(v), "label")
	if made:
		hot("whole%d" % i, Rect2(g.position + Vector2(8, 8), Vector2(g.size.y - 16, g.size.y - 16)), func(): game.open("droid", {"id": p["id"]}), "Look it over, part by part")
	if away:
		# (it can be called, if it can hear one; and it has a page, wherever it is)
		button("o%d0" % i, Rect2(g.end.x - 242, g.get_center().y - 19, 112, 38), "Follow", _order.bind(p, "follow"), {"emblem": "figure", "size": 15, "off": p["follow"] != "", "tip": p["follow"]})
		button("o%d1" % i, Rect2(g.end.x - 124, g.get_center().y - 19, 112, 38), "Look", func(): game.open("droid", {"id": p["id"]}), {"emblem": "lens", "size": 15, "tip": "Its own page"})
		return
	for j in 3:
		button("o%d%d" % [i, j], Rect2(g.end.x - 360 + j * 118, g.get_center().y - 19, 112, 38), ["Follow", "Wait", "Go home"][j], _order.bind(p, ["follow", "wait", "home"][j]), {"tone": "green" if j < 2 else "metal", "emblem": ["figure", "hourglass", "homestead"][j], "size": 15})


## Whoever was born does it for the asking. Whoever was made does as it is told, or says why not.
func _order(p: Dictionary, what: String) -> void:
	if p["droid"]:
		var no: String = world.droid_bid(p["id"], what)
		if no != "":
			game.hud.toast(no, "warn", "droid")
	else:
		world.order(p["id"], what)
	_load()


## What goes round about one: the sign for it, and how people put it.
const SAID := {
	"hero": ["medal", "They went in when everybody else ran."], "murderer": ["bounty", "Do not be alone with that one."], "thief": ["hidden", "Count the spoons when they have gone."],
	"thug": ["foes", "Keep out of reach of those hands."], "heartbreaker": ["heartbreak", "Lovely, until they are not."], "wayfarer": ["atlas", "They have seen what lies behind the hills."],
	"master builder": ["bricks", "If it still stands, they built it."], "well liked": ["fun", "Good company. Ask them in."], "despised": ["seen", "Nobody will weep for that one."],
	"feared": ["uneasy", "Say yes, and look at the floor."], "wealthy": ["coin", "They could buy the street."], "stranger": ["newcomer", "Who is that?"],
}


func _standing(z: Rect2) -> void:
	var half := (z.size.x - 12.0) * 0.5
	var foot := 46.0
	for s in 2:
		var c := Rect2(z.position.x + s * (half + 12.0), z.position.y, half, z.size.y - foot - 10.0)
		var g := _panel(c, ["In %s" % game.hud.me.get("town", "these parts"), "In the wide world"][s])
		var v: Array = [data, far][s]
		if v.is_empty():
			nothing(g, "ear", "Nothing. You could be anybody.")
			continue
		rows("said%d" % s, g.grow_individual(-6, -6, -6, 0), v.size(), 50.0, func(i: int, b: Rect2):
			var name: String = v[i]["name"]
			var bad: bool = name in ["murderer", "thief", "thug", "despised", "heartbreaker"]
			var said: Array = SAID.get(name, ["talk", ""])
			b = _glass("", b)
			if bad:
				draw_rect(b, Color("2c0612"))
			_shown(Rect2(b.position + Vector2(5, 5), Vector2(36, 36)), said[0])
			UI.text(self, b.position + Vector2(51, 20), sentence(name), 16, Color("ff7a90") if bad else Color("2fe0ae"), "label", 0, 190)
			UI.text(self, b.position + Vector2(51, 37), said[1], 13, Color("c8808e") if bad else Color("5fa892"), "text", 0, b.size.x - 230)
			var w: float = v[i]["v"] * clampf((age - i * 0.03) / 0.4, 0.0, 1.0)
			UI.bar(self, Rect2(b.end.x - 172, b.get_center().y - 8, 126, 16), w, "red" if bad else "green")
			UI.text(self, Vector2(b.end.x - 8, b.get_center().y + 5), str(roundi(v[i]["v"] * 100.0)), 14, UI.RED if bad else UI.TEXT, "label", 2))
	# what the law wants of one, and the lord
	var b: Dictionary = world.bounty()
	var word := ""
	if b.get("wanted", 0.0) > 0.5:
		word = "There is a price of ¤%.2f on your head. The watch will take it in money or in time." % b["wanted"]
	elif b.get("owed", 0.0) > 0.0:
		word = "%s expects a tithe of ¤%.2f from you." % [b["lord"], b["owed"]]
	var c := Rect2(z.position.x, z.end.y - foot, z.size.x, foot)
	if word != "":
		UI.plate(self, "card_red" if b["wanted"] > 0.5 else "card_amber", c)
		UI.emblem(self, c.position + Vector2(27, foot * 0.5), "bounty" if b["wanted"] > 0.5 else "coin", 24.0)
		UI.text(self, c.position + Vector2(50, foot * 0.5 + 6), word, 16, Color("ffd0d8") if b["wanted"] > 0.5 else Color("ffe2b0"), "text", 0, c.size.x - 64)
	else:
		draw_rect(UI.snap(c), Color("002e24"))
		UI.emblem(self, c.position + Vector2(27, foot * 0.5), "tick", 20.0)
		UI.text(self, c.position + Vector2(50, foot * 0.5 + 5.5), "There is no price on your head, and nobody is owed anything.", 15, UI.TEXT, "text", 0, c.size.x - 64)


# ------------------------------------------------------------- books

const PER := 20  # lines to a page of a book
## Whatever is written by hand, and by what sort of a hand.
const HANDS := {"Diary": "hand", "Notebook": "hand", "Ledger": "hand", "Ship's papers": "hand", "Slate": "mono"}

## A log: what it is called, and what it says, two pages at a time. What is short is all on one, and the window is no
## larger than that takes. (What has only one sheet to it lies there as it is: `_sheet`.)
func _book() -> void:
	const SIDE := 150.0
	# (as much of it as there is, while the hand is still moving)
	var said := text if due.is_empty() else text.substr(0, int(age * 26.0) % 170) + "_"
	var hand: String = HANDS.get(paper, "text")
	var px := 23 if hand == "hand" else 17
	var wide := 446.0
	var lines := _lines(said, wide - 40.0, px, hand)
	var leaves := 2 if lines.size() > PER else 1
	if leaves == 1:
		wide = 560.0
		lines = _lines(said, wide - 40.0, px, hand)
	var room := wide * leaves + 12.0 * (leaves - 1)
	var top := UI.flow(title, 22, room - 40.0, "label")
	var head := 20.0 + top.size() * 28.0
	var r := middle(SIDE + 12.0 + room + 85.0, 690.0 if leaves == 2 else clampf(head + lines.size() * 27.0 + 110.0, 430.0, 690.0))
	var q := sheet(r, "Log" if paper == "Book" else paper, "news" if paper == "Book" else mark, "lamp_green")
	r.position = q.position - Vector2(23, 24)
	# at the side: what sort of thing it is, and how far one has got
	var g := UI.panel(self, Rect2(q.position, Vector2(SIDE, 196)), "Read")
	_blue(g)
	UI.icon(self, g.get_center() + Vector2(2, 3), mark, 88, Color("101a2c"))
	UI.icon(self, g.get_center(), mark, 88, Color("d6e4f6"))
	var pages := maxi(ceili(lines.size() / float(PER * leaves)), 1)
	leaf = clampi(leaf, 0, pages - 1)
	g = _panel(Rect2(q.position + Vector2(0, 206), Vector2(SIDE, 132)), "Leaf")
	UI.lit(self, Vector2(g.get_center().x, g.position.y + 58), "%d" % (leaf + 1), 44, UI.GLOW, "head", 1)
	UI.text(self, Vector2(g.get_center().x, g.position.y + 86), "of %d" % pages, 15, UI.TEXT, "label", 1)
	# the title, and the text under it
	var x := q.position.x + SIDE + 12.0
	var t := UI.snap(Rect2(x, q.position.y, room, head))
	UI.ramp(self, t, Color("00604a"), Color("00402f"))
	UI.frame(self, t, UI.EDGE)
	for i in top.size():
		UI.lit(self, t.position + Vector2(18, 31 + i * 28), top[i], 22, UI.GLOW, "label")
	for s in leaves:
		var p := UI.snap(Rect2(x + s * (wide + 12.0), t.end.y + 10.0, wide, q.size.y - head - 10.0))
		UI.ramp(self, p, Color("002b20"), Color("001811"))
		UI.scan(self, p, 0.35)
		UI.frame(self, p, Color("0a4a3a"))
		var step := minf((p.size.y - 40.0) / minf(PER, lines.size()), 27.0)
		for i in PER:
			var j := (leaf * leaves + s) * PER + i
			if j < lines.size():
				UI.text(self, p.position + Vector2(20, 34 + i * step), lines[j], px, Color("a4ecd4"), hand)
	# the keys one turns it with, where any list has them
	var kx := r.end.x - UI.FRAME[4] - 32.0
	var y := r.end.y - UI.FRAME[3] - 193.0
	for k in [["first", "up2", 0], ["back", "up", leaf - 1], ["next", "down", leaf + 1], ["last", "down2", pages - 1]]:
		var b := Rect2(kx, y, 27, 33 if String(k[1]).ends_with("2") else 26)
		var to: int = k[2]
		var can := to >= 0 and to < pages and to != leaf
		var hover := can and warm(k[0]) > 0.4
		UI.plate(self, "gkey_hot" if hover else ("gkey" if can else "gkey_off"), b)
		UI.icon(self, b.get_center(), k[1], 15.0, UI.ICE if hover else (UI.GLOW if can else Color("2f8a70")))
		if can:
			hot(k[0], b, func(): leaf = to; game.sound("leaves", 0.4))
		y += b.size.y + 5.0
	button("done", Rect2(kx, y + 4.0, 27, 44), "", put_away, {"icon": "enter", "tip": "Put it away"})


## A text in lines so wide. (A long book is not cut up again for every frame.)
func _lines(s: String, wide: float, px := 17, hand := "text") -> PackedStringArray:
	var was: Array = _folded.get([wide, hand], [])
	if was.is_empty() or was[0] != s:
		was = [s, UI.flow(s, px, wide, hand)]
		_folded[[wide, hand]] = was
	return was[1]


## The blue behind a picture on a screen, and the lines over it.
func _blue(f: Rect2) -> void:
	f = UI.snap(f)
	UI.ramp(self, f, Color("3f719c"), Color("234766"))
	var y := f.position.y + 1.0
	while y < f.end.y:
		UI.hair(self, Rect2(f.position.x, y, f.size.x, 1.0), Color(0.0, 0.05, 0.12, 0.17))
		y += 3.0
	UI.frame(self, f, Color(0.02, 0.07, 0.10, 0.9), 1.0)


# ------------------------------------------------------------- the handset

## A handset reaches anyone else who carries one.
func _phone() -> void:
	var r := middle(450, 676)
	r.position.y += 36.0
	# an aerial, and the grille one listens at
	UI.plate(self, "slab", Rect2(r.position + Vector2(46, -46), Vector2(16, 58)))
	UI.plate(self, "slab", Rect2(r.position + Vector2(40, -8), Vector2(28, 16)))
	var q := sheet(r, "Handset", "handset", "lamp_ice")
	r.position = q.position - Vector2(23, 24)
	var mine: bool = world.carries("handset")
	var c := Rect2(q.position, Vector2(q.size.x, 34))
	UI.prompt(self, c, "%s  %s" % [game.hud.me.get("time", ""), game.hud.me.get("town", "")] if mine else "no signal", UI.GLOW if mine else UI.DIM)
	UI.icon(self, Vector2(c.end.x - 20, c.get_center().y), "signal", 19.0, UI.GLOW if mine else UI.FAINT)
	q = q.grow_individual(0, -44, 0, 0)
	if not mine:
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
		nothing(q.grow_individual(0, -h, 0, 0), "ear", "Nobody you know carries one.")
		return
	rows("ph", Rect2(q.position + Vector2(0, h), q.size - Vector2(0, h)), far.size() + v.size(), 54.0, func(i: int, b: Rect2):
		var k := "ph%d" % i
		var said: bool = i < far.size()
		var p: Dictionary = far[i] if said else v[i - far.size()]
		b = _glass(k, b)
		var fresh: int = p["new"] if said else 0
		_shown(Rect2(b.position + Vector2(5, 6), Vector2(38, 38)), "talk" if said else "lonely")
		var room := b.size.x - 54.0 - 46.0 - (30.0 if fresh > 0 else 0.0)
		UI.text(self, b.position + Vector2(52, 21), p["name"], 16, Color("2fe0ae"), "label", 0, room)
		UI.text(self, b.position + Vector2(52, 39), sentence(p["last"] if said else p["where"]), 13, Color("c8ffee") if fresh > 0 else Color("5fa892"), "text", 0, room)
		if fresh > 0:
			var n := UI.snap(Rect2(b.end.x - 74, b.get_center().y - 10, 24, 20))
			UI.ramp(self, n, Color("ffc05a"), Color("e8861a"))
			UI.text(self, Vector2(n.get_center().x, n.end.y - 5), str(mini(fresh, 99)), 14, Color("2a1400"), "label", 1)
		hot(k, b.grow_individual(0, 0, -44, 0), func(): with = p["id"]; _load())
		_glass_key("call%d" % i, Rect2(b.end.x - 41, b.position.y + 7, 36, 36), "handset", _ring.bind(p["id"]), "Ring them"), false)
	pager("ph", r, 8)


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
	knob("back", q.position + Vector2(18, 18), 18, "back", func(): with = 0; _load(), false, "Back")
	UI.lit(self, q.position + Vector2(48, 25), name, 18, UI.GLOW, "label", 0, q.size.x - 100)
	_glass_key("ring", Rect2(q.end.x - 36, q.position.y, 36, 36), "handset", _ring.bind(with), "Ring them")
	UI.hair(self, Rect2(q.position.x, q.position.y + 44, q.size.x, 1), UI.EDGE)
	if far.is_empty():
		para(q.position + Vector2(2, 54), "Nothing has been written yet.", q.size.x - 4, 15, UI.DIM)
	# newest at the bottom, as many as fit
	var y := q.end.y - 54
	for i in range(far.size() - 1, -1, -1):
		var m: Dictionary = far[i]
		var v := UI.flow(m["text"], 15, 260)
		var h := v.size() * 20.0 + 14.0
		y -= h + 8.0
		if y < q.position.y + 48:
			break
		var w := 0.0
		for l in v:
			w = maxf(w, UI.width(l, 15))
		var b := UI.snap(Rect2(q.end.x - w - 26 if m["me"] else q.position.x, y, w + 26, h))
		if m["me"]:
			UI.ramp(self, b, Color("00664e"), Color("004a39"))
		else:
			UI.ramp(self, b, Color("0e2c38"), Color("0a1e28"))
		UI.frame(self, b, UI.EDGE if m["me"] else Color("1d5468"), 1.0)
		draw_rect(Rect2(b.end.x - 3 if m["me"] else b.position.x, b.position.y, 3, h), UI.GLOW if m["me"] else UI.ICE)
		for j in v.size():
			UI.text(self, b.position + Vector2(13, 21 + j * 20), v[j], 15, Color("c8ffee") if m["me"] else Color("c4e8f4"))
	field("msg", Rect2(q.position.x, q.end.y - 38, q.size.x - 48, 38), words, func(t): words = t, "Write to them", false, _send)
	button("send", Rect2(q.end.x - 42, q.end.y - 38, 42, 38), "", _send, {"icon": "enter", "tip": "Send"})


func _send() -> void:
	if words.strip_edges() != "":
		world.text_to(with, words)
		words = ""
		game.sound("tick", 0.6)
		_load()


# ------------------------------------------------------------- work on the board

const JOBS := [["fetch", "Bring something", "an item"], ["letter", "Carry a letter", "to whom"], ["hunt", "Kill a beast", "wolf, fox, bear..."], ["rescue", "Bring somebody home", "whom they took"], ["scout", "Look at the country", ""], ["favour", "Anything else", "in a few words"]]
const PINS := {"fetch": "gift", "letter": "letter", "hunt": "paw", "rescue": "cuffs", "scout": "atlas", "work": "toolbox", "favour": "palm", "sale": "coin"}


func _board() -> void:
	var d: Dictionary = data[0] if data.size() > 0 else {}
	var r := middle(1210, 740)
	var q := sheet(r, "Wanted", "news")
	r.position = q.position - Vector2(23, 24)
	q.size.x = r.size.x - 92.0
	var side := 346.0
	var wide := q.size.x - side - 10.0
	var town: String = d.get("town", "")
	var c := Rect2(q.position, Vector2(wide, q.size.y))
	var z := _panel(c, "Work in %s" % (town if town != "" else "these parts") if not writing else "Something of your own", wide - 234.0)
	_edge_key("own", Rect2(c.end.x - 208, c.position.y + 2, 200, 22), "Pin up your own" if not writing else "Back to the board", "pen" if not writing else "back", func(): writing = not writing, "Pin up something of your own" if not writing else "")
	# letters for whoever is standing here, and whatever else people have pinned up
	var also: Array = d.get("letters", []).map(func(l): return [l, true]) + d.get("pinned", []).map(func(l): return [l, false])
	if not writing and also.size() > 0:
		var tall := 104.0
		z.size.y -= tall + 10.0
		var wide4 := (z.size.x - 16.0 - 30.0) / 4.0
		var first := clampi(_from, 0, maxi(also.size() - 4, 0))
		for i in mini(also.size() - first, 4):
			_leaflet(also[first + i][0], also[first + i][1], Rect2(z.position.x + 8.0 + i * (wide4 + 10.0), z.end.y + 2.0, wide4, tall))
		if also.size() > 4:
			for k in [["pback", "back", -1, 0], ["pnext", "arrow", 1, 1]]:
				var kb := Rect2(z.position.x + (z.size.x - 28.0 if k[3] == 1 else 2.0), z.end.y + 40.0, 26, 30)
				button(k[0], kb, "", func(): _from = clampi(first + k[2], 0, also.size() - 4), {"icon": k[1]})
	if writing:
		_pin(z)
	else:
		var v: Array = d.get("open", [])
		if v.is_empty():
			nothing(z, "news", "Nothing on it. New work goes up overnight.")
		else:
			var each := Vector2((z.size.x - 32.0) / 3.0, (z.size.y - 8.0) * 0.5)
			rows("open", Rect2(z.position + Vector2(8, 8), Vector2(z.size.x - 16, z.size.y - 8)), ceili(maxi(v.size(), 6) / 3.0), each.y, func(i: int, b: Rect2):
				for j in 3:
					var p := Rect2(b.position.x + j * (each.x + 8.0), b.position.y, each.x, each.y - 8.0)
					if i * 3 + j < v.size():
						_paper(v[i * 3 + j], p)
					else:
						_bare(p), false)
	if not writing:
		pager("open", r, 2)
	# what one has already said one would do
	var m := Rect2(q.end.x - side, q.position.y, side, q.size.y)
	var asked: Array = d.get("asked", [])
	var news: Array = Array(d.get("news", [])).slice(0, 5)
	var low := (34.0 + mini(asked.size(), 3) * 46.0 + 8.0 if asked.size() > 0 else 0.0) + 190.0
	_taken(Rect2(m.position, Vector2(side, m.size.y - low)), d.get("mine", []))
	var y := m.end.y - low + 10.0
	if asked.size() > 0:
		var g := _panel(Rect2(m.position.x, y, side, 34.0 + mini(asked.size(), 3) * 46.0), "What you have asked for")
		for i in mini(asked.size(), 3):
			var n: Dictionary = asked[i]
			var b := _glass("", Rect2(g.position + Vector2(4, 4 + i * 45), Vector2(g.size.x - 8, 45)), n["taken"])
			_shown(Rect2(b.position + Vector2(4, 4), Vector2(33, 33)), PINS.get(n["kind"], "palm"), n["taken"])
			UI.text(self, b.position + Vector2(45, 17), n["terms"], 14, Color("2fe0ae") if n["taken"] else Color("5fa892"), "label", 0, b.size.x - 52)
			UI.text(self, b.position + Vector2(45, 34), "Somebody is on it" if n["taken"] else "No takers yet", 13, Color("8fcdb8") if n["taken"] else UI.DIM, "text", 0, b.size.x - 120)
			UI.text(self, b.position + Vector2(b.size.x - 7, 34), "¤%.2f" % n["pay"], 13, Color("e8a33c"), "label", 2)
		y = g.end.y + 14.0
	var g := _panel(Rect2(m.position.x, y, side, m.end.y - y), "News")
	if news.is_empty():
		para(g.position + Vector2(10, 6), "Nothing has happened that anybody would write down.", g.size.x - 20, 14, UI.DIM)
	var ny := g.position.y + 7.0
	for n: String in news:
		var t := UI.flow(n, 13, g.size.x - 34)
		var lines := mini(t.size(), 2)
		if ny + lines * 17.0 > g.end.y - 4.0:
			break
		draw_rect(Rect2(g.position.x + 10, ny + 7, 3, 3), UI.DIM)
		for j in lines:
			UI.text(self, Vector2(g.position.x + 21, ny + 13 + j * 17), t[j] + ("..." if j == 1 and t.size() > 2 else ""), 13, Color("8fcdb8"), "text", 0, g.size.x - 28)
		ny += lines * 17.0 + 6.0


## How long there is for it.
static func _left(days: float) -> String:
	return "%d days left" % int(days) if days >= 2.0 else ("one day left" if days >= 1.0 else "hours left")


## The work one has taken on, with a key to give it up, and one to hand it in when it is done.
func _taken(r: Rect2, mine: Array) -> void:
	var g := _panel(r, "Taken on")
	if mine.is_empty():
		para(g.position + Vector2(10, 6), "Nothing yet. Take a notice down, and it is yours to do.", g.size.x - 20, 14, UI.DIM)
		return
	rows("mine", g.grow_individual(-4, -4, -4, 0), mine.size(), 116.0, func(i: int, b: Rect2):
		var n: Dictionary = mine[i]
		b = _glass("", b, n["ready"])
		if n["ready"]:
			UI.frame(self, b, UI.EDGE, 1.0)
		_shown(Rect2(b.position + Vector2(6, 6), Vector2(38, 38)), PINS.get(n["kind"], "palm"))
		var t := UI.flow(n["terms"], 14, b.size.x - 62.0, "label")
		for j in mini(t.size(), 2):
			UI.text(self, b.position + Vector2(53, 20 + j * 18), t[j] + ("..." if j == 1 and t.size() > 2 else ""), 14, Color("2fe0ae"), "label", 0, b.size.x - 58)
		var pay := "¤%.2f" % n["pay"]
		var y := 22.0 + mini(t.size(), 2) * 18.0
		UI.text(self, b.position + Vector2(53, y), pay, 14, Color("e8a33c"), "label")
		UI.text(self, b.position + Vector2(62 + UI.width(pay, 14, "label"), y), "from %s, %s" % [n["by"], _left(n["days"])], 13, Color("5fa892"), "text", 0, b.size.x - 70 - UI.width(pay, 14, "label"))
		button("off%d" % n["id"], Rect2(b.position.x + 6, b.end.y - 39, 116, 32), "Give up", func(): world.drop_notice(n["id"]); _load(), {"tone": "red", "size": 14})
		if n["ready"]:
			button("in%d" % n["id"], Rect2(b.end.x - 138, b.end.y - 39, 132, 32), "Hand in", _hand.bind(n["id"]), {"emblem": "coin", "size": 14, "tone": "amber"}))


## A place on the board with nothing pinned to it.
func _bare(r: Rect2) -> void:
	r = UI.snap(r)
	draw_rect(r, Color("000c08"))
	UI.frame(self, r, Color("06251c"), 1.0)
	UI.icon(self, r.get_center(), "pin", 26.0, Color("0a3427"))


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
		game.hud.toast("It has gone.", "warn", "letter")
		_load()
		return
	page = "book"
	under = "board"
	title = g["title"]
	text = g["text"]
	paper = g["paper"]
	mark = g["sign"]
	_aside_with()
	leaf = 0
	age = 0.0
	game.sound("leaves", 0.4)


## One notice: what is wanted, in whose words, and what it pays.
func _paper(n: Dictionary, r: Rect2) -> void:
	var k := "n%d" % n["id"]
	var on := warm(k) > 0.3
	UI.plate(self, "card_hot" if on else "card", r)
	_shown(Rect2(r.position + Vector2(11, 11), Vector2(48, 48)), PINS.get(n["kind"], "palm"))
	UI.lit(self, r.position + Vector2(70, 33), "¤%.2f" % n["pay"], 20, UI.AMBER, "label", 0, r.size.x - 80)
	UI.text(self, r.position + Vector2(70, 53), _left(n["days"]), 13, Color("7fc9b2"))
	var t := UI.flow(n["terms"], 16, r.size.x - 24.0, "label")
	var lines := mini(t.size(), 4)
	for j in lines:
		UI.text(self, r.position + Vector2(12, 84 + j * 20), t[j] + ("..." if j == 3 and t.size() > 4 else ""), 16, Color("2ff0ba"), "label", 0, r.size.x - 18)
	var y := 84.0 + lines * 20.0
	UI.hair(self, Rect2(r.position.x + 12, r.position.y + y - 11.0, r.size.x - 24, 1), UI.EDGE)
	var foot := Rect2(r.position + Vector2(3, r.size.y - 33), Vector2(r.size.x - 6, 30))
	var w := UI.flow(n["text"], 14, r.size.x - 24.0)
	var room := int((foot.position.y - r.position.y - y - 4.0) / 19.0)
	for j in mini(w.size(), room):
		UI.text(self, r.position + Vector2(12, y + 9 + j * 19), w[j] + ("..." if j == room - 1 and w.size() > room else ""), 14, Color("a8dfcd"), "text", 0, r.size.x - 18)
	draw_rect(foot, Color(0, 0, 0, 0.32))
	UI.emblem(self, foot.position + Vector2(17, 15), "lonely", 17.0)
	UI.text(self, foot.position + Vector2(32, 20), n["by"], 14, UI.TEXT, "text", 0, foot.size.x - 40)
	hot(k, r, _take.bind(n["id"]), "Take it down and say you will")


func _take(id: int) -> void:
	var e: String = world.take_notice(id)
	game.hud.toast(e if e != "" else "You put the notice in your pocket.", "warn" if e != "" else "word", "letter")
	game.sound("leaves", 0.6)
	_load()


func _hand(id: int) -> void:
	var n: float = world.hand_in(id)
	if n > 0.0:
		game.hud.toast("%.0f coins, as agreed." % n, "gift", "coin")
		game.sound("coin", 0.8)
	_load()


func _pin(r: Rect2) -> void:
	r = r.grow_individual(-16, -14, -16, -14)
	var y := r.position.y
	y += UI.heading(self, Vector2(r.position.x, y), "What kind of work it is", r.size.x)
	var w := (r.size.x - 16.0) / 3.0
	for i in JOBS.size():
		button("j%d" % i, Rect2(r.position.x + (i % 3) * (w + 8), y + (i / 3) * 52, w, 46), JOBS[i][1], func(): form["task"] = JOBS[i][0], {"on": form["task"] == JOBS[i][0], "emblem": PINS[JOBS[i][0]], "left": true, "size": 15})
	y += 118
	var hint := ""
	for j in JOBS:
		if j[0] == form["task"]:
			hint = j[2]
	if hint != "":
		y += UI.heading(self, Vector2(r.position.x, y), "What or whom", r.size.x)
		field("what", Rect2(r.position.x, y, 330, 38), form["what"], func(t): form["what"] = t, hint)
		if form["task"] in ["fetch", "hunt"]:
			slider("count", Rect2(r.position.x + 354, y + 4, 240, 30), form["n"], 1, 20, func(v): form["n"] = int(v), str(form["n"]), 1.0)
		y += 58
	y += UI.heading(self, Vector2(r.position.x, y), "What you will pay", r.size.x)
	slider("pay", Rect2(r.position.x, y, 594, 30), form["pay"], 0, 200, func(v): form["pay"] = v, "¤%.2f" % form["pay"], 1.0)
	y += 40
	var purse: float = game.hud.me.get("coins", 0.0)
	UI.emblem(self, Vector2(r.position.x + 9, y + 9), "coin", 16.0)
	UI.text(self, Vector2(r.position.x + 24, y + 14), "It is put by now, and paid when the work is done. You have ¤%.2f." % purse, 14, UI.DIM if purse >= form["pay"] else Color("e8687e"))
	y += 36
	y += UI.heading(self, Vector2(r.position.x, y), "In your own words", r.size.x)
	field("text", Rect2(r.position.x, y, r.size.x, 40), form["text"], func(t): form["text"] = t, "why it matters")
	button("pin", Rect2(r.end.x - 240, r.end.y - 52, 240, 52), "Pin it up", func():
		var e: String = world.pin_notice(form["task"], form["what"], form["n"], form["pay"], form["text"])
		game.hud.toast(e if e != "" else "It is up. Somebody will want the money.", "warn" if e != "" else "word", "letter")
		if e == "":
			writing = false
			game.sound("thud", 0.4)
		_load(), {"emblem": "pin", "tone": "amber", "size": 19})
